"""Authenticate the original Actions ZIP before any Windows consumer launches it."""

import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import zipfile


def require(condition, reason):
    if not condition:
        raise SystemExit(reason)


def api(path):
    # gh handles the artifact redirect. Keep binary stdout out of the runner log.
    return subprocess.check_output(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/{path}"])


def extract(data, item, destination, source, version):
    digest = hashlib.sha256(data).hexdigest()
    require(item["size_in_bytes"] == len(data) and item["digest"] == "sha256:" + digest,
            "Actions ZIP digest or size mismatch")
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        destination.mkdir()
        for name in archive.namelist():
            require(not name.startswith("/") and not re.search(r"[:\\]|(^|/)\.\.(/|$)", name),
                    "Unsafe ZIP path")
        require(len(set(archive.namelist())) == len(archive.namelist()), "Duplicate ZIP entries")
        archive.extractall(destination)  # Reads every member and verifies CRCs.

    def read(name):
        return (destination / name).read_text(encoding="utf-8-sig").strip()

    manifest = json.loads(read("package.json"))
    exe = (destination / "nxmd.exe").read_bytes()
    pe = int.from_bytes(exe[60:64], "little")
    require(exe[:2] == b"MZ" and exe[pe:pe+6] == b"PE\x00\x00\x64\x86", "Expected x64 PE")
    sha = hashlib.sha256(exe).hexdigest()
    require(read("commit.txt") == source == manifest["commit"] and manifest["version"] == version
            and manifest["product"] == "nxmd" and manifest["target"] == "x86_64-pc-windows-msvc"
            and manifest["executable_sha256"].lower() == sha and sha in read("SHA256.txt").lower(),
            "Package identity mismatch")
    return digest, sha


def main():
    env = os.environ
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    require(source == env["GITHUB_SHA"], "Driver checkout mismatch")
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    expected = f"nxmd-windows-x64-v{version}-{source}"
    standalone = "SOURCE_RUN_ID" in env
    run = env["SOURCE_RUN_ID"] if standalone else env["GITHUB_RUN_ID"]
    require(re.fullmatch("[1-9][0-9]*", run), "Invalid release run")
    if standalone:
        origin = json.loads(api(f"runs/{run}"))
        require(origin["path"] == ".github/workflows/windows.yml" and origin["head_sha"] == source
                and origin["conclusion"] == "success" and origin["status"] == "completed",
                "Dialogs require a successful Windows release run on this commit")
        items = json.loads(api(f"runs/{run}/artifacts?per_page=100"))
        matches = [a for a in items["artifacts"] if a["name"] == expected]
        require(len(matches) == 1 and len(items["artifacts"]) == items["total_count"],
                "Expected one unambiguous package")
        artifact = str(matches[0]["id"])
    else:
        artifact = env["PACKAGE_ID"]
    require(re.fullmatch("[1-9][0-9]*", artifact), "Missing artifact identity")
    item = json.loads(api(f"artifacts/{artifact}"))
    owner = item["workflow_run"]
    require(str(item["id"]) == artifact and item["name"] == expected and not item["expired"]
            and str(owner["id"]) == run and str(owner["repository_id"]) == env["GITHUB_REPOSITORY_ID"],
            "Unexpected or expired Windows artifact")
    if not standalone:
        require(item["digest"] == "sha256:" + env["PACKAGE_DIGEST"], "Build digest mismatch")
    digest, sha = extract(api(f"artifacts/{artifact}/zip"), item, Path(sys.argv[1]), source, version)
    if not standalone:
        require(sha == env["EXE_DIGEST"], "Build executable mismatch")
    record = dict(repository=env["GITHUB_REPOSITORY"], source=source, driver=env["GITHUB_WORKFLOW_SHA"],
                  run=run, artifact=artifact, name=expected, zip_sha256=digest, exe_sha256=sha)
    print(json.dumps(record))
    with open(env["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as summary:
        print("### Authenticated package", json.dumps(record), sep="\n\n    ", file=summary)


if __name__ == "__main__":
    main()
