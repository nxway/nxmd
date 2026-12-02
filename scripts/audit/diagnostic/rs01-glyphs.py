"""Instrument temporary copies only. Never link counters into the timed native executable."""
import io
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile

PROBES = Path(__file__).resolve().parent
REPO = PROBES.parents[2]
BASELINE = "a19029a12aee6ec1cb555490b50f0fb41e3868fe"
CANDIDATE = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
RESULTS = Path(sys.argv[1]).resolve()
RESULTS.mkdir(parents=True, exist_ok=True)
CARGO = os.environ.get("F4_CARGO", "cargo")


def inject(path, old, new):
    source = path.read_text(encoding="utf-8")
    assert source.count(old) == 1, (path, old)
    path.write_text(source.replace(old, new), encoding="utf-8")


def append(path, source):
    with path.open("a", encoding="utf-8") as file:
        file.write("\n" + source)


def run(root, args, log, **env):
    with log.open("w", encoding="utf-8") as out:
        subprocess.run([CARGO, "test", "--locked", *args, "--", "--nocapture"],
                       cwd=root, env={**os.environ, **env}, stdout=out,
                       stderr=subprocess.STDOUT, check=True)


def fixtures(temp):
    lab = temp / "lab"
    subprocess.run([sys.executable, PROBES.parent / "f4-fixtures.py", lab, "--count", "250"], check=True)
    for size in (8, 256, 1024, 4096):
        original = (lab / "media" / f"size-{size}.md").read_bytes()
        cut = list(re.finditer(rb"\| Code \|", original))[32].start()
        numbers = iter(range(100000))
        for name, data in (
            ("dense", original),
            ("plain", re.sub(b"[#*|]", b"x", original)),
            ("32", original[:cut] + original[cut:].replace(b"|", b"x")),
            ("distinct", re.sub(b"Use the original dimensions", lambda _: f"Use row {next(numbers):08d} dimensions".encode(), original)),
        ):
            assert len(data) == size * 1024
            path = temp / f"{size}-{name}.md"
            path.write_bytes(data)
            yield path


def measure(root, rev, notes):
    archive = subprocess.check_output(["git", "archive", "--format=zip", rev], cwd=REPO)
    with zipfile.ZipFile(io.BytesIO(archive)) as bundle:
        bundle.extractall(root)
    src = root / "vendor/zorite-editor/src"
    element = src / "element.rs"
    counts = "out.wrapped.iter().map(std::rc::Rc::as_ptr).collect::<std::collections::HashSet<_>>().len()"
    inject(element, "let mut out = ShapedDoc::default();",
           "let clock = std::time::Instant::now(); let mut work = [0usize; 5]; let mut out = ShapedDoc::default();")
    for marker, counter in [("let widths = measure_table_columns(", 0),
                            ("let line = shape_runs(window, &shaped_text", 2)]:
        inject(element, marker, f"work[{counter}] += 1; " + marker)
    if rev == BASELINE:
        inject(element, "m.allocate(available,", "work[1] += 1; m.allocate(available,")
    else:
        for marker, counter in [("let columns = entry.metrics.allocate(", 1),
                                ("out.append_grid(&block,", 3),
                                ("*region_cols[table_index].block.borrow_mut()", 4)]:
            inject(element, marker, f"work[{counter}] += 1; " + marker)
    inject(element, "out.position_rows(base_font_size * LINE_HEIGHT_RATIO)",
           "let out = out.position_rows(base_font_size * LINE_HEIGHT_RATIO);\n"
           "let micros = clock.elapsed().as_micros();\n"
           'eprintln!("GLYPHS us={} rows={} allocated={} grid={} intrinsic={} allocations={} raw={} block_hits={} built={}", '
           "micros,out.wrapped.len()," + counts + ",out.tables.iter().flatten().count(),"
           "work[0],work[1],work[2],work[3],work[4]);out")
    append(src / "responsive_span_tests.rs", (PROBES / "rs01-glyphs.rs").read_text(encoding="utf-8"))
    for note in notes:
        run(root, ["--config", "profile.test.package.zorite-editor.opt-level=3",
                   "-p", "zorite-editor", "--lib", "rs01_glyph_work"],
            RESULTS / f"{rev[:7]}-{note.stem}.log", RS01_NOTE=str(note))
    if rev == CANDIDATE:
        append(src / "lib.rs", """
impl EditorState {
    pub fn rs01_glyph_released(&self) -> impl Fn() -> bool + use<> {
        let row = self.layout.table_rows.iter().position(Option::is_some).unwrap();
        let weak = std::rc::Rc::downgrade(&self.layout.wrapped[row]);
        let Some(TableRow::Shared(block, _)) = &self.layout.table_rows[row] else {
            panic!("expected published immutable table block");
        };
        let block = std::rc::Rc::downgrade(block);
        move || weak.upgrade().is_none() && block.upgrade().is_none()
    }
}
""")
        append(root / "src/ui/navigation_tests.rs", (PROBES / "rs01-tab-release.rs").read_text(encoding="utf-8"))
        run(root, ["--features", "navigation-tests", "--bin", "nxmd", "rs01_tab_releases"],
            RESULTS / "tab-retirement.log")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        notes = list(fixtures(temp))
        for revision in (BASELINE, CANDIDATE):
            measure(temp / revision[:7], revision, notes)
