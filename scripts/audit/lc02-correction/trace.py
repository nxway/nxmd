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
