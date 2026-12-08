"""Generate exact input and output states using the independently written, pinned journal."""

import argparse
import hashlib
import random
import re
import runpy
from pathlib import Path

INITIAL = "\ufeffA\r\nאe\u0301👩‍💻\n".encode()
ATOMS = ["A", "界", "e\u0301", "👩‍💻", "🇯🇵", "א", " "]
TOKEN = re.compile(r"👩‍💻|🇯🇵|e\u0301|\r\n|.", re.DOTALL)


def boundaries(text):
    result = [0]
    for match in TOKEN.finditer(text.decode()):
        result.append(result[-1] + len(match[0].encode()))
    return result


def generate(model, path):
    rng = random.Random(140719)
    j = runpy.run_path(str(model))["Journal"](INITIAL)
    state = {"events": 0, "revision": 0, "last": None}
    rows = []
    preview = None

    def emit(op, start=0, end=0, value="", reverse=False):
        nonlocal preview
        data = value.encode()
        if op == "select":
            j.sel = (start, end, reverse)
            state["last"] = None
        elif op == "mark":
            previous = j.sel if preview is None else preview[0]
            lo, hi, _ = previous
            preview = (previous, j.text[:lo] + data + j.text[hi:], lo, lo + len(data))
            state["revision"] += 1
        elif preview is not None and op in {"undo", "redo", "cancel"}:
            preview = None
            state["revision"] += 1
            state["last"] = None
        elif op in {"undo", "redo"}:
            available = j.undo if op == "undo" else j.redo
            if available:
                j.travel(op == "undo")
                state["events"] += 1
                state["revision"] += 1
                state["last"] = None
        elif op in {"native", "command", "commit"}:
            if op == "commit":
                assert preview is not None
                start, end, _ = j.sel
            caret = start + len(data)
            after = (caret, caret, False)
            if j.text[start:end] != data:
                last = state["last"]
                kind = None
                if op == "native":
                    if not data:
                        kind = ("delete",)
                    elif start == end and value in ATOMS:
                        kind = ("insert", caret)
                join = kind is not None and (
                    kind == last == ("delete",)
                    or (kind[0] == "insert" and last == ("insert", start))
                )
                before = j.sel if op == "commit" else (j.sel[1], j.sel[1], False)
                j.edit([(start, end, data)], before, after, join)
                state["last"] = kind
                state["events"] += 1
                state["revision"] += 1
            else:
                j.sel = after
                if preview is not None:
                    state["revision"] += 1
                    state["last"] = None
            preview = None
        else:
            raise AssertionError(op)
        if preview is None:
            disp, sel, marked = j.text, j.sel, (-1, -1)
        else:
            _, disp, lo, hi = preview
            sel, marked = (hi, hi, False), (lo, hi)
        row = [
            op,
            start,
            end,
            int(reverse),
            data.hex(),
            j.text.hex(),
            disp.hex(),
            sel[0],
            sel[1],
            int(sel[2]),
            marked[0],
            marked[1],
            len(j.undo),
            len(j.redo),
            state["events"],
            state["revision"],
        ]
        rows.append("\t".join(map(str, row)))

    # Saturate, overflow the oldest transactions and cross both empty-stack boundaries.
    for i in range(260):
        emit("command", 3, 3, "X" if i % 2 else "Ж")
    for action in ("undo", "redo"):
        for _ in range(257):
            emit(action)
    # A long run crosses the hybrid materialization boundary. A run of disjoint
    # explicit deletions models multiple splices inside one native history group.
    emit("select", 3, 3)
    for _ in range(99):
        emit("native", j.sel[1], j.sel[1], "A")
    for _ in range(90):
        pos = boundaries(j.text)
        n = rng.randrange(1, len(pos) - 1)
        emit("native", pos[n], pos[n + 1], "")
    emit("undo")
    emit("redo")
    for _ in range(440):
        positions = boundaries(j.text)
        lo, hi = sorted(rng.choices(positions, k=2))
        kind = rng.randrange(9)
        if kind == 0:
            emit("select", lo, hi, reverse=lo < hi and bool(rng.getrandbits(1)))
        elif kind == 1:
            emit("command", lo, hi, rng.choice(ATOMS + ["\r\n", "\n", ""]))
        elif kind == 2:
            emit("native", j.sel[1], j.sel[1], rng.choice(ATOMS))
        elif kind in (3, 4):
            emit("undo" if kind == 3 else "redo")
        elif kind == 5:
            emit("undo")
            emit("command", 0, 0, "枝")
            emit("redo")
        elif kind == 6:
            emit("command", lo, hi, j.text[lo:hi].decode())
        else:
            emit("select", lo, hi, reverse=lo < hi)
            original = j.text[lo:hi].decode()
            emit("mark", value="か")
            emit("mark", value="かな")
            final = rng.choice(["commit", "cancel", "undo", "redo"])
            emit(
                final, value=rng.choice(["仮名", original]) if final == "commit" else ""
            )
    path.write_text("\n".join(rows) + "\n")
    print(
        f"{len(rows)} events, SHA-256 {hashlib.sha256(path.read_bytes()).hexdigest()}"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    generate(args.model, args.output)
