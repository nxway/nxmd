"""Generate one reproducible F4 lab in a previously nonexistent directory."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import zlib


def note(size, index):
    heading = f"# F4 note {index:05d}\r\n\r\n".encode()
    block = ("A local note with **weight**, 東京, e\u0301 and 🙂.\n\n"
             "| Code | Unit | Description |\r\n| --- | --- | --- |\r\n"
             "| A | 15 | Use the original dimensions |\n\n").encode()
    count, tail = divmod(size - len(heading), len(block))
    return heading + block * count + b"." * tail


def image(index):
    def chunk(tag, data):
        return (struct.pack(">I", len(data)) + tag + data
                + struct.pack(">I", zlib.crc32(tag + data)))
    row = bytes([0]) + bytes([index, 64, 128]) * 1024
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", 1024, 1024, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(row * 1024))
            + chunk(b"IEND", b""))


def create(root, count):
    root.mkdir(exist_ok=False)
    records = {}

    def add(path, data):
        dest = root / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("xb") as stream:
            stream.write(data)
        records[path] = [len(data), hashlib.sha256(data).hexdigest()]

    for index in range(count):
        add(f"catalog/group-{index // 50:03d}/note-{index:05d}.md", note(8192, index))
    for kib in (8, 256, 1024, 4096):
        add(f"media/size-{kib}.md", note(kib * 1024, kib))
    for index in range(12):
        add(f"media/img-{index}.png", image(index))
        add(f"media/view-{index}.md", f"![preview](img-{index}.png)\r\n".encode())
    add("media/all.md", "".join(f"![{i}](img-{i}.png)\n\n" for i in range(12)).encode())
    (root / "manifest.json").write_text(json.dumps(records, sort_keys=True, indent=2), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--count", type=int, choices=(250, 1000, 10000), default=250)
    args = parser.parse_args()
    create(args.root, args.count)
