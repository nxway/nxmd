//! Incremental playback. The worker hands the cursor and compositing canvas
//! back with each frame. No frame list, worker thread or open file survives.
use super::{Decoded, decode_full, header, preview};
use anyhow::{Context, Result, ensure};
use gif::DisposalMethod;
use image::{ImageFormat, Rgba, RgbaImage};
use std::{io::Cursor, sync::Arc, time::Duration};

pub struct DisplayFrame {
    /// Current preview in GPUI's BGRA order. The compositing canvas stays RGBA.
    pub decoded: Decoded,
    pub next: Option<Box<Animation>>,
    pub delay: Duration,
}

pub struct Animation {
    bytes: Arc<[u8]>,
    stream: Stream,
    canvas: RgbaImage,
    repeats: Option<u16>,
    rewind: bool,
    first: bool,
}

enum Stream {
    Gif(gif::Decoder<Cursor<Arc<[u8]>>>),
    Webp(Webp),
}

struct Patch {
    x: u32,
    y: u32,
    pixels: RgbaImage,
    disposal: DisposalMethod,
    blend: bool,
    millis: u32,
}

fn is_animation_container(bytes: &[u8]) -> bool {
    match image::guess_format(bytes) {
        Ok(ImageFormat::Gif) => true,
        Ok(ImageFormat::WebP) => {
            bytes.get(12..16) == Some(b"VP8X") && bytes.get(20).is_some_and(|flags| flags & 2 != 0)
        }
        _ => false,
    }
}

impl DisplayFrame {
    /// Called only on a background executor. The result is ready for GPUI.
    pub fn open(bytes: Vec<u8>) -> Result<Self> {
        Self::first(&bytes).map(Self::for_display)
    }

    pub(super) fn first(bytes: &[u8]) -> Result<Self> {
        if !is_animation_container(bytes) {
            return Ok(Self::new(preview(decode_full(bytes, false)?), None, 0));
        }
        let (format, (w, h)) = header(bytes, false)?;
        let bytes: Arc<[u8]> = bytes.into();
        let (stream, repeats) = if format == ImageFormat::Gif {
            let gif = open_gif(bytes.clone())?;
            // NETSCAPE counts repetitions *after* the first play. The
            // decoder distinguishes no extension (Finite(0)) from forever.
            let repeat = match gif.repeat() {
                gif::Repeat::Finite(n) => Some(n),
                gif::Repeat::Infinite => None,
            };
            (Stream::Gif(gif), repeat)
        } else {
            let (webp, repeats) = Webp::open(&bytes)?;
            (Stream::Webp(webp), repeats)
        };
        Box::new(Animation {
            bytes,
            stream,
            canvas: RgbaImage::new(w, h),
            repeats,
            rewind: false,
            first: true,
        })
        .read_rgba()
    }

    fn for_display(mut self) -> Self {
        for pixel in self.decoded.rgba.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        self
    }

    fn new(decoded: Decoded, next: Option<Box<Animation>>, millis: u32) -> Self {
        // Zero duration is unspecified. Keep it from becoming a busy loop.
        let delay = Duration::from_millis(if millis == 0 { 100 } else { millis.into() });
        Self {
            decoded,
            next,
            delay,
        }
    }
}

impl Animation {
    /// Charge the full-resolution canvas and encoded bytes in addition to
    /// the display raster. GIF may also preserve embedded XMP / ICC data.
    pub fn retained_bytes(&self) -> usize {
        let metadata = match &self.stream {
            Stream::Gif(gif) => {
                gif.xmp_metadata().map_or(0, <[u8]>::len) + gif.icc_profile().map_or(0, <[u8]>::len)
            }
            Stream::Webp(_) => 0,
        };
        self.canvas.len() + self.bytes.len() + metadata
    }

    pub fn read(self: Box<Self>) -> Result<DisplayFrame> {
        self.read_rgba().map(DisplayFrame::for_display)
    }

