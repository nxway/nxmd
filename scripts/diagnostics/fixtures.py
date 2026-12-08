"""Generate disposable Obsidian-compatible fixture bytes and an independent path/hit manifest."""
import argparse
import hashlib
import json
from pathlib import Path
import random
import struct
import zlib


def png():
    def chunk(tag, body):
        return struct.pack(">I", len(body)) + tag + body + struct.pack(">I", zlib.crc32(tag + body))
    header = struct.pack(">2I5B", 1, 1, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(b"\x00\xaa\x33\x99")) + chunk(b"IEND", b"")


def generate(root, count, seed):
    root.mkdir(exist_ok=False)
    rng = random.Random(seed)
    paths, hits = [], {}
    total = 0
    digest = hashlib.sha256()
    for i in range(count):
        folder = f"Group {i % 41:02d}/東京/Notes"
        if i % 811 == 0:
            folder += "/Long-" + "L" * 75 + "/Été"
        name = f"Meeting {i // 41:04d}.md"
        path = f"{folder}/{name}"
        needle = "TortureNeedleß" if i % 317 == 0 else ""
        intro = f"# Café {i}\n\n[[Meeting {max(0, i // 41 - 1):04d}]] · {needle}\n"
        para = rng.choice(["שָׁלוֹם مرحبا", "жизнь 👩‍💻", "e\u0301 💾 東京"])
        body = intro + f"\n- list\n  - **{para}** [here](#end)\n\n" * (30 if i % 79 == 0 else 1)
        if i % 7 == 0:
            body += ("| item | count |\n| --- | --- |\n" + f"| {para} | {i} |\n" * (60 if i % 109 == 0 else 1))
        if i % 13 == 0:
            body += "![[pixel.png]] ![](missing.png) ![](damaged.webp)\n"
        if i % 991 == 0:
            body += "continuous" * 403 + "\n"
        data = (body + "# End\n").replace("\n", "\r\n" if i % 3 == 0 else "\n").encode()
        if i % 53 == 0:
            data = b"\xef\xbb\xbf" + data
        out = root / path
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(data)
        paths.append(path)
        if needle:
            hits[path] = data.index(needle.encode())
        total += len(data)
        digest.update(path.encode() + b"\0" + hashlib.sha256(data).digest())
    assets = {"pixel.png": png(), "damaged.webp": b"not a webp", "unsupported.bin": b"unsupported"}
    for path, data in assets.items():
        (root / path).write_bytes(data)
    return dict(seed=seed, count=count, paths=paths, hits=hits, note_bytes=total,
                ordered_manifest_hash=digest.hexdigest(), assets=list(assets))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("new_root", type=Path)
    p.add_argument("manifest", type=Path)
    p.add_argument("--count", type=int, required=True, choices=[100, 1000, 10000, 50000])
    p.add_argument("--seed", type=int, default=20261208)
    a = p.parse_args()
    with a.manifest.open("x", encoding="utf-8") as f:
        json.dump(generate(a.new_root, a.count, a.seed), f, ensure_ascii=False)
