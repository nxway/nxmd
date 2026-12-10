"""Build isolated dense, paged, and lazy versions from a pinned PERF-02 oracle checkout."""
import argparse
import fcntl
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIN = '754c6950fd5ff54d1e7085ac3f9d5931357d8d9b'
ORACLE = 'd0ce0eef5bf83becd4ba88585d92ae904a40170b'
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('prepared', type=Path, help='build directory exported by the pinned publication oracle')
p.add_argument('oracle_repository', type=Path)
p.add_argument('output', type=Path)
p.add_argument('--cargo', default='cargo')
p.add_argument('--lock', type=Path, default=Path('/tmp/nxmd-main-cargo.lock'))
a = p.parse_args()
assert subprocess.check_output(['git', '-C', a.oracle_repository, 'rev-parse', 'HEAD'], text=True).strip() == ORACLE
assert json.loads((a.prepared / 'build.json').read_text())['subject'] == PIN
out = a.output.resolve()
out.mkdir()
variants = {'base': 'dense', 'build': 'pages', 'lazy': 'lazy'}
for dirname, variant in variants.items():
    root = out / dirname
    root.mkdir()
    subject = root / 'subject'
    shutil.copytree(a.prepared / 'subject', subject)
    for component in ['memory', 'initiative']:
        (root / component).symlink_to((a.prepared / component).resolve(), target_is_directory=True)
    if variant != 'dense':
        cmd = [sys.executable, HERE / 'prepare.py', '--instrumented', subject]
        if variant == 'lazy':
            cmd.append('--lazy')
        subprocess.run(cmd, check=True)
    subprocess.run([sys.executable, HERE / 'observe.py', subject, variant], check=True)
    for opt in [False, True]:
        if opt:
            with (subject / 'src/ui/navigation_tests.rs').open('a') as f:
                f.write((HERE / 'interactions.rs').read_text())
        exe = root / ('optprobe' if opt else 'probe')
        flags = ['--config', 'profile.test.package.zorite-editor.opt-level=2'] if opt else []
        cargo = ['bash', a.cargo] if Path(a.cargo).is_file() and not os.access(a.cargo, os.X_OK) else [a.cargo]
        cmd = [*cargo, 'test', *flags, '--offline', '--locked', '--features', 'navigation-tests', '--bin', 'nxmd', '--no-run', '--message-format=json']
        with a.lock.open('a') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            # Shared Cargo target paths can have the same artifact filename across
            # isolated worktrees. Rebuild both local crates and freeze under lock.
            for name in ['src/main.rs','src/ui/navigation_tests.rs','vendor/zorite-editor/src/lib.rs','vendor/zorite-editor/src/element.rs','vendor/zorite-editor/src/publication.rs']:
                (subject / name).touch()
            log = root / (exe.name + '-cargo.jsonl')
            with log.open('w') as stream:
                subprocess.run(cmd, cwd=subject, env={**os.environ,'CARGO_INCREMENTAL':'0','CARGO_BUILD_JOBS':'1'}, stdout=stream, check=True)
            subprocess.run([sys.executable, root / 'initiative/scripts/initiative/binary.py', log, exe], check=True)
        (root / (exe.name+'.sha256')).write_text(hashlib.sha256(exe.read_bytes()).hexdigest()+'\n')
for kind in ['probe','optprobe']:
    assert len({hashlib.sha256((out / d / kind).read_bytes()).digest() for d in variants}) == 3
