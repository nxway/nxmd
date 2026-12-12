// The pinned GPUI Windows platform loads group icon 1 from the application module.
// Use the installed Windows SDK, keeping Linux builds and the dependency graph intact.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/nxmd.ico");
    println!("cargo:rerun-if-changed=assets/brand/app.rc");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if env::var("TARGET").unwrap() != "x86_64-pc-windows-msvc"
        || env::var_os("CARGO_FEATURE_DESKTOP").is_none()
    {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let res = out.join("nxmd.res");
    let rc = out.join("nxmd.rc");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    fs::write(
        &rc,
        include_str!("assets/brand/app.rc")
            .replace("@NUMBERS@", &numbers)
            .replace("@VERSION@", version),
    )
    .unwrap();
    // rc.exe isn't always on PATH outside a VS developer shell.
    let mut compilers = Vec::new();
    if let Some(root) = env::var_os("ProgramFiles(x86)") {
        let bin = PathBuf::from(root).join("Windows Kits/10/bin");
        for entry in fs::read_dir(bin).into_iter().flatten().flatten() {
            let path = entry.path().join("x64/rc.exe");
            if path.is_file() {
                compilers.push(path);
            }
        }
    }
    compilers.sort();
    let compiler = compilers.pop().unwrap_or_else(|| "rc.exe".into());
    let status = Command::new(compiler)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg(rc)
        .status()
        .expect("Windows SDK resource compiler required for the NXMD icon");
    assert!(status.success(), "Failed to compile NXMD resources");
    println!("cargo:rustc-link-arg-bin=nxmd={}", res.display());
}
