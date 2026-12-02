"""Instrument a disposable GPUI example. The shipping package is built separately."""
from pathlib import Path

p = Path("vendor/gpui-pre-windows/src/picker.rs")
s = p.read_text(encoding="utf-8")
def once(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)
once("struct Worker {", """fn trace(event: &str) {
    use std::io::Write;
    let path = std::env::var_os("LC_WORKERS").unwrap();
    let tid = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
        "{event} {tid}").unwrap();
}

struct Worker {""")
once("let apartment = Apartment::new();", 'let apartment = Apartment::new();\n                if apartment.is_ok() { trace("initialized"); }')
once("job(apartment.as_ref()", 'trace("dispatched");\n                            job(apartment.as_ref()')
once("            })?;\n        Ok(Self", '                drop(apartment);\n                trace("uninitialized");\n            })?;\n        Ok(Self')
p.write_text(s, encoding="utf-8")

p = Path("vendor/gpui-pre-windows/src/dialog.rs")
s = p.read_text(encoding="utf-8")
once("pub(crate) struct DialogOwner {", """fn trace(event: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LC_WORKERS") else { return };
    let tid = unsafe { GetCurrentThreadId() };
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
        "native {tid} {event}").unwrap();
}

pub(crate) struct DialogOwner {""")
once("self.closed.store(true, Ordering::Release);", 'trace(format_args!("owner-close {:?}", self.hwnd));\n        self.closed.store(true, Ordering::Release);')
once("let result = unsafe { dialog.Show(owner) };", 'trace(format_args!("show {:?}", owner));\n    let result = unsafe { dialog.Show(owner) };\n    trace(format_args!("returned {:?}", result));')
once("let picker = CANCELLATION.with", 'trace(format_args!("cancel timer={timer}"));\n        let picker = CANCELLATION.with')
once("unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.log_err();\n                }",
     'let posted = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };\n                    trace(format_args!("posted-close {:?} {:?}", hwnd, posted));\n                }')
p.write_text(s, encoding="utf-8")
