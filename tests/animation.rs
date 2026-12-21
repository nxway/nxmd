use gif::{DisposalMethod, Encoder, Frame, Repeat};
use image::{ImageFormat, Rgba, RgbaImage};
use nxmd::images::animation::DisplayFrame;
use std::{io::Cursor, path::Path, time::Duration};

fn gif_bytes(repeat: Option<Repeat>, frames: usize) -> Vec<u8> {
    let mut bytes = vec![];
    {
        let mut gif = Encoder::new(
            &mut bytes,
            3,
            1,
            &[255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0],
        )
        .unwrap();
        if let Some(repeat) = repeat {
            gif.set_repeat(repeat).unwrap();
        }
        let patches = [
            (0, 0, 4, DisposalMethod::Keep),
            (1, 1, 7, DisposalMethod::Previous),
            (2, 2, 15, DisposalMethod::Background),
            (1, 3, 0, DisposalMethod::Keep),
        ];
        for (left, color, delay, dispose) in patches.into_iter().cycle().take(frames) {
            gif.write_frame(&Frame {
                left,
                width: 1,
                height: 1,
                delay,
                dispose,
                transparent: Some(3),
                buffer: vec![color].into(),
                ..Frame::default()
            })
            .unwrap();
        }
    }
    bytes
}

fn push_chunk(bytes: &mut Vec<u8>, id: &[u8; 4], data: &[u8]) {
    bytes.extend(id);
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(data);
    if data.len() % 2 == 1 {
        bytes.push(0);
    }
}

fn webp_bytes(plays: u16) -> Vec<u8> {
    let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
    push_chunk(&mut bytes, b"VP8X", &[0x12, 0, 0, 0, 3, 0, 0, 0, 0, 0]);
    let mut anim = vec![0; 4];
    anim.extend(plays.to_le_bytes());
    push_chunk(&mut bytes, b"ANIM", &anim);
    // Full red base, translucent green blend clearing just its rectangle,
    // then a transparent replacement covering a *different* rectangle.
    for (x, w, color, flags, ms) in [
        (0, 4, [255, 0, 0, 255], 2, 123),
        (2, 2, [0, 255, 0, 128], 1, 67),
        (0, 1, [0; 4], 2, 13),
    ] {
        let mut fragment = Cursor::new(Vec::new());
        RgbaImage::from_pixel(w, 1, Rgba(color))
            .write_to(&mut fragment, ImageFormat::WebP)
            .unwrap();
        let mut data = vec![
            x / 2,
            0,
            0,
            0,
            0,
            0,
            (w - 1) as u8,
            0,
            0,
            0,
            0,
            0,
            ms,
            0,
            0,
            flags,
        ];
        data.extend(&fragment.into_inner()[12..]);
        push_chunk(&mut bytes, b"ANMF", &data);
    }
    let size = (bytes.len() - 8) as u32;
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    bytes
}

const RED: [u8; 4] = [0, 0, 255, 255]; // GPUI BGRA
const CLEAR: [u8; 4] = [0; 4];

fn pixel(frame: &DisplayFrame, x: u32) -> [u8; 4] {
    frame.decoded.rgba.get_pixel(x, 0).0
}

#[test]
fn gif_delays_partial_frames_disposal_repeat_and_single_play() {
    for repeat in [None, Some(Repeat::Finite(1)), Some(Repeat::Infinite)] {
        let mut current = DisplayFrame::open(gif_bytes(repeat, 4)).unwrap();
        let plays = match repeat {
            None => 1,
            Some(Repeat::Infinite) => 4,
            _ => 2,
        };
        for play in 0..plays {
            assert_eq!(current.delay, Duration::from_millis(40));
            assert_eq!(
                [pixel(&current, 0), pixel(&current, 1), pixel(&current, 2)],
                [RED, CLEAR, CLEAR]
            );
            current = current.next.unwrap().read().unwrap();
            assert_eq!(current.delay, Duration::from_millis(70));
            assert_eq!(pixel(&current, 1), [0, 255, 0, 255]);
            current = current.next.unwrap().read().unwrap();
            assert_eq!(current.delay, Duration::from_millis(150));
            assert_eq!(pixel(&current, 1), CLEAR);
            assert_eq!(pixel(&current, 2), [255, 0, 0, 255]);
            current = current.next.unwrap().read().unwrap();
            assert_eq!(pixel(&current, 0), RED);
            assert_eq!(pixel(&current, 2), CLEAR);
            assert_eq!(current.delay, Duration::from_millis(100));
            if play + 1 < plays {
                current = current.next.unwrap().read().unwrap();
            }
        }
        assert_eq!(current.next.is_some(), repeat == Some(Repeat::Infinite));
    }
}

