"""Verify the final durable payload before and after the existing unseeded restart."""
import json
from pathlib import Path, PureWindowsPath

evidence = Path("evidence")
events = [json.loads(line) for line in (evidence / "events.jsonl").read_bytes().splitlines()]
one = lambda name: next(e["data"] for e in events if e["kind"] == name)
vault = one("start")["vault"]
expected = {
    "vault": vault,
    "recent": [vault, str(PureWindowsPath(vault).with_name("images"))],
    "tabs": [f"note-{i:05}.md" for i in range(10)],
    "active": 9,
    "sidebar_width": 256.0,
    "sidebar_visible": True,
}
before = (evidence / "before-unseeded.json").read_bytes()
for path in ["before-unseeded.json", "after-unseeded.json", "final-data/profile/session.json"]:
    data = (evidence / path).read_bytes()
    assert data == before
    assert json.dumps(json.loads(data), sort_keys=True) == json.dumps(expected, sort_keys=True)
assert one("soak-end")["elapsed"] >= 14400
assert [e["data"]["block"] for e in events if e["kind"] == "soak-conflict-preserved"] == [2, 6]
restart = [e["data"] for e in events if e["kind"] == "restart-without-reseed"][-1]
assert restart["tag"] == "soak-final-restart" and restart["state"]["id"] != one("state-block-8")["id"]
