"""Copy only the test executable identified by a successful Cargo JSON build."""

import json
import shutil
import sys
from pathlib import Path

events = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines()]
assert events[-1].get("reason") == "build-finished" and events[-1]["success"]
binaries = [
    event["executable"]
    for event in events
    if event.get("executable")
    and event["target"]["name"] == "nxmd"
    and event["profile"]["test"]
]
assert len(binaries) == 1, binaries
shutil.copy2(binaries[0], sys.argv[2])
