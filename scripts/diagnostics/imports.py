"""Stage four disjoint fixture subtrees outside a running application's watched vault."""
import hashlib
import json
from pathlib import Path
import sys
from fixtures import generate

staging = Path(sys.argv[1])
staging.mkdir(exist_ok=False)
previous = 1  # The native smoke app already owns Smoke.md.
plan = []
for count in (100, 1000, 10000, 50000):
    root = staging / f"Batch-{count}"
    manifest = generate(root, count - previous, 20261208 + count)
    source = root / manifest["paths"][-1]
    sentinel = source.with_name(f"Ready-{count}-東京.md")
    source.rename(sentinel)
    # A short identity marker allows a direct native clipboard oracle.
    content = f"Tier {count} owns this document · 東京"
    sentinel.write_bytes(content.encode())
    plan.append(dict(count=count, relative=sentinel.relative_to(staging).as_posix(), content=content,
                     sha256=hashlib.sha256(content.encode()).hexdigest(), seed=manifest["seed"],
                     pre_sentinel_note_manifest=manifest["ordered_manifest_hash"]))
    previous = count
(staging / "plan.json").write_text(json.dumps(plan, ensure_ascii=False), encoding="utf-8")
