"""Run from nxway/nxmd with commits available. Supply three unmodified artifact ZIPs."""
from hashlib import sha256
import io, json, re, struct, subprocess, sys, zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
MAIN = "fb2ab6663900d28e6987aeab59255ffeb7099e46"
OLD = "c9eaac8323d6b119ffbc38bed9f9a90eb582da69"
NEW = "20db44feb1e19282c353d400d381d921fbf3989d"
EVIDENCE = "d169eec386e68a44841255f626c7720983fa7ff8"
CONTINUATION = "af7cf41ff0185907d0e5e004addb663b2f4671fe"
EXE = "bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5"
ZIP = "e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e"

def git(*args):
    return subprocess.check_output(["git", *args])

def digest(b):
    return sha256(b).hexdigest()

def archive(path, expected):
    b = Path(path).read_bytes()
    assert digest(b) == expected
    z = zipfile.ZipFile(io.BytesIO(b))
    assert z.testzip() is None
    return z

def palette(rev):
    raw = git("show", rev + ":src/theme.rs").decode()
    pattern = r"^\s*(\w+):\s*(0x[0-9a-f]+),\s*(0x[0-9a-f]+),\s*(0x[0-9a-f]+)[;,]"
    return {k:[int(x, 16) for x in v] for k,*v in re.findall(pattern, raw, re.M|re.I)}

def inspect(package, failure, replay):
    meta = json.loads((HERE / "package-metadata.json").read_bytes())
    assert meta["id"] == 16652400263 and meta["workflow_run"]["id"] == 49056082516
    assert meta["digest"] == "sha256:"+ZIP and meta["workflow_run"]["head_sha"] == NEW
    assert Path(package).stat().st_size == meta["size_in_bytes"] == 7257868
    z = archive(package, ZIP)
    assert len(set(z.namelist())) == len(z.namelist()) == 18
    assert all("/" not in p and "\\" not in p for p in z.namelist())
    manifest = json.loads(z.read("package.json"))
    assert z.read("commit.txt").decode().strip() == manifest["commit"] == NEW
    assert manifest["target"] == "x86_64-pc-windows-msvc" and manifest["version"] == "0.4.0-alpha"
    exe = z.read("nxmd.exe")
    assert len(exe) == 18665984 and digest(exe) == manifest["executable_sha256"] == EXE
    assert re.search(r"Hash\s*:\s*"+EXE+r"\s", z.read("SHA256.txt").decode(), re.I)
    assert exe[:2] == b"MZ"
    offset, = struct.unpack_from("<I", exe, 60)
    assert exe[offset:offset+4] == b"PE\0\0"
    assert struct.unpack_from("<H", exe, offset+4)[0] == 0x8664
    assert struct.unpack_from("<H", exe, offset+24)[0] == 0x20b
    assert struct.unpack_from("<II", exe, offset+24+112+4*8) == (0,0)
    assert manifest["authenticode"] == "NotSigned"
    git("merge-base", "--is-ancestor", MAIN, NEW)
    git("merge-base", "--is-ancestor", OLD, NEW)
    git("merge-base", "--is-ancestor", NEW, EVIDENCE)
    assert all(n == b"ROADMAP.md" or n.startswith(b"docs/") for n in git("diff", "--name-only", NEW, EVIDENCE).splitlines())
    before = palette(MAIN)
    after = palette(NEW)
    assert len(before) == 52 and len(after) == 61
    assert all(after.get(k) == v for k,v in before.items())
    path = "scripts/acceptance/f2-recovery-acl.ps1"
    acl = git("show", NEW+":"+path)
    assert acl == git("show", CONTINUATION+":"+path)
    assert b"Start-Sleep -Milliseconds 150" in acl
    pairs = [
        ("failure", 16652475011, failure, "2ff606c08897d46a4b09f78aa59a5e12414273f0b0d5651d7513974ebaf014fa"),
        ("replay", 16652341685, replay, "09c3a646053ff738b32aa4505f5032e89274c9b4f2ce12eaea24cc0364b3f113"),
    ]
    acl_results = {}
    for tag, artifact, path, sha in pairs:
        contents = archive(path, sha).read("portable/f2-acceptance.json")
        data = json.loads(contents)
        assert data == json.loads(git("show", f"{EVIDENCE}:docs/evidence/s52-correction/acl-{tag}.json"))
        assert data["candidate"] == NEW and data["exe_sha256"] == EXE
        assert data["drafts_after_restart"] == 1 and data["result"] == "Refused before editing"
        if tag == "failure":
            assert data["reopened"] == "sentinel"
        else:
            assert (data["reopened"],data["writable_control"],data["clean_restarts"],data["recovered"]) == ("before","beforey",2,"beforeyz")
        acl_results[tag] = dict(artifact=artifact, zip_sha256=sha, receipt_sha256=digest(contents), fields={k:v for k,v in data.items() if k != "message"})
    print(json.dumps(dict(package=manifest,zip_sha256=ZIP,exe_bytes=len(exe),entries=len(z.namelist()),
          crc="pass",pe="AMD64 PE32+ no certificate table",matching_preset_values=len(before)*3,
          role_count=len(after),acl_script_identical_sha256=digest(acl),acl=acl_results), indent=2))

if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O")
    inspect(*sys.argv[1:])
