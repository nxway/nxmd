"""Require every applicable Windows job and its evidence. Dialogs run separately."""

import json
import os
import re
from pathlib import Path


def failures(jobs, ref):
    required = {"build", "editor-tests", "functional", "footprint", "find-native", "vault-search-native"}
    expected = dict.fromkeys(required, "success")
    decoration = ref == "refs/heads/performance/gpui-decoration-capacity"
    expected["decoration-controls"] = "success" if decoration else "skipped"
    for job, result in expected.items():
        actual = jobs.get(job, {}).get("result", "missing")
        if actual != result:
            yield f"{job} expected {result}, got {actual}"
    for job in jobs.keys() - expected.keys():
        yield f"Unexpected gate {job}"
    build = jobs.get("build", {}).get("outputs", {})
    for field in ("package", "digest", "executable"):
        pattern = r"[1-9][0-9]*" if field == "package" else r"[a-f0-9]{64}"
        if not re.fullmatch(pattern, build.get(field, "")):
            yield f"Missing or invalid package binding ({field})"
    native = jobs.get("functional", {}).get("outputs", {})
    if native.get("ime") != "success":
        yield "Japanese IME exercise missing or unsuccessful"
    comparison = (native.get("baseline"), native.get("comparison"))
    if comparison not in {("success", "success"), ("failure", "skipped")}:
        yield "Missing or inconsistent process comparison result"
    if jobs.get("footprint", {}).get("outputs", {}).get("qualification_and_trace") != "success":
        yield "Observer and trace incomplete"
    for job, receipt in (("footprint", "encrypted"), ("functional", "smoke")):
        if not jobs.get(job, {}).get("outputs", {}).get(receipt):
            yield f"Missing {job} evidence ({receipt})"


if __name__ == "__main__":
    jobs = json.loads(os.environ["JOBS"])
    errors = list(failures(jobs, os.environ["GITHUB_REF"]))
    with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a", encoding="utf-8") as out:
        print("### Windows validation", file=out)
        for job, result in jobs.items():
            print(f"- {job} — {result['result']}", file=out)
            for k, v in result.get("outputs", {}).items():
                print(f"  - {k} — {v or 'unavailable'}", file=out)
        print("\nStandalone dialogs require separate verification on this successful run.", file=out)
        for error in errors:
            print(f"\n**HOLD** {error}", file=out)
    if errors:
        raise SystemExit("\n".join(errors))
