// Standalone GPUI control. No vault, recovery service, editor or application window.
use gpui::*;
use std::time::Duration;

struct Plain;
impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Window lifetime control")
    }
}
fn open(title: &'static str, cx: &mut App) {
    cx.open_window(WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(title.into()), ..Default::default() }),
        ..Default::default()
    }, |_, cx| cx.new(|_| Plain)).unwrap();
}
fn main() {
    gpui_platform::application().run(|cx| {
        open("LC parent", cx);
        cx.activate(true);
        let request = std::env::var_os("F4_LC_REQUEST").unwrap();
        cx.spawn(async move |cx| loop {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            if std::fs::remove_file(&request).is_ok() {
                cx.update(|cx| open("LC child", cx));
            }
        }).detach();
    });
}
