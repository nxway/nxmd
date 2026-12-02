#![windows_subsystem = "windows"]
// Disposable GPUI application. Each command exercises the actual Windows platform.
use gpui::*;
use std::{io::Write, path::PathBuf, time::Duration};

struct Surface;
impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Native modal ownership")
    }
}
fn window(title: &'static str, cx: &mut App) -> WindowHandle<Surface> {
    cx.open_window(
        WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Surface),
    )
    .unwrap()
}
fn receipt(tag: &str, value: impl std::fmt::Display) {
    let path = std::env::var_os("LC_RECEIPTS").unwrap();
    writeln!(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap(),
        "{tag} {value}"
    )
    .unwrap();
}
fn options(folder: bool) -> PathPromptOptions {
    PathPromptOptions {
        files: !folder,
        directories: folder,
        multiple: false,
        prompt: Some("Confirm selection".into()),
    }
}
// The driver focuses a real HWND. Confirm the same native owner on the GPUI
// foreground thread before issuing a request from this timer-driven example.
fn activate_owner(title: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut std::ffi::c_void;
        fn SetActiveWindow(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn GetActiveWindow() -> *mut std::ffi::c_void;
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
    }
    let title: Vec<_> = title.encode_utf16().chain([0]).collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        assert!(!hwnd.is_null());
        receipt(
            "owner-before",
            format!(
                "{hwnd:?} active={:?} foreground={:?}",
                GetActiveWindow(),
                GetForegroundWindow()
            ),
        );
        SetActiveWindow(hwnd);
        assert_eq!(GetActiveWindow(), hwnd);
    }
}
fn main() {
    gpui_platform::application().run(|cx| {
        let _parent = window("LC primary", cx);
        let mut child = Some(window("LC secondary", cx));
        cx.activate(true);
        let path = PathBuf::from(std::env::var_os("LC_COMMAND").unwrap());
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(25))
                    .await;
                let Ok(command) = std::fs::read_to_string(&path) else {
                    continue;
                };
                std::fs::remove_file(&path).unwrap();
                cx.update(|cx| match command.trim() {
                    "remove" => child
                        .take()
                        .unwrap()
                        .update(cx, |_, w, _| w.remove_window())
                        .unwrap(),
                    "quit" => cx.quit(),
                    "save" => {
                        activate_owner("LC primary");
                        let dir = PathBuf::from(std::env::var_os("LC_FIXTURE").unwrap());
                        let rx = cx.prompt_for_new_path(&dir, Some("新しい Ω.md"));
                        cx.spawn(async move |_| match rx.await.unwrap() {
                            Ok(Some(p)) => receipt("save", p.display()),
                            other => receipt("save", format!("{other:?}")),
                        })
                        .detach();
                    }
                    op => {
                        activate_owner(if op == "queue" {
                            "LC secondary"
                        } else {
                            "LC primary"
                        });
                        let rx = cx.prompt_for_paths(options(op != "file"));
                        if op == "queue" || op == "shutdown" {
                            // These calls capture the same owner synchronously, before Show starts.
                            let count = if op == "queue" { 30 } else { 1 };
                            let abandoned: Vec<_> = (0..count)
                                .map(|_| cx.prompt_for_paths(options(true)))
                                .collect();
                            let last = cx.prompt_for_paths(options(true));
                            if op == "queue" {
                                let excess = cx.prompt_for_paths(options(true));
                                cx.spawn(async move |_| {
                                    receipt("limit", format!("{:?}", excess.await))
                                })
                                .detach();
                            }
                            drop(abandoned);
                            cx.spawn(async move |_| {
                                receipt("pending", format!("{:?}", last.await))
                            })
                            .detach();
                        }
                        let op = op.to_string();
                        cx.spawn(async move |_| match rx.await {
                            Ok(Ok(Some(paths))) => receipt(&op, paths[0].display()),
                            Ok(Ok(None)) => receipt(&op, "cancelled"),
                            other => receipt(&op, format!("{other:?}")),
                        })
                        .detach();
                    }
                });
            }
        })
        .detach();
    });
    receipt("platform", "exited");
}
