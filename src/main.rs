#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod design;
mod diagnostics;
mod image_store;
#[cfg(windows)]
mod instance;
mod review;
mod theme;
pub mod ui;
use anyhow::{Context as _, Result};
use gpui::*;
use nxmd::portable;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        let message = format!("NXMD could not start.\n\n{error:#}");
        eprintln!("{message}");
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
            let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::w!("NXMD"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let root = portable::data_root()?;
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    let (preset, arg) = match first.as_deref().and_then(|arg| arg.to_str()) {
        Some("--theme=dark") => (Some(theme::Preset::Dark), args.next()),
        Some("--theme=bright") => (Some(theme::Preset::Bright), args.next()),
        Some("--theme=graphite") => (Some(theme::Preset::Graphite), args.next()),
        _ => (None, first),
    };
    if arg.as_deref() == Some(std::ffi::OsStr::new("--test-panic-log")) {
        // Diagnostic subprocesses only open a bounded log. They have no session or editor.
        diagnostics::init(&root)?;
        panic!("nxmd diagnostic self-test");
    }
    let file = arg
        .as_deref()
        .map(std::path::Path::new)
        .map(portable::SingleFile::file_argument)
        .transpose()?
        .flatten();
    if file.is_some() {
        anyhow::ensure!(args.next().is_none(), "Open one Markdown file at a time");
    }
    let acquired = portable::Portable::acquire(root.clone());
    #[cfg(windows)]
    if let (Some(path), Err(error)) = (&file, &acquired)
        && matches!(
            error.downcast_ref::<std::fs::TryLockError>(),
            Some(std::fs::TryLockError::WouldBlock)
        )
    {
        anyhow::ensure!(preset.is_none(), "A theme override requires a fresh launch");
        return instance::forward(path);
    }
    let owner = std::rc::Rc::new(
        acquired.with_context(|| format!("Cannot use portable data at {}", root.display()))?,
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
    let (session, mut publisher) = portable::publication::Publisher::load(&owner)
        .with_context(|| format!("Cannot load {}", session_path.display()))?;
    if arg.as_deref() == Some(std::ffi::OsStr::new("--upgrade-session")) {
        publisher.upgrade(&owner, &session, None)?;
        anyhow::ensure!(
            publisher.saved(),
            "Upgrade failed. Check session.json and the matching session.vN.backup.json before retrying."
        );
        return Ok(());
    }
    let selected = file
        .as_deref()
        .map(|path| {
            let file = portable::SingleFile::select(&owner, path)?;
            let doc = file.load(&owner)?;
            Ok::<_, anyhow::Error>((file, doc))
        })
        .transpose()?;
    let vault = match arg.map(PathBuf::from) {
        _ if selected.is_some() => None,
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
            if let Some(preset) = preset {
                preset.install(cx);
            } else {
                // The application owns the initial paint globals. A default is
                // not an explicit launch override of a saved preference.
                theme::GRAPHITE.install(cx);
            }
            zorite_editor::bind_keys(cx);
            ui::bind_workspace_keys(cx);
            let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("NXMD".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |w, cx| {
                    cx.new(|cx| {
                        let mut app =
                            ui::Workspace::start(w, cx, session, vault, workspace_owner, publisher);
                        app.start_files(selected, w, cx);
                        app
                    })
                },
            )
            .expect("Cannot open native window");
            cx.activate(true);
        });
    drop(owner);
    Ok(())
}
