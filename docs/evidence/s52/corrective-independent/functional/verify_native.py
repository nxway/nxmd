"""Re-read the retained native receipt ZIP. Requires Pillow and both git evidence commits."""
import io, json, re, sys
from PIL import Image
from verify import archive, digest, git, EVIDENCE, NEW, EXE

VALIDATION = "9809285e84c7b2f875bc63f0c49463951453ee68"
ZIP = "22fe5aef5acc275b6fee36a762449c537a762b4b4dfb61e22e72e1f328b7fdee"
NOTE = "06010e815ab835936a6c2de4bcadb4bce927caf0b2ea7054d431e402f5fdf8b2"
CHECKS = ["wire", "import", "denied", "rgb"]

def check(path):
    z = archive(path, ZIP)
    candidate = json.loads(z.read("candidate.json"))
    assert candidate["commit"] == NEW and candidate["executable_sha256"] == EXE
    assert git("rev-parse", NEW+":src") == git("rev-parse", VALIDATION+":src")
    assert git("rev-parse", VALIDATION+"^").decode().strip() == NEW
    def old(name):
        return git("show", EVIDENCE+":docs/evidence/"+name)
    assert z.read("wire/before.json") == z.read("wire/after.json") == old("s52-ia/native/invalid-settings.json")
    assert z.read("import/import.json") == old("s52-ia/native/invalid-theme.json")
    exported = json.loads(z.read("import/draft.json"))
    assert exported == json.loads(old("s52/graphite.theme.json"))
    assert len(exported["colors"]) == 61 and exported["base"] == "graphite"
    assert json.loads(z.read("denied/baseline.json"))["theme"] == "dark"
    rgb = json.loads(z.read("rgb/rgb.json"))
    assert rgb["theme"] == "custom" and rgb["custom"]["canvas"] == "#122238"
    result = dict(artifact=16688779206, run=49144902566, job=151178171903, validation=VALIDATION, sha256=ZIP,
                  candidate=candidate, hashes={n:digest(z.read(n)) for n in z.namelist() if n.endswith(".json")},
                  export_equal_fields=["version","base","61 colors"], source_preserved_sha256=NOTE,
                  dpi=96, checked_frames=0, aux_frames=0, field_controls={}, survivors={})
    for label in CHECKS + ["close-171717","close-202020","saved-202020","saved-171717"]:
        events = z.read(label+"/events.txt").decode()
        rows = [json.loads(line) for line in z.read(label+"/observations.jsonl").splitlines()]
        assert rows and all(row["dpi"] == 96 and row["executable_sha256"].lower() == EXE for row in rows)
        result["checked_frames"] += len(rows)
        if label in CHECKS:
            assert "PASS "+label in events
            assert "source before="+NOTE.upper()+" final="+NOTE.upper() in events
            result["field_controls"][label] = {r["frame"]:r["pid"] for r in rows}
            if label == "rgb":
                assert events.count("expected 122238 observed 122238") == 2
                assert len(set(r["pid"] for r in rows)) == 2
            continue
        assert events.strip().endswith("PASS")
        assert "Exact external source and draft preserved, preference state unchanged" in events
        base = label.split("-")[1]
        note, draft = re.search(r"exit=0 note=(\w{64}) draft=(\w{64})",events).groups()
        assert note.lower() == digest(b"external")
        p = {r["frame"]:r for r in rows}
        main, disk, recovery = [p[f]["hwnd"] for f in ("conflict","disk-base","review-base")]
        assert len({main,disk,recovery}) == 3
        assert len({r["pid"] for r in rows if r["frame"]!="saved"}) == 1
        override = re.findall(r"launch \d+ override=(\w*) client",events)[-1]
        assert override == {"close-202020":"dark", "saved-171717":"graphite"}.get(label,"")
        if label.startswith("saved"):
            assert p["saved"]["pid"] != p["conflict"]["pid"]
            assert events.count("preserved "+result["hashes"]["denied/baseline.json"].upper()) == 6
        checks = {}
        for step in ("disk-base","disk-veto","disk-cancel","review-base","review-preview","disk-preview","disk-surviving","review-surviving"):
            expected = "FAFAFA" if step.endswith(("veto","preview")) else base
            hwnd = disk if step.startswith("disk") else recovery
            assert p[step]["hwnd"] == hwnd and f"{step} hwnd={hwnd} canvas={expected}" in events
            raw = z.read(f"{label}/{label}-{step}.png")
            image = Image.open(io.BytesIO(raw)).convert("RGB")
            assert image.size == (735,460)
            pixels = image.load()
            samples = {pixels[x,y] for x in range(330,410) for y in range(355,395)}
            assert samples == {tuple(bytes.fromhex(expected))}
            checks[step] = expected
            result["aux_frames"] += 1
        result["survivors"][label] = dict(pid=p["conflict"]["pid"], override=override, main=main, disk=disk,
              recovery=recovery, external_note_sha256=note.lower(), draft_sha256=draft.lower(),
              settings_sha256=result["hashes"]["denied/baseline.json"] if label.startswith("saved") else None,
              region_x330_y355_80x40=checks)
    assert result["aux_frames"] == 32
    print(json.dumps(result, indent=2))

if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O")
    check(sys.argv[1])
