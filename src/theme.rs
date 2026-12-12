//! Single palette catalogue. Packed values are RGB except the explicitly named RGBA tokens.
//! Presets are launch choices. Readers borrow stable data without cloning it in paint loops.
use gpui::{App, Global, font, rgb, rgba};
use zorite_editor::{EditorPaint, SyntaxStyle};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    #[default]
    Graphite,
    Dark,
    Bright,
}
impl Global for Preset {}

macro_rules! palettes {
    ($($key:ident: $graphite:literal, $dark:literal, $bright:literal;)+) => {
        pub struct Palette { $(pub $key: u32,)+ }
        pub const GRAPHITE: Palette = Palette { $($key: $graphite,)+ };
        pub const DARK: Palette = Palette { $($key: $dark,)+ };
        pub const BRIGHT: Palette = Palette { $($key: $bright,)+ };
    }
}

palettes! {
    // Graphite, Dark, Bright
    canvas:         0x171717, 0x202020, 0xfafafa;
    explorer:       0x111111, 0x181818, 0xeeeeee;
    surface:        0x222222, 0x2a2a2a, 0xffffff;
    border:         0x343434, 0x414141, 0xcdcdcd;
    text:           0xdedede, 0xe7e7e7, 0x242424;
    muted:          0xa2a2a2, 0xababab, 0x595959;
    icon:           0xb9b9b9, 0xbfbfbf, 0x515151;
    hover:          0x303030, 0x383838, 0xe1e1e1;
    pressed:        0x404040, 0x494949, 0xd0d0d0;
    focus:          0xe3545b, 0xdcdcdc, 0x393939;
    accent:         0xff858b, 0xf1f1f1, 0x222222;
    accent_fill:    0xc02f36, 0xdedede, 0x313131;
    on_accent:      0xffffff, 0x111111, 0xffffff;
    action_hover:   0xd5373e, 0xffffff, 0x131313;
    danger:         0xff858b, 0xffffff, 0x111111;
    status:         0xb0b0b0, 0xb7b7b7, 0x525252;
    tree_selected:  0x352124, 0x343434, 0xdcdcdc;
    tab_strip:      0x111111, 0x181818, 0xeeeeee;
    tab_active:     0x222222, 0x2e2e2e, 0xffffff;
    tab_indicator:  0xc02f36, 0xdcdcdc, 0x333333;
    popup:          0x222222, 0x292929, 0xffffff;
    popup_border:   0x494949, 0x525252, 0xb7b7b7;
    tooltip:        0x262626, 0x303030, 0xffffff;
    scrim_rgba:     0x00000068, 0x00000070, 0x00000024;
    result:         0x382427, 0x3d3d3d, 0xdadada;
    // Editor overlays. Keep UI selections independent of link/syntax colors.
    caret:          0xffffff, 0xffffff, 0x101010;
    selection_rgba: 0xc83e4866, 0xffffff36, 0x00000030;
    line_rgba:      0xffffff09, 0xffffff0a, 0x00000009;
    placeholder:    0x969696, 0x9b9b9b, 0x666666;
    find_rgba:      0xe7b24d38, 0xffffff26, 0x00000021;
    find_active:    0x784e19, 0x616161, 0xb2b2b2;
    jump_rgba:      0xff737440, 0xffffff30, 0x00000028;
    jump_active:    0x773138, 0x626262, 0xbcbcbc;
    // Live Preview
    marker:         0x919191, 0xa0a0a0, 0x696969;
    heading:        0xf5f5f5, 0xffffff, 0x101010;
    link:           0xff898e, 0xfafafa, 0x131313;
    code:           0xf3b5a1, 0xf2f2f2, 0x242424;
    code_bg_rgba:   0xffffff10, 0xffffff10, 0x0000000e;
    tag:            0xe3b7ba, 0xd8d8d8, 0x303030;
    quote:          0xb1b1b1, 0xbcbcbc, 0x545454;
    rule:           0x494949, 0x545454, 0xb5b5b5;
    mark_rgba:      0xffcc553d, 0xffffff33, 0x00000030;
    alert_note:     0x95c6ee, 0xdcdcdc, 0x343434;
    alert_tip:      0x9accae, 0xdcdcdc, 0x343434;
    alert_important:0xc9b2ef, 0xffffff, 0x111111;
    alert_warning:  0xebbf75, 0xffffff, 0x1f1f1f;
    alert_caution:  0xff878c, 0xffffff, 0x111111;
    grid:           0x575757, 0x606060, 0xaeaeae;
    grid_shade_rgba:0xffffff0f, 0xffffff10, 0x0000000c;
    cell_outline:   0xd15d63, 0xd6d6d6, 0x393939;
    scroll_thumb:   0x898989, 0x909090, 0x797979;
    media_grip:     0xff8187, 0xf0f0f0, 0x303030;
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
        let p = self.palette();
        cx.set_global(self);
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
        });
        cx.set_global(zorite_editor::PlainMenu(p.markdown_style()));
    }
}

pub fn palette(cx: &App) -> &'static Palette {
    cx.try_global::<Preset>()
        .copied()
        .unwrap_or_default()
        .palette()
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
            popover_fg: rgb(self.text).into(),
            popover_hover: rgb(self.hover).into(),
            popover_divider: rgb(self.border).into(),
            popover_danger: rgb(self.danger).into(),
            mono: font("Consolas"),
            property_icon: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            for d in [16, 20] {
                assert_eq!(&png[d..d + 4], &size.to_be_bytes());
            }
        }
    }
}
