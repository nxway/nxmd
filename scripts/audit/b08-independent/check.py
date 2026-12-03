"""Validate all serialized fields, preserving JSON types and ordered lists."""
import json, sys
from pathlib import Path
root=Path("evidence")
events=[json.loads(line) for line in (root/"events.jsonl").read_text(encoding="utf-8-sig").splitlines()]
by=lambda kind:[e['data'] for e in events if e['kind']==kind]
states=by("independent-session")
for s in states:
    # Open-App seeds the legacy three-field session. Session::load supplies the
    # documented defaults. A newly published snapshot must contain every field.
    old={"recent":[],"sidebar_width":256.0,"sidebar_visible":True,**json.loads(s["before"])}
    expected=dict(old,vault=s["wanted"],tabs=[],active=0,
                  recent=([s["wanted"]]+[v for v in old["recent"] if v != s["wanted"]])[:10])
    assert json.dumps(json.loads(s["after"]),sort_keys=True)==json.dumps(expected,sort_keys=True),s
if sys.argv[1]=="restore":
    assert len(states)==16 and by("restore-verified")==list(range(1,9)) and len(by("restart-without-reseed"))==1
    assert len(by("open-row"))==88 and by("qualification-complete")
else:
    assert len(states)==1 and by("restart-bytes-verified")[0]["restoredOld"] is True and by("complete")
    assert len(by("original-persistence-deadline-missed"))==1
    for phase in ["after","quiet","before_restart","restart"]:
        assert (root/(phase+".json")).read_bytes()==(root/"before.json").read_bytes()
print("Verified exact persisted session fields and unseeded restart",len(states))
