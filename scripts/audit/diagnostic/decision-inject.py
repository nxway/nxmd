"""Inject observations into a disposable candidate checkout and its private registry."""
import os
from pathlib import Path
import sys
import subprocess

root = Path.cwd()
sha = "36ce3c6d6288fe35492705f0f996a0990d35c072"
assert subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip() == sha
assert os.environ["RS_DISPOSABLE"] == "1"
def sub(file, a, b):
    p = Path(file)
    s = p.read_text(encoding="utf-8")
    assert s.count(a) == 1, (file, a, s.count(a))
    p.write_text(s.replace(a,b), encoding="utf-8")
def append(file, s):
    with open(file, "a", encoding="utf-8") as f: f.write(s)
logger = """
fn rslog(data: std::fmt::Arguments<'_>) {
    use std::{io::Write, sync::{Mutex, OnceLock}};
    static FILE: OnceLock<Mutex<std::fs::File>> = OnceLock::new();
    if let Some(path) = std::env::var_os("RS_TRACE") {
        let f = FILE.get_or_init(|| Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()));
        let mut f=f.lock().unwrap();
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
        writeln!(f,"{} {} {}", now, std::process::id(),data).unwrap();
    }
}
"""
registry = Path(os.environ["CARGO_HOME"]).resolve()
assert registry.name == "rs-private-registry"
platform, = registry.glob("registry/src/*/gpui-pre-windows-0.3.12/src/platform.rs")
append(platform, logger)
s = "                if !self.inner.translate_accelerator(&msg) {"
sub(platform,s,'''                if matches!(msg.message, 0x100..=0x102) {
                    rslog(format_args!("native hwnd={:?} queue_ms={} msg={} key={}",msg.hwnd,msg.time,msg.message,msg.wParam.0));
                }
'''+s)
e = "vendor/zorite-editor/src/lib.rs"
append(e,logger+'''
impl EditorState {
    fn rsstate(&self, action: &str) {
        let r=&self.selected_range;
        rslog(format_args!("state {} rev={} pub={:?} len={} start={} end={} caret={} tail={:?} selected={:?} undo={}",
            action,self.content_gen,self.layout.stamp.map(|s|(s.display_revision,s.presentation_revision,s.reveal)),
            self.content.len(),r.start,r.end,self.cursor_offset(),self.content.as_bytes().last(),
            self.content.as_bytes().get(r.clone()).filter(|b|b.len()<=4),self.undo_stack.len()));
    }
}
''')
def after_in_fn(file, fn, token, extra):
    p=Path(file); s=p.read_text(encoding="utf-8")
    a=s.index(fn); b=s.index(token,a)+len(token)
    assert 'fn ' not in s[a+len(fn):b], (fn,token)
    p.write_text(s[:b]+extra+s[b:],encoding="utf-8")
for fn,token,event in [('fn doc_end(', 'self.move_to(self.content.len(), cx);','end'),
 ('fn select_left(', 'self.select_to(off, cx);','left'),
 ('fn undo(', 'self.restore(prev);','undo'),
 ('fn copy(', 'self.write_clipboard(text, cx);','copy'),
 ('fn commit_replacement<','self.selected_range = selection;\n        self.selection_reversed = reversed;','commit'),
 ('fn replace_text_in_range(', 'unwrap_or(self.selected_range.clone());','native-replace')]:
    after_in_fn(e,fn,token,'\n        self.rsstate("'+event+'");')
u = "src/ui.rs"
append(u, logger)
sub(u,'        if let Err(e) = self.session.save_to(&self.portable.session_path()) {','''        let rc = self.session.save_to(&self.portable.session_path());
        rslog(format_args!("session active={} tabs={:?} path={:?} result={:?}",self.active,self.session.tabs,self.portable.session_path(),rc));
        if let Err(e) = rc {''')
after_in_fn(u,'fn close_index(', 'let closed = self.tabs.remove(index);','\n        rslog(format_args!("removed path={:?} remaining={}",closed.path,self.tabs.len()));')
sub(u, 'tab.generation += 1;', 'tab.generation += 1; rslog(format_args!("dirty path={:?} gen={}",tab.path,tab.generation));')
after_in_fn(u,'fn save_tab(', 'Ok(()) => {','\n                rslog(format_args!("saved path={:?} gen={} len={} tail={:?}",t.path,t.generation,doc.text.len(),doc.text.as_bytes().last()));')
sub(u,'                self.save_tab(i, cx);\n                cx.notify();','                rslog(format_args!("autosave gen={}",self.tabs[i].generation));\n                self.save_tab(i, cx);\n                cx.notify();')