    fn read_rgba(mut self: Box<Self>) -> Result<DisplayFrame> {
        if self.rewind {
            self.canvas.fill(0);
            match &mut self.stream {
                Stream::Gif(decoder) => *decoder = open_gif(self.bytes.clone())?,
                Stream::Webp(webp) => webp.offset = webp.first,
            }
        }
        let (patch, more) = match &mut self.stream {
            Stream::Gif(decoder) => {
                let info = decoder.current_frame_info().context("Missing GIF frame")?;
                ensure!(
                    info.width != 0
                        && info.height != 0
                        && u32::from(info.left) + u32::from(info.width) <= self.canvas.width()
                        && u32::from(info.top) + u32::from(info.height) <= self.canvas.height(),
                    "Invalid GIF frame bounds"
                );
                let mut patch = Patch {
                    x: info.left.into(),
                    y: info.top.into(),
                    pixels: RgbaImage::new(info.width.into(), info.height.into()),
                    disposal: info.dispose,
                    blend: true,
                    millis: u32::from(info.delay) * 10,
                };
                decoder.read_into_buffer(&mut patch.pixels)?;
                (patch, decoder.next_frame_info()?.is_some())
            }
            Stream::Webp(webp) => {
                let patch = webp.read(&self.bytes, self.canvas.dimensions())?;
                (patch, webp.offset < self.bytes.len())
            }
        };
        let pixels = if self.first && !more && patch.pixels.dimensions() == self.canvas.dimensions()
        {
            patch.pixels
        } else {
            composite(&mut self.canvas, &patch)
        };
        // Keep only the canvas required *after* disposal for the next frame.
        let decoded = preview(pixels.into());
        let again = more || (!self.first && self.repeats != Some(0));
        if !more {
            self.repeats = self.repeats.map(|n| n.saturating_sub(1));
        }
        self.rewind = !more;
        self.first = false;
        Ok(DisplayFrame::new(
            decoded,
            again.then_some(self),
            patch.millis,
        ))
    }
}

fn open_gif(bytes: Arc<[u8]>) -> Result<gif::Decoder<Cursor<Arc<[u8]>>>> {
    let mut options = gif::DecodeOptions::new();
    options.check_frame_consistency(true);
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(Cursor::new(bytes))?;
    ensure!(decoder.next_frame_info()?.is_some(), "Missing GIF frame");
    Ok(decoder)
}

// Source-over in straight alpha. Round once so translucent pixels over
// opaque content stay opaque even across many partial-frame updates.
fn blend(dst: &mut Rgba<u8>, src: &Rgba<u8>) {
    if src[3] == 0 {
        return;
    }
    if src[3] == 255 || dst[3] == 0 {
        *dst = *src;
        return;
    }
    let a = u32::from(src[3]) * 255;
    let b = u32::from(dst[3]) * (255 - u32::from(src[3]));
    let sum = a + b;
    for i in 0..3 {
        dst[i] = ((a * u32::from(src[i]) + b * u32::from(dst[i]) + sum / 2) / sum) as u8;
    }
    dst[3] = ((sum + 127) / 255) as u8;
}

fn composite(canvas: &mut RgbaImage, patch: &Patch) -> RgbaImage {
    let mut display = canvas.clone();
    for (x, y, color) in patch.pixels.enumerate_pixels() {
        let (x, y) = (patch.x + x, patch.y + y);
        let pixel = display.get_pixel_mut(x, y);
        if patch.blend {
            blend(pixel, color);
        } else {
            *pixel = *color;
        }
        match patch.disposal {
            // As in browser playback, the background is transparent.
            DisposalMethod::Background => canvas.put_pixel(x, y, Rgba([0; 4])),
            DisposalMethod::Previous => (),
            _ => canvas.put_pixel(x, y, *pixel),
        }
    }
    display
}

// ANMF stores a *rectangle* as WebP image chunks. Use the existing bounded
// still-image decoder for each rectangle. In particular a transparent
// disposal must clear only the preceding rectangle, even for an opaque VP8
// frame or a following full-canvas blend.
struct Webp {
    first: usize,
    offset: usize,
}

