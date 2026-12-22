"""Reproduce the original F4 byte stream and generate equal-byte structure controls."""
import argparse
import hashlib
import json
import re
import runpy
from pathlib import Path

original = runpy.run_path(str(Path(__file__).resolve().parents[1] / "scripts/audit/f4-fixtures.py"))["note"]


def generate(kib, style):
    n = kib * 1024
    if style in ("formatted", "plain", "distinct"):
        data = original(n, kib)
        if style == "plain":
            data = re.sub(b"[#*|]", b"x", data)
        elif style == "distinct":
            i = iter(range(n))
            data = re.sub(b"Use the original dimensions", lambda _: f"Use row {next(i):08d} dimensions".encode(), data)
    else:
        paragraph = ("A local paragraph with ordinary words. " * 80 + "\n\n").encode()
        block = {"short":b"abc def\n", "paragraph":paragraph, "single":b"word",
                 "unbroken":b"x", "heading":b"## heading one\n### title two\n",
                 "mixed":paragraph+b"## Title\n\n"+original(4096, 8),
                 "unicode":("e\u0301 東京 👩‍💻 " * 5 + "\n").encode(),
                 "rtl":("שלום text مرحبا " * 5 + "\n").encode()}[style]
        cnt,tail = divmod(n,len(block))
        data = block * cnt + b"."*tail
    assert len(data) == n
    return data


if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("out",type=Path);p.add_argument("kib",type=int);p.add_argument("style")
    a=p.parse_args()
    b=generate(a.kib,a.style)
    a.out.write_bytes(b)
    print(json.dumps(dict(kib=a.kib, style=a.style, bytes=len(b), lines=1+b.count(b"\n"),
                          scalars=len(b.decode()), sha256=hashlib.sha256(b).hexdigest())))
