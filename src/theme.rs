//! Single palette catalogue. Packed values are RGB except the explicitly named RGBA tokens.
//! An owned active palette and immutable presets share a strict, complete wire format.
use gpui::{App, Global, font, rgb, rgba};
use serde::{Deserialize, Serialize};
use zorite_editor::{EditorPaint, SyntaxStyle};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    #[default]
    Graphite,
    Dark,
    Bright,
}
impl Global for Preset {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub name: &'static str,
    pub group: &'static str,
    pub label: &'static str,
}
impl Token {
    pub fn alpha(self) -> bool {
        self.name.ends_with("_rgba")
    }
}
pub fn hex(value: u32, alpha: bool) -> String {
    if alpha {
        format!("#{value:08X}")
    } else {
        format!("#{value:06X}")
    }
}
pub fn parse_hex(text: &str, alpha: bool) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != if alpha { 8 } else { 6 } || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// Serde also accepts positional arrays for structs. Restrict v1 inputs to
/// maps and pass the live map through so duplicate keys reach the derive.
pub(crate) struct Object<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct Named<T>(std::marker::PhantomData<T>);

        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Named<T> {
            type Value = Object<T>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object with named fields")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                T::deserialize(serde::de::value::MapAccessDeserializer::new(map)).map(Object)
            }
        }

        input.deserialize_map(Named(std::marker::PhantomData))
    }
}

// Keep controls, resets, validation and serialization exhaustive by construction.
macro_rules! palettes {
    ($($key:ident: $graphite:literal, $dark:literal, $bright:literal, $group:literal, $label:literal;)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(try_from="Object<ColorFile>", into="ColorFile")]
        pub struct Palette { $(pub $key: u32,)+ }
        impl Global for Palette {}
        pub const GRAPHITE: Palette = Palette { $($key: $graphite,)+ };
        pub const DARK: Palette = Palette { $($key: $dark,)+ };
        pub const BRIGHT: Palette = Palette { $($key: $bright,)+ };
        pub const TOKENS: &[Token] = &[$(Token { name:stringify!($key), group:$group, label:$label },)+];
        impl Palette {
            pub fn get(&self, t:Token)->u32 {
                match t.name { $(stringify!($key)=>self.$key,)+ _=>unreachable!() }
            }
            pub fn set(&mut self, t:Token, value:u32) {
                debug_assert!(t.alpha() || value <= 0xffffff);
                match t.name { $(stringify!($key)=>self.$key=value,)+ _=>unreachable!() }
            }
        }
        #[derive(Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ColorFile { $($key:String,)+ }
        impl From<Palette> for ColorFile {
            fn from(p: Palette) -> Self {
                Self { $($key:hex(p.$key,stringify!($key).ends_with("_rgba")),)+ }
            }
        }
        impl TryFrom<Object<ColorFile>> for Palette {
            type Error=String;
            fn try_from(Object(file): Object<ColorFile>)->Result<Self,Self::Error> {
                Ok(Self { $($key:parse_hex(&file.$key,stringify!($key).ends_with("_rgba"))
                    .ok_or_else(|| format!("Invalid color for {}",stringify!($key)))?,)+ })
            }
        }
    }
}