fn u24(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], 0])
}

fn chunk<'a>(bytes: &'a [u8], offset: &mut usize) -> Result<(&'a [u8], &'a [u8])> {
    let header = bytes
        .get(*offset..*offset + 8)
        .context("Truncated WebP header")?;
    let len = u32::from_le_bytes(header[4..].try_into()?) as usize;
    let start = *offset + 8;
    *offset = start + len + (len & 1);
    ensure!(*offset <= bytes.len(), "Truncated WebP data");
    Ok((&header[..4], &bytes[start..start + len]))
}

impl Webp {
    fn open(bytes: &[u8]) -> Result<(Self, Option<u16>)> {
        ensure!(
            bytes.len() == 8 + u32::from_le_bytes(bytes[4..8].try_into()?) as usize,
            "Invalid WebP size"
        );
        let mut offset = 12;
        loop {
            let (name, data) = chunk(bytes, &mut offset)?;
            if name == b"ANIM" {
                ensure!(data.len() == 6, "Invalid WebP animation");
                // WebP counts total plays. Zero means infinite.
                let plays = u16::from_le_bytes([data[4], data[5]]);
                let mut webp = Self {
                    first: offset,
                    offset,
                };
                webp.seek_frame(bytes)?;
                webp.first = webp.offset;
                return Ok((webp, plays.checked_sub(1)));
            }
        }
    }

    fn seek_frame(&mut self, bytes: &[u8]) -> Result<()> {
        while self.offset < bytes.len() && bytes.get(self.offset..self.offset + 4) != Some(b"ANMF")
        {
            chunk(bytes, &mut self.offset)?;
        }
        Ok(())
    }

    fn read(&mut self, bytes: &[u8], (width, height): (u32, u32)) -> Result<Patch> {
        let (name, frame) = chunk(bytes, &mut self.offset)?;
        ensure!(name == b"ANMF" && frame.len() >= 24, "Invalid WebP frame");
        let x = u24(frame) * 2;
        let y = u24(&frame[3..]) * 2;
        let w = u24(&frame[6..]) + 1;
        let h = u24(&frame[9..]) + 1;
        ensure!(
            x + w <= width && y + h <= height,
            "WebP frame exceeds canvas"
        );
        let mut pos = 16;
        let (mut codec, mut data) = chunk(frame, &mut pos)?;
        let alpha = codec == b"ALPH";
        if alpha {
            (codec, data) = chunk(frame, &mut pos)?;
        }
        // Check the nested bitstream *before* decode: a forged tiny ANMF
        // must not allow a large VP8 allocation or mismatched alpha plane.
        let inner = match codec {
            b"VP8 " if data.len() >= 10 => (
                u32::from(u16::from_le_bytes([data[6], data[7]]) & 0x3fff),
                u32::from(u16::from_le_bytes([data[8], data[9]]) & 0x3fff),
            ),
            b"VP8L" if !alpha && data.len() >= 5 => {
                let bits = u32::from_le_bytes(data[1..5].try_into()?);
                ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
            }
            _ => anyhow::bail!("Invalid WebP image data"),
        };
        ensure!(inner == (w, h), "WebP frame dimensions disagree");
        let mut still = b"RIFF\0\0\0\0WEBP".to_vec();
        if alpha {
            still.extend_from_slice(b"VP8X\x0a\0\0\0\x10\0\0\0");
            still.extend_from_slice(&frame[6..12]);
        }
        still.extend_from_slice(&frame[16..pos]);
        let len = (still.len() - 8) as u32;
        still[4..8].copy_from_slice(&len.to_le_bytes());
        let pixels = decode_full(&still, false)?.into_rgba8();
        self.seek_frame(bytes)?;
        Ok(Patch {
            x,
            y,
            pixels,
            disposal: if frame[15] & 1 == 0 {
                DisposalMethod::Keep
            } else {
                DisposalMethod::Background
            },
            blend: frame[15] & 2 == 0,
            millis: u24(&frame[12..]),
        })
    }
}
