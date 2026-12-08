"""Fresh Linux GPUI worker processes, one at a time. Never reads a personal vault."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("out", type=Path)
parser.add_argument("campaign", choices=["oracles", "poll", "edits", "phases", "workers", "controls"])
parser.add_argument("--cases", nargs="+", default=["100-plain", "1024-formatted", "4096-formatted"])
parser.add_argument("--pairs", type=int, default=3)
parser.add_argument("--rounds", type=int, default=12)
parser.add_argument("--control-mode", choices=["base","incremental","shared-lines","scratch"], default="base")
args = parser.parse_args()
binary = args.binary.resolve()
args.out.mkdir(parents=True, exist_ok=True)
binary_sha = hashlib.file_digest(binary.open("rb"), "sha256").hexdigest()
raw = args.out / args.campaign
raw.mkdir(exist_ok=True)

def fixture(case):
    kib, style = case.split("-")
    n = int(kib) * 1024
    heading = f"# F4 note {int(kib):05d}\r\n\r\n".encode()
    block = ("A local note with **weight**, 東京, e\u0301 and 🙂.\n\n"
             "| Code | Unit | Description |\r\n| --- | --- | --- |\r\n"
             "| A | 15 | Use the original dimensions |\n\n").encode()
    count, end = divmod(n-len(heading),len(block))
    data = heading + block*count + b"."*end
    return re.sub(b"[#*|]",b"x",data) if style=="plain" else data

def run(name, selector, mode="base", *, ignored=True, env=None, fixture_sha=None):
    target = raw / (name + ".log")
    with target.open("x") as stream:
        cmd = [str(binary), selector, "--nocapture", "--test-threads=1"]
        if ignored:
            cmd.append("--ignored")
        variables = {k:v for k,v in os.environ.items() if not k.startswith("NXMD_WORKER_")}
        variables.update({"NXMD_WORKER_MODE":mode}, **(env or {}))
        start=time.monotonic()
        proc = subprocess.Popen(cmd,env=variables,stdout=stream,stderr=subprocess.STDOUT)
        hwm_kib = 0
        stopped = None
        try:
            while proc.poll() is None:
                try:
                    status = Path(f"/proc/{proc.pid}/status").read_text()
                    match = re.search(r"^VmHWM:\s+(\d+)",status,re.M)
                    if match: hwm_kib = max(hwm_kib,int(match[1]))
                except FileNotFoundError:
                    pass
                if time.monotonic()-start > 240 or hwm_kib > 2_000_000:
                    stopped = "time guard" if time.monotonic()-start > 240 else "RSS guard"
                    proc.kill()
                    break
                time.sleep(.025)
            code = proc.wait()
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
    log=target.read_text(errors="replace")
    passed=bool(re.search(r'test result: ok\. [1-9]\d* passed;',log)) and code==0
    meta={"mode":mode, "log":target.name, "binary_sha256":binary_sha, "fixture_sha256":fixture_sha,
          "seconds":time.monotonic()-start, "exit":code, "passed":passed, "stopped":stopped,
          "sampled_linux_vm_hwm_kib":hwm_kib, "args":cmd[1:],
          "env":{k:v for k,v in variables.items() if k.startswith("NXMD_WORKER_")}}
    with (raw/"receipts.jsonl").open("a") as out:
        out.write(json.dumps(meta,sort_keys=True)+"\n")
    print(name,round(meta["seconds"],2),flush=True)
    assert passed, f"{target}: {code}, {stopped}"
    return log

if args.campaign=="oracles":
    for seed in [11,107,7021,0x346878]:
        values = set()
        for mode in ["base","incremental","shared-lines"]:
            log=run(f"{seed}-{mode}","worker_edit_oracle",mode,env={"NXMD_WORKER_SEED":str(seed)})
            values.add(re.search(r'oracle (\d+ [a-f0-9]{64})',log)[1])
        assert len(values)==1,values
elif args.campaign=="poll":
    for pair in range(args.pairs):
        for files in [100,4]:
            modes=["base","scratch"]
            if pair%2: modes.reverse()
            for mode in modes:
                run(f"{pair}-{files}-{mode}","worker_poll",mode,env={"NXMD_WORKER_FILES":str(files)},fixture_sha=hashlib.sha256(b"x" * (8192 if files==100 else 1024*1024)).hexdigest())
elif args.campaign in ("edits","phases"):
    modes=["base","incremental","shared-lines"]
    with tempfile.TemporaryDirectory() as tmp:
        for case in args.cases:
            data=fixture(case)
            note=Path(tmp)/"source.md"
            note.write_bytes(data)
            digest=hashlib.sha256(data).hexdigest()
            for pair in range(args.pairs):
                order=modes[pair%3:]+modes[:pair%3]
                for mode in order:
                    settings={"NXMD_WORKER_NOTE":str(note),"NXMD_WORKER_ROUNDS":str(args.rounds)}
                    if args.campaign=="phases": settings["NXMD_WORKER_PHASES"]="1"
                    run(f"{case}-{pair}-{mode}","worker_edit_frame",mode,env=settings,fixture_sha=digest)
elif args.campaign=="workers":
    for pair in range(args.pairs):
        for name in ["worker_catalog_and_search","worker_find_owner"]:
            run(f"{pair}-{name}",name,env={"NXMD_WORKER_PHASES":"1"})
else:
    for name in ["vault_search::tests::","find::tests::","navigation_tests::"]:
        run(name.replace(":",""),name,args.control_mode,ignored=False)
