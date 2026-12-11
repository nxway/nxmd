"""Freeze matched Linux diagnostics built from the two identified production commits."""

import argparse
import fcntl
import hashlib
import json
import os
import runpy
import subprocess
import sys
import tarfile
from pathlib import Path

BASE = "7d076aeb7b36c495dc98a2c72adb2b7007bffb0c"
CANDIDATE = "e9496d56634c681702818fcc77ceb1c610a7a314"
ORACLE = "d0ce0eef5bf83becd4ba88585d92ae904a40170b"
RESEARCH = "0bef2539e2ff9f0f7badb6984c0f79387a2be01e"


def export(repo, revision, path, *members):
    path.mkdir()
    with subprocess.Popen(
        ["git", "-C", repo, "archive", revision, *members], stdout=subprocess.PIPE
    ) as proc:
        with tarfile.open(fileobj=proc.stdout, mode="r|") as arch:
            arch.extractall(path, filter="data")
        assert proc.wait() == 0


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def build(repo, out, cargo, lock):
    out.mkdir()
    export(repo, ORACLE, out / "oracle", "scripts/perf-oracle")
    export(repo, RESEARCH, out / "research", "scripts/perf03")
    oracle = runpy.run_path(str(out / "oracle/scripts/perf-oracle/build.py"))
    lab = out / "research/scripts/perf03"
    export(
        repo,
        oracle["MEMORY"],
        out / "memory",
        "scripts/memory",
        "scripts/audit/f4-fixtures.py",
    )
    export(
        repo,
        oracle["INITIATIVE"],
        out / "initiative",
        "scripts/initiative",
        "docs/evidence/performance-initiative/linux.json",
    )
    manifest = {
        "oracle": ORACLE,
        "research": RESEARCH,
        "memory": oracle["MEMORY"],
        "initiative": oracle["INITIATIVE"],
        "subjects": {},
    }
    for variant, revision in [("dense", BASE), ("pages", CANDIDATE)]:
        run = out / variant
        run.mkdir()
        subject = run / "subject"
        export(repo, revision, subject)
        for shared in ("initiative", "memory"):
            (run / shared).symlink_to(out / shared, target_is_directory=True)
        editor = subject / "vendor/zorite-editor/src"
        before = {p.name: digest(p) for p in (editor / "lib.rs", editor / "element.rs")}
        oracle["install"](subject, out / "memory", out / "initiative")
        if variant == "pages":
            # Adapt only diagnostic reads of the widget channel's physical backing.
            replace = oracle["replace"]
            replace(
                editor / "element.rs",
                "cap!(out.widgets)",
                "out.widgets.backing_bytes()",
            )
            replace(
                editor / "publication.rs",
                "d.widgets.capacity()",
                "d.widgets.pages.capacity()",
            )
            replace(editor / "publication.rs", "doc.widgets.len(),", "doc.widgets.len,")
            with (editor / "lib.rs").open("a") as f:
                f.write("""\nimpl WidgetRows {
    fn backing_bytes(&self) -> usize {
        self.pages.capacity() * std::mem::size_of::<Option<Box<[Option<Block>; Self::PAGE]>>>()
            + self.pages.iter().flatten().count() * Self::PAGE * std::mem::size_of::<Option<Block>>()
    }
}\n""")
        subprocess.run(
            [sys.executable, lab / "observe.py", subject, variant], check=True
        )
        with (subject / "src/ui/navigation_tests.rs").open("a") as f:
            f.write((lab / "interactions.rs").read_text())
        command = [
            *cargo,
            "test",
            "--config",
            "profile.test.package.zorite-editor.opt-level=2",
            "--offline",
            "--locked",
            "--features",
            "navigation-tests",
            "--bin",
            "nxmd",
            "--no-run",
            "--message-format=json",
        ]
        with lock.open("a") as guard:
            fcntl.flock(guard, fcntl.LOCK_EX)
            for path in [
                subject / "src/main.rs",
                subject / "src/lib.rs",
                subject / "src/ui/navigation_tests.rs",
                subject / "vendor/gpui-pre/src/gpui.rs",
                editor / "lib.rs",
                editor / "element.rs",
                editor / "publication.rs",
            ]:
                path.touch()
            with (
                (run / "cargo.jsonl").open("w") as stream,
                (run / "build.log").open("w") as log,
            ):
                subprocess.run(
                    command,
                    cwd=subject,
                    env={
                        **os.environ,
                        "CARGO_INCREMENTAL": "0",
                        "CARGO_BUILD_JOBS": "1",
                    },
                    stdout=stream,
                    stderr=log,
                    check=True,
                )
            subprocess.run(
                [
                    sys.executable,
                    out / "initiative/scripts/initiative/binary.py",
                    run / "cargo.jsonl",
                    run / "probe",
                ],
                check=True,
            )
        receipt = {
            "subject": revision,
            "production_rust_sha256": before,
            "diagnostic_sha256": digest(run / "probe"),
            "cargo": command,
        }
        manifest["subjects"][variant] = receipt
        (run / "build.json").write_text(json.dumps(receipt, indent=2) + "\n")
        (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
        print(variant, receipt["diagnostic_sha256"], flush=True)
    assert digest(out / "dense/probe") != digest(out / "pages/probe")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("repo", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--cargo", default="cargo")
    p.add_argument("--lock", type=Path, default=Path("/tmp/nxmd-main-cargo.lock"))
    a = p.parse_args()
    cargo = (
        ["bash", a.cargo]
        if Path(a.cargo).is_file() and not os.access(a.cargo, os.X_OK)
        else [a.cargo]
    )
    build(a.repo.resolve(), a.output.resolve(), cargo, a.lock)
