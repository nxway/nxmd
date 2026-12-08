"""Install measurement hooks into a disposable checkout of 8716522. No installed dependency changes."""

import argparse
from pathlib import Path
import subprocess
import sys

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("subject", type=Path)
p.add_argument("tools", type=Path)
a = p.parse_args()
subject = a.subject.resolve()
lab = a.tools.resolve()


def head(d):
    return subprocess.check_output(
        ["git", "-C", d, "rev-parse", "HEAD"], text=True
    ).strip()


assert head(subject) == "87165227fec4bfec7616d21b75007fe9c8a50362"
assert head(lab) == "a4ae70e64e192b2a39eb23a4c4251aa82067510c"
assert subject != Path(__file__).resolve().parents[2] and not subprocess.check_output(
    ["git", "-C", subject, "status", "--porcelain"]
)
subprocess.run([sys.executable, lab / "scripts/memory/inject.py", subject], check=True)
d = subject / "vendor/zorite-editor/src"


def replace(file, old, new):
    s = file.read_text(encoding="utf-8")
    assert s.count(old) == 1, (file, old)
    file.write_text(s.replace(old, new), encoding="utf-8")


p = d / "element.rs"
anchor = "    let starts = editor.line_starts();\n    // Ordered items"
names = "wrapped heights widgets backgrounds tables maps marks inline_maths wrap_rows rtl_rows".split()
replace(
    p,
    anchor,
    '    let starts = editor.line_starts();\n    if std::env::var_os("NXMD_EXACT_ROW_EXPERIMENT").is_some() {\n        let _owner = crate::memdiag::scope(6);\n'
    + "".join(f"        out.{n}.reserve_exact(starts.len());\n" for n in names)
    + "    }\n    // Ordered items",
)
# Guarded census, outside timed workloads unless separately enabled.
replace(
    p,
    "let fields=[cap!(out.wrapped)",
    """if std::env::var_os("NXMD_CHANNEL_CENSUS").is_some() {
          let mut bits=Vec::with_capacity(out.wrapped.len());
          for i in 0..out.wrapped.len(){bits.push((out.widgets[i].is_some() as u8)
            | ((out.marks[i].is_some() as u8)<<1) | ((out.backgrounds[i].is_some() as u8)<<2)
            | ((out.rtl_rows[i].is_some() as u8)<<3) | ((out.tables[i].is_some() as u8)<<4)
            | ((!out.inline_maths[i].is_empty() as u8)<<5) | ((out.maps[i].is_some() as u8)<<6));}
          if let Some(path)=std::env::var_os("NXMD_CHANNEL_CENSUS"){
            if let Ok(mut f)=std::fs::OpenOptions::new().create_new(true).write(true).open(path){
               use std::io::Write; f.write_all(&bits).unwrap();
            }
          }
        }
        let fields=[cap!(out.wrapped)""".replace(
        "!out.inline_maths[i].is_empty() as u8",
        "(!out.inline_maths[i].is_empty()) as u8",
    ),
)
p = d / "memdiag.rs"
replace(
    p,
    "static TOTAL:",
    """static ALLOCS: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static REALLOCS: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static OLD: [AtomicUsize; N] = [const { AtomicUsize::new(0) }; N];
static REALLOC_NS: AtomicUsize = AtomicUsize::new(0);
static TOTAL:""",
)
replace(
    p,
    "COUNT[i].fetch_add(1, Relaxed);",
    "ALLOCS[i].fetch_add(1,Relaxed); COUNT[i].fetch_add(1, Relaxed);",
)
replace(
    p,
    "let q = System.realloc(raw, e, size);",
    """let started=(i==6).then(std::time::Instant::now);
            let q = System.realloc(raw, e, size);
            if let Some(t)=started { REALLOC_NS.fetch_add(t.elapsed().as_nanos() as usize,Relaxed); }
            REALLOCS[i].fetch_add(1,Relaxed); OLD[i].fetch_add(l.size(),Relaxed);""",
)
replace(
    p,
    "let ms = std::time::SystemTime::now()",
    """let alloc=ALLOCS[6].load(Relaxed); let re=REALLOCS[6].load(Relaxed);
    let extent=OLD[6].load(Relaxed); let ns=REALLOC_NS.load(Relaxed);
    line(format_args!("{{\\"boundary\\":{stage:?},\\"row_alloc\\":{alloc},\\"row_realloc\\":{re},\\"old_extent\\":{extent},\\"realloc_ns\\":{ns}}}"));
    let ms = std::time::SystemTime::now()""",
)
with p.open("a") as f:
    f.write("""
pub struct Clock(pub &'static str,pub std::time::Instant);
impl Drop for Clock {fn drop(&mut self){line(format_args!("{{\\"span\\":{:?},\\"ns\\":{}}}",self.0,self.1.elapsed().as_nanos()));}}
""")
for path, anchor, name in [
    (d / "element.rs", 'let _end=crate::memdiag::End("shape-end");', "shape"),
    (d / "element.rs", 'let _end=crate::memdiag::End("prepaint-end");', "prepaint"),
    (
        d / "lib.rs",
        "let lines: Vec<&str> = self.content.split('\\n').collect();",
        "structural-scan",
    ),
    (d / "lib.rs", "let mut starts = vec![0];", "line-index"),
]:
    s = path.read_text()
    i = s.index(
        anchor,
        s.index(
            "fn "
            + (
                {"structural-scan": "scan_data", "line-index": "line_starts"}.get(
                    name, "shape_document" if name == "shape" else "prepaint"
                )
            )
            + "("
        ),
    )
    s = (
        s[:i]
        + (
            'let _timer = crate::memdiag::Clock("'
            + name
            + '",std::time::Instant::now());\n        '
        )
        + s[i:]
    )
    path.write_text(s)
with (subject / "tests/editor_projection.rs").open("a") as f:
    f.write("\nuse zorite_editor::memdiag;\n")