palettes! {
    canvas:           0x171717, 0x202020, 0xfafafa, "Shell", "Canvas";
    explorer:         0x111111, 0x181818, 0xeeeeee, "Shell", "Explorer";
    surface:          0x222222, 0x2a2a2a, 0xffffff, "Shell", "Raised surface";
    border:           0x343434, 0x414141, 0xcdcdcd, "Shell", "Border";
    text:             0xdedede, 0xe7e7e7, 0x242424, "Shell", "Interface text";
    muted:            0xa2a2a2, 0xababab, 0x595959, "Shell", "Secondary text";
    icon:             0xb9b9b9, 0xbfbfbf, 0x515151, "Shell", "Icons";
    hover:            0x303030, 0x383838, 0xe1e1e1, "Shell", "Hover";
    pressed:          0x404040, 0x494949, 0xd0d0d0, "Shell", "Pressed";
    focus:            0xe3545b, 0xdcdcdc, 0x393939, "Shell", "Focus indicator";
    tree_selected:    0x352124, 0x343434, 0xdcdcdc, "Shell", "Selected file";
    tab_strip:        0x111111, 0x181818, 0xeeeeee, "Shell", "Tab strip";
    tab_active:       0x222222, 0x2e2e2e, 0xffffff, "Shell", "Active tab";
    tab_indicator:    0xc02f36, 0xdcdcdc, 0x333333, "Shell", "Tab indicator";
    accent:           0xff858b, 0xf1f1f1, 0x222222, "Actions & status", "Accent text";
    accent_fill:      0xc02f36, 0xdedede, 0x313131, "Actions & status", "Primary fill";
    on_accent:        0xffffff, 0x111111, 0xffffff, "Actions & status", "Primary text";
    action_hover:     0xd5373e, 0xffffff, 0x131313, "Actions & status", "Primary hover";
    danger:           0xff858b, 0xffffff, 0x111111, "Actions & status", "Warning text";
    status:           0xb0b0b0, 0xb7b7b7, 0x525252, "Actions & status", "Save label";
    status_bar:       0x111111, 0x181818, 0xeeeeee, "Actions & status", "Status bar";
    status_ok:        0xe3545b, 0xdcdcdc, 0x393939, "Actions & status", "Normal indicator";
    status_issue:     0xff858b, 0xffffff, 0x111111, "Actions & status", "Issue indicator";
    editor_text:      0xdedede, 0xe7e7e7, 0x242424, "Editor", "Document text";
    caret:            0xffffff, 0xffffff, 0x101010, "Editor", "Caret";
    selection_rgba:   0xc83e4866, 0xffffff36, 0x00000030, "Editor", "Selection";
    line_rgba:        0xffffff09, 0xffffff0a, 0x00000009, "Editor", "Active line";
    placeholder:      0x969696, 0x9b9b9b, 0x666666, "Editor", "Placeholder";
    row_grip:         0x919191, 0xa0a0a0, 0x696969, "Editor", "Block grip";
    find_rgba:        0xe7b24d38, 0xffffff26, 0x00000021, "Search", "Find matches";
    find_active:      0x784e19, 0x616161, 0xb2b2b2, "Search", "Current match";
    jump_rgba:        0xff737440, 0xffffff30, 0x00000028, "Search", "Other jump ranges";
    jump_active:      0x773138, 0x626262, 0xbcbcbc, "Search", "Navigation target";
    result:           0x382427, 0x3d3d3d, 0xdadada, "Search", "Selected result";
    marker:           0x919191, 0xa0a0a0, 0x696969, "Markdown", "Syntax markers";
    heading:          0xf5f5f5, 0xffffff, 0x101010, "Markdown", "Headings";
    link:             0xff898e, 0xfafafa, 0x131313, "Markdown", "Links";
    code:             0xf3b5a1, 0xf2f2f2, 0x242424, "Markdown", "Inline code";
    code_bg_rgba:     0xffffff10, 0xffffff10, 0x0000000e, "Markdown", "Code background";
    tag:              0xe3b7ba, 0xd8d8d8, 0x303030, "Markdown", "Tags";
    quote:            0xb1b1b1, 0xbcbcbc, 0x545454, "Markdown", "Quotes";
    rule:             0x494949, 0x545454, 0xb5b5b5, "Markdown", "Rules";
    mark_rgba:        0xffcc553d, 0xffffff33, 0x00000030, "Markdown", "Highlights";
    alert_note:       0x95c6ee, 0xdcdcdc, 0x343434, "Callouts", "Note";
    alert_tip:        0x9accae, 0xdcdcdc, 0x343434, "Callouts", "Tip";
    alert_important:  0xc9b2ef, 0xffffff, 0x111111, "Callouts", "Important";
    alert_warning:    0xebbf75, 0xffffff, 0x1f1f1f, "Callouts", "Warning";
    alert_caution:    0xff878c, 0xffffff, 0x111111, "Callouts", "Caution";
    grid:             0x575757, 0x606060, 0xaeaeae, "Tables & media", "Grid lines";
    grid_shade_rgba:  0xffffff0f, 0xffffff10, 0x0000000c, "Tables & media", "Row shading";
    cell_outline:     0xd15d63, 0xd6d6d6, 0x393939, "Tables & media", "Active cell";
    scroll_thumb:     0x898989, 0x909090, 0x797979, "Tables & media", "Table scrollbar";
    media_grip:       0xff8187, 0xf0f0f0, 0x303030, "Tables & media", "Image handle";
    grid_control:     0xc02f36, 0xdedede, 0x313131, "Tables & media", "Table control";
    grid_ink:         0xffffff, 0x111111, 0xffffff, "Tables & media", "Control symbol";
    popup:            0x222222, 0x292929, 0xffffff, "Popovers", "Panel";
    popup_border:     0x494949, 0x525252, 0xb7b7b7, "Popovers", "Panel border";
    popup_text:       0xdedede, 0xe7e7e7, 0x242424, "Popovers", "Menu text";
    popup_hover:      0x303030, 0x383838, 0xe1e1e1, "Popovers", "Menu hover";
    tooltip:          0x262626, 0x303030, 0xffffff, "Popovers", "Tooltip";
    scrim_rgba:       0x00000068, 0x00000070, 0x00000024, "Popovers", "Backdrop";
}

