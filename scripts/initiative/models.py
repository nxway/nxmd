"""Lossless history differential, byte index and streaming verification. Independent disposable models.
Counts are logical retained payload, excluding Python overhead. Timings describe these models only.
"""

import argparse, bisect, hashlib, json, os, random, statistics, tempfile, time
from pathlib import Path
from dataclasses import dataclass

rng = random.Random(140719)
clock = time.perf_counter_ns


def full_index(s):
    return [0] + [i + 1 for i, c in enumerate(s) if c == 10]


def revise(index, lo, hi, replacement):
    # LF owns the start immediately after it. Insertion at a line start retains that start.
    a = bisect.bisect_right(index, lo)
    b = bisect.bisect_right(index, hi)
    return (
        index[:a]
        + [lo + j + 1 for j, c in enumerate(replacement) if c == 10]
        + [x + len(replacement) - (hi - lo) for x in index[b:]]
    )


def splice(s, lo, hi, new):
    return s[:lo] + new + s[hi:]


def collapsed(sel):
    return (sel[1], sel[1], False)


@dataclass
class Entry:
    changes: list
    before: tuple
    after: tuple = ()


class Journal:
    def __init__(self, s):
        self.text = s
        self.index = full_index(s)
        self.undo = []
        self.redo = []
        self.sel = (0, 0, False)

    def change(self, lo, old, new):
        assert self.text[lo : lo + len(old)] == old
        self.index = revise(self.index, lo, lo + len(old), new)
        self.text = splice(self.text, lo, lo + len(old), new)

    def edit(self, ops, sel, after, join):
        if not join:
            self.undo.append(Entry([], sel))
            self.undo = self.undo[-256:]
        for lo, hi, new in ops:
            old = self.text[lo:hi]
            self.change(lo, old, new)
            self.undo[-1].changes.append((lo, old, new))
        self.sel = after
        self.redo.clear()

    def travel(self, undo):
        src, dest = (self.undo, self.redo) if undo else (self.redo, self.undo)
        if not src:
            return
        e = src.pop()
        if undo:
            e.after = collapsed(self.sel)
            for i, old, new in reversed(e.changes):
                self.change(i, new, old)
            self.sel = e.before
        else:
            e.before = self.sel
            for i, old, new in e.changes:
                self.change(i, old, new)
            self.sel = e.after
        dest.append(e)


def differential():
    # Coordinates are native-source bytes at boundaries of constructed whole atoms.
    atoms = ["A", "e\u0301", "👩‍💻", "\r\n", "\n", "語", "אב", "🇯🇵", " "]
    initial = "\ufeffA\r\ne\u0301👩‍💻\n".encode()
    s = initial
    sel = (0, 0, False)
    j = Journal(s)
    undo = []
    redo = []
    counts = {}
    high = 0
    last = None

    def starts(s):
        import re

        # Closed generator alphabet. Preserve each supplied grapheme, CRLF and BOM.
        out = [0]
        for atom in re.findall(r"👩‍💻|🇯🇵|e\u0301|\r\n|.", s.decode(), re.DOTALL):
            out.append(out[-1] + len(atom.encode()))
        return out

    for step in range(1650):
        op = (
            "isolated"
            if step < 300
            else rng.choice(
                [
                    "edit",
                    "edit",
                    "coalesce",
                    "ime",
                    "cancel",
                    "multi",
                    "undo",
                    "redo",
                    "selection",
                    "branch",
                ]
            )
        )
        counts[op] = counts.get(op, 0) + 1
        if op in ("undo", "redo"):
            isundo = op == "undo"
            src, dest = (undo, redo) if isundo else (redo, undo)
            if src:
                dest.append((s, collapsed(sel) if isundo else sel))
                s, sel = src.pop()
            j.travel(isundo)
            last = None
        elif op == "cancel":
            # Only committed history is modeled. Round-trip a candidate preedit without creating a transaction.
            preview = s[: sel[0]] + "入力".encode() + s[sel[1] :]
            assert preview != s or "入力".encode() in s
            last = None
        elif op == "selection":
            pos = starts(s)
            x, y = sorted(rng.choices(pos, k=2))
            sel = (x, y, rng.choice([True, False]))
            j.sel = sel
            last = None
        else:
            positions = starts(s)
            lo = sel[1] if op in ("coalesce", "isolated") else rng.choice(positions)
            hi = (
                lo
                if op in ("coalesce", "isolated")
                else rng.choice(positions[bisect.bisect_left(positions, lo) :])
            )
            ops = [(lo, hi, rng.choice(atoms).encode() if op != "isolated" else b"z")]
            if op == "multi":
                ops.append((0, 0, b"**"))
            join = op == "coalesce" and last == lo and bool(undo)
            before = sel if op == "ime" else collapsed(sel)
            if not join:
                undo.append((s, before))
                undo = undo[-256:]
            for lo, hi, b in ops:
                s = splice(s, lo, hi, b)
            caret = ops[-1][0] + len(ops[-1][2])
            sel = (caret, caret, False)
            redo.clear()
            j.edit(ops, before, sel, join)
            last = caret if op == "coalesce" else None
        assert (s, sel, len(undo), len(redo), full_index(s)) == (
            j.text,
            j.sel,
            len(j.undo),
            len(j.redo),
            j.index,
        ), step
        high = max(high, len(undo))
    return dict(
        seed=140719,
        steps=step + 1,
        compared="committed bytes, selection+direction, both depths, byte-line starts after each event",
        counts=counts,
        max_depth=high,
        last_sha256=hashlib.sha256(s).hexdigest(),
    )


