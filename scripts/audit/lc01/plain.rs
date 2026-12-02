// Standalone GPUI control. No vault, recovery service, editor or application window.
use gpui::*;

struct Plain(bool);
impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let parent = self.0;
        div().id("surface").size_full().child("Window lifetime control").on_click(move |_, _, cx| {
            if parent { open(false, cx); }
        })
    }
}
fn open(parent: bool, cx: &mut App) {
    let title = if parent { "LC parent" } else { "LC child" };
    cx.open_window(WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(title.into()), ..Default::default() }),
        ..Default::default()
    }, move |_, cx| cx.new(|_| Plain(parent))).unwrap();
}
fn main() {
    gpui_platform::application().run(|cx| { open(true, cx); cx.activate(true); });
}
