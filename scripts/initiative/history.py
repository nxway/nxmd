"""Lossless model trade-offs. One document, 256 standalone local edits and exact replay of all 257 states.
Both substitution and insertion are tested. This script never opens a real workspace.
"""

import json, random, sys, time
from pathlib import Path

C = 4096


def replace_at(chunks, i, byte, remove):
    start = 0
    for j, c in enumerate(chunks):
        if i < start + len(c):
            off = i - start
            child = c[:off] + byte + c[off + remove :]
            if len(child) > 2 * C:
                parts = (child[:C], child[C:])
            else:
                parts = (child,)
            return chunks[:j] + parts + chunks[j + 1 :]
        start += len(c)
    raise AssertionError


def run():
    rng = random.Random(22241)
    s = rng.randbytes(102400).hex().encode()[:102400]
    initial = s
    current = tuple(s[i : i + C] for i in range(0, len(s), C))
    tree = [current]
    snap = [s]
    ops = []
    checks = {0: s}
    times = {
        k: []
        for k in (
            "flat_edit",
            "chunk_edit",
            "flat_restore",
            "chunk_flatten",
            "hybrid_replay",
        )
    }
    for n in range(256):
        pos = rng.randrange(1, len(s) - 1)
        remove = n % 2
        new = b"Q"
        old = s[pos : pos + remove]
        ops.append((pos, old, new))
        t = time.perf_counter_ns()
        s = s[:pos] + new + s[pos + remove :]
        times["flat_edit"].append(time.perf_counter_ns() - t)
        t = time.perf_counter_ns()
        current = replace_at(current, pos, new, remove)
        times["chunk_edit"].append(time.perf_counter_ns() - t)
        assert s == b"".join(current)
        snap.append(s)
        tree.append(current)
        if (n + 1) % 32 == 0:
            checks[n + 1] = s
    for i in [*range(256, -1, -1), *range(1, 257)]:
        t = time.perf_counter_ns()
        v = snap[i]
        times["flat_restore"].append(time.perf_counter_ns() - t)
        t = time.perf_counter_ns()
        c = b"".join(tree[i])
        times["chunk_flatten"].append(time.perf_counter_ns() - t)
        t = time.perf_counter_ns()
        base = i // 32 * 32
        v2 = checks[base]
        for j in range(base, i):
            p, old, new = ops[j]
            assert v2[p : p + len(old)] == old
            v2 = v2[:p] + new + v2[p + len(old) :]
        times["hybrid_replay"].append(time.perf_counter_ns() - t)
        assert c == v == v2
    # Compare extra history, excluding the current source for all owners.
    allchunks = {id(c): c for entry in tree[:-1] for c in entry}
    final = {id(c) for c in tree[-1]}
    return dict(
        seed=22241,
        steps=256,
        checked_restores=513,
        logical_payload=dict(
            full=sum(map(len, snap[:-1])),
            arc_whole=sum(map(len, snap[:-1])),
            reversible=sum(len(b) + len(c) for _, b, c in ops),
            chunk_history=sum(len(c) for i, c in allchunks.items() if i not in final),
            chunk_pointer_slots=sum(len(x) * 8 for x in tree[:-1]),
            hybrid=sum(len(c) for i, c in checks.items() if i != 256)
            + sum(len(b) + len(c) for _, b, c in ops),
        ),
        times_ns=times,
        incremental_source_delta=len(s) - len(initial),
        block_target=C,
        checkpoint_interval=32,
    )


Path(sys.argv[1]).write_text(json.dumps(run()))