#[test]
fn webp_alpha_blend_partial_disposal_transparent_replace_and_plays() {
    for count in [1, 2, 0] {
        let mut current = DisplayFrame::open(webp_bytes(count)).unwrap();
        let plays = if count == 0 { 5 } else { count };
        for play in 0..plays {
            assert_eq!(current.delay, Duration::from_millis(123));
            assert_eq!(pixel(&current, 3), RED);
            current = current.next.unwrap().read().unwrap();
            assert_eq!(current.delay, Duration::from_millis(67));
            assert_eq!(pixel(&current, 0), RED);
            let mixed = pixel(&current, 3);
            assert_eq!(mixed[3], 255);
            assert!(mixed[1].abs_diff(128) <= 1 && mixed[2].abs_diff(127) <= 1);
            current = current.next.unwrap().read().unwrap();
            assert_eq!(current.delay, Duration::from_millis(13));
            assert_eq!(
                [
                    pixel(&current, 0),
                    pixel(&current, 1),
                    pixel(&current, 2),
                    pixel(&current, 3)
                ],
                [CLEAR, RED, CLEAR, CLEAR]
            );
            if play + 1 < plays {
                current = current.next.unwrap().read().unwrap();
            }
        }
        assert_eq!(current.next.is_some(), count == 0);
    }
}

#[test]
fn static_and_long_files_never_retain_a_frame_list() {
    for input in [
        gif_bytes(Some(Repeat::Infinite), 1),
        include_bytes!("fixtures/sample.png").to_vec(),
        include_bytes!("fixtures/sample.jpg").to_vec(),
    ] {
        assert!(DisplayFrame::open(input).unwrap().next.is_none());
    }
    let bytes = gif_bytes(None, 1024);
    let mut frame = DisplayFrame::open(bytes.clone()).unwrap();
    for _ in 1..1024 {
        let cursor = frame.next.unwrap();
        assert_eq!(cursor.retained_bytes(), bytes.len() + 12);
        frame = cursor.read().unwrap();
    }
    assert!(frame.next.is_none());
}

#[test]
fn malformed_and_oversized_animation_are_bounded() {
    let mut gif = gif_bytes(None, 4);
    gif[6..10].fill(255);
    assert!(DisplayFrame::open(gif).is_err());
    let mut webp = webp_bytes(1);
    let frame = webp.windows(4).position(|w| w == b"ANMF").unwrap() + 8;
    webp[frame + 6..frame + 9].fill(255);
    assert!(DisplayFrame::open(webp).is_err());
    let mut bad_later = webp_bytes(2);
    let last = bad_later.windows(4).rposition(|w| w == b"ANMF").unwrap() + 8;
    bad_later[last + 16..last + 20].copy_from_slice(b"????");
    let first = DisplayFrame::open(bad_later).unwrap();
    let second = first.next.unwrap().read().unwrap();
    assert!(second.next.unwrap().read().is_err());
    let bytes = webp_bytes(1);
    for n in 0..bytes.len() {
        assert!(DisplayFrame::open(bytes[..n].to_vec()).is_err());
    }
}

#[test]
fn imported_animation_preserves_original_encoding() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let vault = nxmd::vault::Vault::open(dir.path())?;
    for bytes in [gif_bytes(Some(Repeat::Finite(1)), 4), webp_bytes(2)] {
        let link = nxmd::attachments::import(&vault, Path::new("x.md"), &bytes)?;
        let installed = std::fs::read(dir.path().join(&link[4..link.len() - 1]))?;
        assert_eq!(installed, bytes);
        assert!(DisplayFrame::open(installed)?.next.is_some());
    }
    Ok(())
}
