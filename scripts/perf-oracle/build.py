"""Build and freeze an instrumented copy of an exact commit under the shared Cargo lock."""

import argparse
import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
MEMORY = "a4ae70e64e192b2a39eb23a4c4251aa82067510c"
INITIATIVE = "7c76943c86e63d1e7887492a3296f5c393970188"


def export(repo, revision, dest, *paths):
    dest.mkdir()
    with subprocess.Popen(
        ["git", "-C", repo, "archive", revision, *paths], stdout=subprocess.PIPE
    ) as p:
        with tarfile.open(fileobj=p.stdout, mode="r|") as src:
            src.extractall(dest, filter="data")
        assert p.wait() == 0


def replace(path, before, after):
    s = path.read_text()
    assert s.count(before) == 1, (path, before, s.count(before))
    path.write_text(s.replace(before, after))


def install(subject, memory, initiative):
    subprocess.run(
        [sys.executable, memory / "scripts/memory/inject.py", subject], check=True
    )
    editor = subject / "vendor/zorite-editor/src"
    element = editor / "element.rs"
    # Use the pinned image-drain and decoded asset observer. Its last replacement
    # targets the old (size-limited) geometry census, superseded by publication.rs.
    media = (initiative / "scripts/initiative/media.py").read_text()
    anchor = 'p = root / "vendor/zorite-editor/src/element.rs"'
    assert media.count(anchor) == 1
    subprocess.run([sys.executable, "-c", media.split(anchor)[0], subject], check=True)
    shutil.copyfile(HERE / "publication.rs", editor / "publication.rs")
    with (editor / "lib.rs").open("a") as f:
        f.write("\nmod publication;\n")
    gpui = subject / "vendor/gpui-pre/src/text_system/line.rs"
    replace(
        gpui,
        "impl WrappedLine {",
        "impl WrappedLine {\n    #[doc(hidden)]\n    pub fn diagnostic_decorations(&self) -> &[DecorationRun] { &self.decoration_runs }\n",
    )
    for path, first, last, receiver, site in [
        (
            element,
            "let _row_owner=crate::memdiag::scope(6); out.wrap_rows.push(span);",
            "out.inline_maths.push(line_inline_math);",
            "&out",
            0,
        ),
        (
            editor / "lib.rs",
            "self.wrapped.push(wl);",
            "self.rtl_rows.push(None);",
            "self",
            1,
        ),
        (
            element,
            "self.tables.push(Some(table));",
            "self.inline_maths.push(Vec::new());",
            "self",
            2,
        ),
    ]:
        replace(
            path,
            first,
            f"let prior_caps = crate::publication::before_push({receiver});\n            "
            + first,
        )
        replace(
            path,
            last,
            last
            + f"\n            crate::publication::after_push({receiver},{site},prior_caps);",
        )
    anchor = "out.position_rows(base_font_size * LINE_HEIGHT_RATIO)"
    replace(
        element,
        anchor,
        f"let shaped = {anchor};\n        crate::publication::observe(&shaped,editor.text(),starts,false);\n        shaped",
    )
    anchor = "            ShapedDoc {\n                wrapped: w.into_iter()"
    replace(element, anchor, anchor.replace("ShapedDoc {", "let shaped = ShapedDoc {"))
    anchor = "            .position_rows(base_lh)"
    replace(
        element,
        anchor,
        anchor
        + ";\n            crate::publication::observe(&shaped, editor.text(), &[0], true);\n            shaped",
    )


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("revision", help="full subject commit SHA")
    p.add_argument(
        "output",
        type=Path,
        help="new directory, outside subject and source repositories",
    )
    p.add_argument("--repo", type=Path, default=HERE.parents[1])
    p.add_argument("--memory", type=Path, default=HERE.parents[1])
    p.add_argument("--initiative", type=Path, default=HERE.parents[1])
    p.add_argument("--cargo", default="cargo")
    p.add_argument("--lock", type=Path, default=Path("/tmp/nxmd-main-cargo.lock"))
    a = p.parse_args()
    out = a.output.resolve()
    out.mkdir()
    subject = out / "subject"
    head = subprocess.check_output(
        ["git", "-C", a.repo, "rev-parse", a.revision + "^{commit}"], text=True
    ).strip()
    assert head == a.revision
    export(a.repo, head, subject)
    memory = out / "memory"
    initiative = out / "initiative"
    export(a.memory, MEMORY, memory, "scripts/memory", "scripts/audit/f4-fixtures.py")
    export(
        a.initiative,
        INITIATIVE,
        initiative,
        "scripts/initiative",
        "docs/evidence/performance-initiative/linux.json",
    )
    install(subject, memory, initiative)
    env = {**os.environ, "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": "1"}
    cargo = (
        ["bash", a.cargo]
        if Path(a.cargo).is_file() and not os.access(a.cargo, os.X_OK)
        else [a.cargo]
    )
    cmd = [
        *cargo,
        "test",
        "--offline",
        "--locked",
        "--features",
        "navigation-tests",
        "--bin",
        "nxmd",
        "--no-run",
        "--message-format=json",
    ]
    with a.lock.open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        with (
            (out / "cargo.jsonl").open("w") as stdout,
            (out / "build.log").open("w") as stderr,
        ):
            subprocess.run(
                cmd, cwd=subject, env=env, stdout=stdout, stderr=stderr, check=True
            )
        frozen = out / "probe"
        subprocess.run(
            [
                sys.executable,
                initiative / "scripts/initiative/binary.py",
                out / "cargo.jsonl",
                frozen,
            ],
            check=True,
        )
    meta = {
        "subject": head,
        "memory": MEMORY,
        "initiative": INITIATIVE,
        "command": cmd,
        "diagnostic_binary": hashlib.sha256(frozen.read_bytes()).hexdigest(),
        "sources": {
            p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in (Path(__file__), HERE / "publication.rs")
        },
    }
    (out / "build.json").write_text(json.dumps(meta, indent=2) + "\n")
    print(json.dumps(meta), flush=True)


if __name__ == "__main__":
    main()