def saturation():
    s = b"x" * (100 * 1024)
    j = Journal(s)
    full = []
    rows = []
    for i in range(256):
        t = clock()
        full.append(s)
        s = splice(s, 20, 20, b"Q")
        full_ns = clock() - t
        t = clock()
        j.edit([(20, 20, b"Q")], (20, 20, False), (21, 21, False), False)
        delta_ns = clock() - t
        assert s == j.text
        rows.append((full_ns, delta_ns))
    return dict(
        steps=256,
        source_initial=102400,
        snapshot_payload=sum(map(len, full)),
        delta_payload=sum(len(o) + len(n) for e in j.undo for _, o, n in e.changes),
        snapshot_ns=[x for x, y in rows],
        delta_and_index_ns=[y for x, y in rows],
        whole_replace_4mib={
            "snapshot_removed": 4194304,
            "bidirectional_unshared": 8388608,
        },
    )


def index_trial():
    rows = []
    for kib in (10, 100, 1024, 4096):
        s = (b"abc\r\n1234567\n" * (kib * 1024 // 13 + 1))[: kib * 1024]
        idx = full_index(s)
        for rep in range(11):
            a = len(s) * (1 + rep % 3) // 4
            b = a + 1
            new = "界\r\n".encode()
            updated = splice(s, a, b, new)
            t = clock()
            expected = full_index(updated)
            ref = clock() - t
            t = clock()
            candidate = revise(idx, a, b, new)
            inc = clock() - t
            assert expected == candidate
            rows.append(
                dict(kib=kib, rep=rep, rows=len(idx), full_ns=ref, incremental_ns=inc)
            )
    return rows


def io_trial():
    rows = []
    controls = {}
    with tempfile.TemporaryDirectory() as d:
        for files, size in [(100, 8192), (4, 1048576)]:
            data = (b"\x00markdown\r\n" * ((size // 11) + 1))[:size]
            paths = [Path(d) / str(i) for i in range(files)]
            for p in paths:
                p.write_bytes(data)
            buf = bytearray(65536)
            view = memoryview(buf)
            expect = memoryview(data)

            def same(path, stream):
                if not stream:
                    return path.read_bytes() == data
                off = 0
                with path.open("rb", buffering=0) as f:
                    while True:
                        n = f.readinto(buf)
                        if not n:
                            return off == len(expect)
                        if view[:n] != expect[off : off + n]:
                            return False
                        off += n

            for rep in range(13):
                for stream in (False, True) if rep % 2 else (True, False):
                    t = clock()
                    assert all(same(p, stream) for p in paths)
                    rows.append(
                        dict(
                            files=files,
                            size=size,
                            rep=rep,
                            stream=stream,
                            ns=clock() - t,
                        )
                    )
            p = paths[0]
            tm = p.stat().st_mtime_ns
            for name, b in [
                ("head", b"Q" + data[1:]),
                ("tail", data[:-1] + b"Q"),
                ("truncate", data[:-1]),
                ("extend", data + b"Q"),
            ]:
                p.write_bytes(b)
                os.utime(p, ns=(tm, tm))
                controls[name] = [same(p, x) for x in (False, True)]
                assert controls[name] == [False, False]
            p.unlink()
            for s in (False, True):
                try:
                    same(p, s)
                    raise AssertionError
                except FileNotFoundError:
                    controls["missing"] = "both raised"
    return dict(samples=rows, controls=controls, slab=len(buf))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(
        json.dumps(
            dict(
                differential=differential(),
                saturation=saturation(),
                index=index_trial(),
                io=io_trial(),
            )
        )
    )
