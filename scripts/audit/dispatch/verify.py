"""Require the actual queue order and the matching editor and durability receipts."""
import hashlib
import json
from pathlib import Path
import re
import sys

mode = sys.argv[1]
root = Path("witness/evidence")
events = [json.loads(s) for s in (root / "events.jsonl").read_text(encoding="utf-8-sig").splitlines()]
trace = (root / "editor.log").read_text(encoding="utf-8")
queue = re.search(r"filtered hwnd=(\S+) queue_ms=(\d+) msg=256 key=81\n[^\n]*filtered translated q", trace)
assert queue, "The filtered loop must translate the actual printable key"
tail = trace[queue.end():]
target = re.escape(queue[1])
# MSG.time belongs to each queued message. TranslateMessage can post WM_CHAR
# on a later tick than Q-down. The rendezvous brackets exactly one printable
# key and one matching character on this HWND.
char = rf"native hwnd={target} queue_ms=\d+ msg=258 key=113\b"
assert len(re.findall(char, tail)) == 1
left = rf"(?:native|filtered) hwnd={target} queue_ms=\d+ msg=256 key=37"
def ordered(*patterns):
    offset = 0
    for pattern in patterns:
        match = re.search(pattern, tail[offset:])
        assert match, pattern
        offset += match.end()

def receipt(kind):
    values = [e["data"] for e in events if e["kind"] == kind]
    assert len(values) == 1, (kind, values)
    return values[0]

original = "5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5"
if mode == "before":
    ordered("commands queued=true", rf"filtered hwnd={target} queue_ms=\d+ msg=256 key=37", r"state left rev=1 .*start=4194303 end=4194304", char,
            r"state commit rev=2 .*len=4194304 .*tail=Some\(113\).*undo=1", "dirty .*gen=1",
            r"saved .*gen=1 len=4194304 tail=Some\(113\)", "state undo rev=3",
            r"saved .*gen=2 len=4194304 tail=Some\(46\)")
    assert receipt("timeout") == "original exact q oracle after foreground backlog"
    wrong, = root.glob("failure-*/source.md")
    assert hashlib.sha256(wrong.read_bytes()).hexdigest() == "637da7c3a04a302343bd9fcfce86420ca2addc379f5eec462696fb18fabd4d4e"
    assert receipt("undo-restored").lower() == original
else:
    ordered("commands queued=true", char, r"state native-replace rev=1 .*start=4194304 end=4194304",
            r"state commit rev=2 .*len=4194305 start=4194305 end=4194305 .*undo=1", "dirty .*gen=1", left,
            r"state left rev=2 .*start=4194304 end=4194305 .*selected=Some\(\[113\]\)",
            r"state copy rev=2 .*selected=Some\(\[113\]\)",
            r"saved .*gen=1 len=4194305 tail=Some\(113\)", r"state undo rev=3 .*len=4194304 .*undo=0",
            "dirty .*gen=2", r"saved .*gen=2 len=4194304 tail=Some\(46\)")
    assert receipt("copied") == "q"
    assert receipt("restored").lower() == original
    assert receipt("appended").lower() == "cf7c91867aa995dfba42e71f42eea928dfbb9ae08a69a0be2c06dd6e86e30c06"
print("Qualified", mode, "keyboard order, selected range, generation, clipboard, saved bytes and Undo")
