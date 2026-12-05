"""Install read-only stage logging in this diagnostic build of the disposable fixture."""
from pathlib import Path


def inject(path, edits):
    text = path.read_text(encoding="utf-8")
    for needle, replacement in edits:
        assert text.count(needle) == 1, needle
        text = text.replace(needle, replacement)
    path.write_text(text, encoding="utf-8")


anchor = '    pub fn cursor(&self) -> usize {'
trace = '''
    pub fn ua_fixture_trace(&self, stage: &str, window: Option<&Window>) {
        use std::io::Write;
        if let Some(path) = std::env::var_os("UA_SELECTION_TRACE") {
            let mut out = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(out,"{stage} field={} source={:?} reversed={} revision={:?} focus={:?}",
                    self.single_line,self.selected_range,self.selection_reversed,self.source_revision(),
                    window.map(|w|self.focus_handle.is_focused(w))).unwrap();
        }
    }
'''
copy = '    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {'
inject(Path("vendor/zorite-editor/src/lib.rs"), [
    (anchor, trace + anchor),
    (copy, copy.replace('_: &mut Window','w: &mut Window')+'\n        self.ua_fixture_trace("Ctrl+C delivery", Some(w));'),
])
inject(Path("src/ui/find.rs"), [
    ('        let path = tab.path.clone();','        editor.read(cx).ua_fixture_trace("before Ctrl+F",Some(w));\n        let path = tab.path.clone();'),
    ('        self.find = Some(Panel {','        editor.read(cx).ua_fixture_trace("after Ctrl+F",Some(w));\n        field.read(cx).ua_fixture_trace("after Ctrl+F",Some(w));\n        self.find = Some(Panel {'),
    ('        let range = f.active.and_then','        f.editor.read(cx).ua_fixture_trace("query or navigation",None);\n        let range = f.active.and_then'),
    ('        self.retire_find(cx);\n        self.focus_active(w, cx);',
     '        let doc = self.find.as_ref().unwrap().editor.clone();\n        doc.read(cx).ua_fixture_trace("before Escape",Some(w));\n        self.find.as_ref().unwrap().field.read(cx).ua_fixture_trace("before Escape",Some(w));\n        self.retire_find(cx);\n        self.focus_active(w, cx);\n        doc.read(cx).ua_fixture_trace("after Escape",Some(w));'),
])
