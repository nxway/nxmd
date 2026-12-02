"""Instrument a disposable Windows build. The release tree never imports this module."""
from pathlib import Path


def insert(file, before, extra):
    p = Path(file)
    s = p.read_text(encoding='utf-8')
    assert s.count(before) == 1, (file, before)
    p.write_text(s.replace(before, extra + before), encoding='utf-8')


backend = 'vendor/gpui-pre-windows/src/'
w = backend + 'window.rs'
insert(w, 'fn get_module_handle() -> HMODULE', '''
pub(crate) fn lc_trace(hwnd: HWND, event: std::fmt::Arguments<'_>) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("F4_LC_TRACE") {
        let mut output = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(output, "pid={} hwnd={:?} {}", std::process::id(), hwnd, event).unwrap();
    }
}

impl Drop for WindowsDragDropHandler {
    fn drop(&mut self) {
        lc_trace(self.0.hwnd, format_args!("drop-target-drop strong={}", Rc::strong_count(&self.0)));
    }
}

impl Drop for WindowsWindowInner {
    fn drop(&mut self) {
        lc_trace(self.hwnd, format_args!("inner-drop"));
    }
}

''')
insert(w, '        register_drag_drop(&this)?;', '        lc_trace(hwnd, format_args!("register-target"));\n')
p = Path(w)
entry = 'impl Drop for WindowsWindow {\n    fn drop(&mut self) {'
s = p.read_text(encoding='utf-8')
assert s.count(entry) == 1
p.write_text(s.replace(entry, entry+'\n        lc_trace(self.0.hwnd, format_args!("platform-drop strong={}", Rc::strong_count(&self.0)));'), encoding='utf-8')
insert(w, '                this.dialog_owner.when_idle().await;', '                lc_trace(this.hwnd, format_args!("teardown-enter"));\n')
insert(w, '        inner.handle_msg(hwnd, msg, wparam, lparam)', '''
        if matches!(msg, WM_CLOSE | WM_DESTROY | WM_NCDESTROY) {
            lc_trace(hwnd, format_args!("message={} strong={}", msg, Rc::strong_count(&inner)));
        }
''')
# Record the real result while preserving error handling on either backend.
p = Path(w)
s = p.read_text(encoding='utf-8')
for handle in ('handle', 'hwnd'):
    call = f'RevokeDragDrop({handle})'
    if call in s:
        s = s.replace(call, call + f'.inspect(|_| lc_trace({handle}, format_args!("revoke-ok"))).inspect_err(|e| lc_trace({handle}, format_args!("revoke-error {{e:?}}")))')
p.write_text(s, encoding='utf-8')
insert(backend+'directx_renderer.rs', '        #[cfg(debug_assertions)]\n        if let Some(devices)', '        crate::window::lc_trace(self.hwnd, format_args!("renderer-drop"));\n')
# Launch the actual disk inspector using the existing recovery shortcut in this diagnostic build.
insert('src/review.rs', '    cx.open_window(\n        WindowOptions {\n            titlebar: Some(TitlebarOptions {\n                title: Some("nxmd — Recovered draft"', '''
    if std::env::var_os("F4_LC_DISK").is_some() {
        let disk = Vault::open(&candidate.draft.vault)?.load(&candidate.draft.note)?;
        return inspect(disk.text, cx);
    }
''')
insert('src/review.rs', 'impl Review {', '''
impl Drop for Review {
    fn drop(&mut self) {
        use std::io::Write;
        if let Some(p) = std::env::var_os("F4_LC_TRACE") {
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap(),
                     "pid={} review-entity-drop", std::process::id()).unwrap();
        }
    }
}
''')