impl Preset {
    pub fn palette(self) -> &'static Palette {
        match self {
            Self::Graphite => &GRAPHITE,
            Self::Dark => &DARK,
            Self::Bright => &BRIGHT,
        }
    }

    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        self.palette().install(cx);
    }
}

impl Palette {
    pub fn install(&self, cx: &mut App) {
        let p = self;
        cx.set_global(*p);
        cx.set_global(EditorPaint {
            caret: rgb(p.caret).into(),
            selection: rgba(p.selection_rgba).into(),
            active_line: rgba(p.line_rgba).into(),
            placeholder: rgb(p.placeholder).into(),
            find: (rgba(p.find_rgba).into(), rgb(p.find_active).into()),
            jump: (rgba(p.jump_rgba).into(), rgb(p.jump_active).into()),
            scroll_thumb: rgb(p.scroll_thumb).into(),
            outline: rgb(p.cell_outline).into(),
            control: rgb(p.accent_fill).into(),
            on_control: rgb(p.on_accent).into(),
            grip: rgb(p.media_grip).into(),
            row_grip: rgb(p.row_grip).into(),
            grid_control: rgb(p.grid_control).into(),
            grid_ink: rgb(p.grid_ink).into(),
        });
        cx.set_global(zorite_editor::PlainMenu(p.markdown_style()));
    }
}

pub fn palette(cx: &App) -> Palette {
    cx.try_global::<Palette>().copied().unwrap_or(GRAPHITE)
}

impl Palette {
    pub fn markdown_style(&self) -> SyntaxStyle {
        SyntaxStyle {
            block_label: None,
            block_label_gen: 0,
            block_ref_count: None,
            marker: rgb(self.marker).into(),
            heading: Some(rgb(self.heading).into()),
            grid: rgb(self.grid).into(),
            grid_shade: rgba(self.grid_shade_rgba).into(),
            code: rgb(self.code).into(),
            code_bg: rgba(self.code_bg_rgba).into(),
            link: rgb(self.link).into(),
            tag: rgb(self.tag).into(),
            quote: rgb(self.quote).into(),
            alert_note: rgb(self.alert_note).into(),
            alert_tip: rgb(self.alert_tip).into(),
            alert_important: rgb(self.alert_important).into(),
            alert_warning: rgb(self.alert_warning).into(),
            alert_caution: rgb(self.alert_caution).into(),
            alert_icons: None,
            rule: rgb(self.rule).into(),
            mark_bg: rgba(self.mark_rgba).into(),
            popover_bg: rgb(self.popup).into(),
            popover_border: rgb(self.popup_border).into(),
            popover_fg: rgb(self.popup_text).into(),
            popover_hover: rgb(self.popup_hover).into(),
            popover_divider: rgb(self.border).into(),
            popover_danger: rgb(self.danger).into(),
            mono: font("Consolas"),
            property_icon: None,
        }
    }
}

