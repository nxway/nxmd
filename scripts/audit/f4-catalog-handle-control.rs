// Windows-only disposable attribution driver for the production Catalog lifecycle.
use nxmd::{catalog::Catalog, vault::Vault};
use std::{path::Path, thread::sleep, time::{Duration, Instant}};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};

fn open(path: &Path) -> Catalog {
    let c = Catalog::new(Vault::open(path).unwrap());
    let start = Instant::now();
    loop {
        let s = c.snapshot();
        if s.ready && s.directories.values().any(|entries| !entries.is_empty()) {
            assert!(s.error.is_none(), "{:?}", s.error);
            return c;
        }
        assert!(start.elapsed() < Duration::from_secs(15));
        sleep(Duration::from_millis(10));
    }
}
fn main() {
    let root = tempfile::tempdir().unwrap();
    let a = root.path().join("A");
    let b = root.path().join("B");
    for path in [&a,&b] {
        std::fs::create_dir(path).unwrap();
        std::fs::write(path.join("note.md"), "stable").unwrap();
    }
    let mut catalog = open(&a);
    for block in 0..=10 {
        for _ in 0..if block == 0 {1} else {4} {
            drop(catalog);
            catalog=open(&b);
            drop(catalog);
            catalog=open(&a);
        }
        sleep(Duration::from_secs(if block==0 || block==10 {120} else {10}));
        let mut handles=0;
        assert_ne!(unsafe {GetProcessHandleCount(GetCurrentProcess(), &mut handles)},0);
        println!("block={block} handles={handles} ready={}",catalog.snapshot().ready);
    }
}
