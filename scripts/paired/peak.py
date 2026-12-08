"""Emit each original shipping peak immediately. The full scorer pairs all three lanes."""
import argparse
import json
from pathlib import Path

from score import MIB, extract, read_json

if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('case')
    p.add_argument('side', choices=('baseline','candidate'))
    p.add_argument('gates', choices=('perf02','observational'))
    args = p.parse_args()
    root = Path('evidence')
    folder = root / args.case / args.side
    host = read_json(root / 'host.json')
    pin = read_json(root / f'{args.side}-pin.json')
    launch = extract(folder, args.case, args.side, host['lane'], host, pin)
    ordinary = args.case == 'peak-100-plain'
    observed = launch['increment_bytes'] if ordinary else launch['counter']['peak_bytes']
    cap = (32 if ordinary else 220)*MIB
    exceeded = args.side == 'candidate' and args.gates == 'perf02' and observed > cap
    value = dict(case=args.case, side=args.side, lane=host['lane'], bytes=observed, MiB=observed/MIB,
                 counter='incremental private' if ordinary else 'peak private', over_gate=exceeded)
    (folder / 'early-peak.json').write_text(json.dumps(value), encoding='utf-8')
    print(json.dumps(value), flush=True)
    if exceeded:
        print(f"::error title={args.case} lane {host['lane']}::{observed/MIB:.3f} MiB exceeds {cap/MIB:.0f} MiB", flush=True)
    raise SystemExit(exceeded)