fn luminance(c: u32) -> f64 {
    let channel = |shift: usize| {
        let v = f64::from((c >> shift) & 255) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

pub fn contrast(fg: u32, bg: u32) -> f64 {
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_contrast_and_default() {
        assert_eq!(Preset::default(), Preset::Graphite);
        for p in [GRAPHITE, DARK, BRIGHT] {
            for (fg, bg) in [
                (p.text, p.canvas),
                (p.text, p.surface),
                (p.muted, p.explorer),
                (p.on_accent, p.accent_fill),
                (p.on_accent, p.action_hover),
                (p.link, p.canvas),
                (p.heading, p.canvas),
                (p.code, p.canvas),
                (p.text, p.find_active),
                (p.text, p.jump_active),
                (p.status, p.explorer),
                (p.text, p.result),
                (p.text, p.tree_selected),
            ] {
                let (a, b) = (luminance(fg), luminance(bg));
                assert!(
                    (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                    "{fg:x} over {bg:x}"
                );
            }
        }
    }

    #[test]
    fn windows_icon_contains_every_target_size() {
        let data = include_bytes!("../assets/brand/nxmd.ico");
        assert_eq!(&data[..6], &[0, 0, 1, 0, 6, 0]);
        for (i, size) in [16u32, 24, 32, 48, 64, 256].into_iter().enumerate() {
            let entry = &data[6 + 16 * i..][..16];
            assert_eq!(&entry[..2], &[size as u8; 2]);
            let len = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let start = u32::from_le_bytes(entry[12..].try_into().unwrap()) as usize;
            let png = &data[start..][..len];
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            let frame = image::load_from_memory(png).unwrap().to_rgba8();
            for x in [0, size - 1] {
                for y in [0, size - 1] {
                    assert_eq!(frame.get_pixel(x, y)[3], 0);
                }
            }
            assert_eq!(frame.get_pixel(size / 2, size / 6).0, [25, 26, 28, 255]);
            assert!(
                frame
                    .pixels()
                    .any(|p| p[0] > 150 && p[1] < 65 && p[3] == 255)
            );
            for d in [16, 20] {
                assert_eq!(&png[d..d + 4], &size.to_be_bytes());
            }
            if size <= 32 {
                check_small_mark(&frame);
            }
        }
    }

    fn check_small_mark(frame: &image::RgbaImage) {
        let size = frame.width();
        let stem = size / 8;
        let inset = stem - 1;
        let top = size * 5 / 16;
        let cross = size * 5 / 8;
        let ink = |x, y| frame.get_pixel(x, y)[0] > 150;

        // A crisp stem, an empty channel and four separate arms.
        for y in top..size - top {
            for x in inset..inset + stem {
                assert_eq!(frame.get_pixel(x, y).0, [192, 47, 54, 255]);
            }
            for x in [inset + stem, cross] {
                assert_eq!(frame.get_pixel(x, y).0, [25, 26, 28, 255]);
            }
        }
        assert!(ink(cross + 1, size / 2 - 2));
        assert!(!ink(cross + 1, size / 2 - 1));

        // Compare solid ink instead of antialias shades. The inner span
        // ends before the diagonal of the N enters the left half.
        for y in top..size / 2 {
            for d in 1..size - cross - inset {
                let set = ink(cross + d, y);
                assert_eq!(ink(cross + d, size - 1 - y), set);
                if d <= stem {
                    assert_eq!(ink(cross - d, y), set);
                    assert_eq!(ink(cross - d, size - 1 - y), set);
                }
            }
        }
    }
}
