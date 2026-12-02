// Disposable control using application-initiated GPUI removal, also during a native dialog.
use gpui::*;
use std::{path::PathBuf, time::Duration};

struct Plain;
impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Window ownership control")
    }
}
fn open(title: &'static str, cx: &mut App) -> WindowHandle<Plain> {
    cx.open_window(WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(title.into()), ..Default::default() }),
        ..Default::default()
    }, |_, cx| cx.new(|_| Plain)).unwrap()
}
fn main() {
    gpui_platform::application().run(|cx| {
        let _parent=open("LC parent",cx);
        cx.activate(true);
        let request=PathBuf::from(std::env::var_os("F4_LC_REQUEST").unwrap());
        cx.spawn(async move |cx| {
            let mut child=None;
            loop {
                cx.background_executor().timer(Duration::from_millis(35)).await;
                let Ok(command)=std::fs::read_to_string(&request) else {continue};
                std::fs::remove_file(&request).unwrap();
                cx.update(|cx| match command.trim() {
                    "open" => child=Some(open("LC child",cx)),
                    "dialog" => {
                        let rx=cx.prompt_for_paths(PathPromptOptions {
                            files:false,directories:true,multiple:false,prompt:Some("Choose fixture".into())
                        });
                        cx.spawn(async move |_| { let _result=rx.await; }).detach();
                    }
                    "remove" => child.take().unwrap().update(cx,|_,w,_|w.remove_window()).unwrap(),
                    _ => panic!("unknown diagnostic command")
                });
            }
        }).detach();
    });
}
