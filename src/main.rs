#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod design;
mod diagnostics;
mod image_store;
mod review;
mod theme;
pub mod ui;
use anyhow::{Context as _, Result};
use gpui::*;
use nxmd::{config::Session, portable};
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        let message = format!("nxmd could not start.\n\n{error:#}");
        eprintln!("{message}");
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
            let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::w!("nxmd"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let root = portable::data_root()?;
    let arg = std::env::args_os().nth(1);
    if arg.as_deref() == Some(std::ffi::OsStr::new("--test-panic-log")) {
        // Diagnostic subprocesses only open a bounded log. They have no session or editor.
        diagnostics::init(&root)?;
        panic!("nxmd diagnostic self-test");
    }
    let owner = std::rc::Rc::new(
        portable::Portable::acquire(root.clone())
            .with_context(|| format!("Cannot use portable data at {}", root.display()))?,
    );
    if arg.as_deref() == Some(std::ffi::OsStr::new("--migrate-legacy")) {
        let base =
            std::env::var_os("LOCALAPPDATA").context("Legacy LOCALAPPDATA is unavailable")?;
        let legacy = PathBuf::from(base).join("nxmd");
        anyhow::ensure!(
            legacy.is_absolute(),
            "Legacy profile location must be absolute"
        );
        return owner
            .import(&legacy)
            .with_context(|| format!("Cannot import {}", legacy.display()));
    }
    let session_path = owner
        .prepare()
        .with_context(|| format!("Portable profile must be writable: {}", root.display()))?;
    diagnostics::init(&root).context("Cannot open portable diagnostics")?;
    let session = Session::load(&session_path)
        .with_context(|| format!("Cannot load {}", session_path.display()))?;
    let vault = match arg.map(PathBuf::from) {
        Some(path) => Some(owner.open_vault(&path)?),
        None => session
            .vault
            .as_ref()
            .filter(|p| p.is_dir())
            .map(|p| owner.open_vault(p))
            .transpose()?,
    };
    let workspace_owner = owner.clone();
    gpui_platform::application()
        .with_assets(design::Assets)
        .run(move |cx| {
            zorite_editor::bind_keys(cx);
            ui::bind_quick_open_keys(cx);
            cx.bind_keys([
                KeyBinding::new("f5", ui::RefreshExplorer, None),
                KeyBinding::new("ctrl-shift-r", ui::Recover, None),
                KeyBinding::new("escape", ui::DismissMenu, None),
                KeyBinding::new("ctrl-s", ui::Save, None),
                KeyBinding::new("ctrl-w", ui::CloseTab, None),
                KeyBinding::new("ctrl-shift-l", ui::ToggleSidebar, None),
                KeyBinding::new("ctrl-o", ui::OpenVault, None),
                KeyBinding::new("ctrl-n", ui::NewNote, None),
            ]);
            let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("nxmd".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |w, cx| {
                    cx.new(|cx| ui::Workspace::from_session(w, cx, session, vault, workspace_owner))
                },
            )
            .expect("Cannot open native window");
            cx.activate(true);
        });
    drop(owner);
    Ok(())
}
