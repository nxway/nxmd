"""One trusted release-build package, independent of the validation driver SHA."""
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

from package import api, extract, require

env = os.environ
repo = env["GITHUB_REPOSITORY"]
subject, run = env["SOURCE_SHA"], env["SOURCE_RUN_ID"]
driver = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
require(driver == env["GITHUB_SHA"] and repo == "nxway/nxmd", "Unexpected driver")
require(re.fullmatch(r"[a-f0-9]{40}", subject) and re.fullmatch(r"[1-9][0-9]*", run), "Invalid source")
origin = json.loads(api(f"runs/{run}"))
require(origin["path"] == ".github/workflows/windows.yml" and origin["head_sha"] == subject
        and origin["head_repository"]["full_name"] == origin["repository"]["full_name"] == repo
        and origin["event"] in ("push", "workflow_dispatch"), "Wrong build source")
jobs = json.loads(api(f"runs/{run}/jobs?per_page=100"))
build = [job for job in jobs["jobs"] if job["name"] == "build"]
require(len(build) == 1 and len(jobs["jobs"]) == jobs["total_count"]
        and build[0]["head_sha"] == subject and build[0]["conclusion"] == "success", "Missing passing build")
# Never run code from the source checkout as part of the driver.
cargo = subprocess.check_output(["gh", "api", "-H", "Accept: application/vnd.github.raw+json",
                                 f"repos/{repo}/contents/Cargo.toml?ref={subject}"])
version = tomllib.loads(cargo.decode())["package"]["version"]
expected = f"nxmd-windows-x64-v{version}-{subject}"
items = json.loads(api(f"runs/{run}/artifacts?per_page=100"))
matches = [a for a in items["artifacts"] if a["name"] == expected]
require(len(matches) == 1 and len(items["artifacts"]) == items["total_count"], "Ambiguous package")
artifact = matches[0]["id"]
item = json.loads(api(f"artifacts/{artifact}"))
owner = item["workflow_run"]
require(item["id"] == artifact and item["name"] == expected and not item["expired"]
        and owner["head_sha"] == subject and str(owner["id"]) == run
        and str(owner["repository_id"]) == env["GITHUB_REPOSITORY_ID"], "Unexpected Windows artifact")
digest, sha = extract(api(f"artifacts/{artifact}/zip"), item, Path("artifacts"), subject, version)
record = dict(repository=repo, source=subject, driver=driver, run=run, build_job=build[0]["id"],
              artifact=artifact, name=expected, zip_sha256=digest, exe_sha256=sha)
Path("smoke-results").mkdir()
Path("smoke-results/package.json").write_text(json.dumps(record, indent=2))
print(json.dumps(record))
