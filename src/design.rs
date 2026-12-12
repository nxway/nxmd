//! Small native primitives; icons are original embedded SVG paths (no framework).
use crate::theme::{Palette, palette};
use gpui::*;

// C1.1 stays red even in the neutral themes.
pub fn logo(width: f32) -> Svg {
    svg()
        .path("c11")
        .w(px(width))
        .h(px(width * 35. / 76.))
        .flex_shrink_0()
        .text_color(rgb(0xc02f36))
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(match path {
            "image" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/image.svg") as &[u8],
            )),
            "note" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/note.svg") as &[u8],
            )),
            "folder" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/folder.svg") as &[u8],
            )),
            "chevron" => Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../assets/icons/chevron.svg"
            ) as &[u8])),
            "down" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/down.svg") as &[u8],
            )),
            "plus" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/plus.svg") as &[u8],
            )),
            "folder-plus" => Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../assets/icons/folder-plus.svg"
            ) as &[u8])),
            "close" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/close.svg") as &[u8],
            )),
            "panel" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/panel.svg") as &[u8],
            )),
            "c11" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/brand/c11.svg") as &[u8],
            )),
            "settings" => Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../assets/icons/settings.svg"
            ) as &[u8])),
            "dots" => Some(std::borrow::Cow::Borrowed(
                include_bytes!("../assets/icons/dots.svg") as &[u8],
            )),
            _ => None,
        })
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
pub fn icon(colors: Palette, name: &'static str) -> Svg {
    svg()
        .path(name)
        .size(px(16.))
        .text_color(rgb(colors.icon))
        .flex_shrink_0()
}
pub fn button(
    colors: Palette,
    id: impl Into<ElementId>,
    glyph: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(colors.hover)))
        .active(move |s| s.bg(rgb(colors.pressed)))
        .tooltip(move |_, cx| cx.new(|_| Tip(label.into())).into())
        .child(icon(colors, glyph))
}
struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = palette(cx);
        div()
            .px_2()
            .py_1()
            .bg(rgb(colors.tooltip))
            .border_1()
            .border_color(rgb(colors.border))
            .text_color(rgb(colors.text))
            .text_size(px(12.))
            .child(self.0.clone())
    }
}
pub fn tip(text: SharedString, cx: &mut App) -> AnyView {
    cx.new(|_| Tip(text)).into()
}
