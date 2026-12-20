"""Assemble the development guides and check them again after ZIP extraction."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tomllib

GUIDES = {
    "windows-install.md": "README-WINDOWS.md",
    "windows-development.md": "RELEASE-NOTES.md",
    "portable.md": "PORTABLE.md",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    root = args.package
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    digest = hashlib.sha256((root / "nxmd.exe").read_bytes()).hexdigest()
    manifest = json.loads((root / "package.json").read_text(encoding="utf-8-sig"))
    if (manifest["commit"], manifest["version"], manifest["executable_sha256"]) != (commit, version, digest):
        raise SystemExit("Documentation must match the packaged source, version and executable")

    def link(match):
        name = match[1]
        if name in GUIDES:
            return f"]({GUIDES[name]})"
        if not (Path("docs") / name).is_file():
            raise SystemExit(f"Unknown guide reference {name}")
        return f"](https://github.com/nxway/nxmd/blob/{commit}/docs/{name})"

    for source, name in GUIDES.items():
        text = (Path("docs") / source).read_text(encoding="utf-8")
        text = re.sub(r"\]\(([\w-]+\.md)\)", link, text)
        if name == "RELEASE-NOTES.md":
            heading, body = text.split("\n", 1)
            text = (f"{heading}\n\nVersion {version} · Source {commit}\n\n"
                    f"nxmd.exe SHA-256 {digest}\n{body}")
        path = root / name
        if not args.check:
            path.write_bytes(text.encode("utf-8"))
        if path.read_bytes() != text.encode("utf-8"):
            raise SystemExit(f"Wrong development guide in extracted package: {name}")

    notes = (root / "RELEASE-NOTES.md").read_text(encoding="utf-8")
    for required in ("development build", "protected workspace v5", "bounded automatic retries",
                     "Ctrl+Shift+R", "Close without saving workspace", "no release approval"):
        if required not in notes:
            raise SystemExit(f"Missing development guidance: {required}")
    if "UNVERIFIED for this build" in notes or "no automatic retry" in notes:
        raise SystemExit("Historical release guidance in development package")
    print(f"Verified three development guides for {commit} ({version}, {digest})")


if __name__ == "__main__":
    main()
