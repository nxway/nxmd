"""Per-process high-water mark of requested Rust payload in the attributed build."""
import argparse
import hashlib
import json
from pathlib import Path

from score import HASHES, MIB, lines, read_json, require


def inspect(root, style, driver_exit, gates):
    build = read_json(root / 'build.json')
    folder = root / style
    result = dict(style=style, source=build['source'], observer=build['observer'],
                  executable_sha256=build['exe'], side=build['side'], exit=driver_exit,
                  gates=gates, failures=[])
    try:
        fixture = read_json(folder / 'fixture.json')
        require(fixture['bytes'] == 4*MIB and fixture['sha256'] == HASHES['4096-' + style], 'controlled fixture mismatch')
        result['fixture'] = fixture
        heap = folder / 'heap.jsonl'
        result['heap_sha256'] = hashlib.sha256(heap.read_bytes()).hexdigest()
        heap_rows = lines(heap)
        stamped = [r for r in heap_rows if 'peak' in r]
        require(stamped and all(r['peak'] > 0 and len(r['live']) == 20 for r in stamped), 'missing allocator stamps')
        channels = [r for r in heap_rows if r.get('rows') == 171195 and len(r['channel_bytes']) == 10]
        require(channels, 'missing full sized row publication')
        result['full_layouts'] = len(channels)
        result['observed_row_capacities'] = sorted({r['row_capacity'] for r in channels})
        widget_fields = ('widget_rows','widget_slot_bytes','widget_slots_per_page','widget_directory_len',
                         'widget_directory_capacity','widget_directory_slot_bytes','widget_directory_bytes',
                         'widget_pages','widget_payload_bytes')
        ledgers = []
        for row in channels:
            require(row['dense_capacities'] == [171195] * 9, 'nine dense row capacities differ from exact reservations')
            require(row['widget_rows'] == row['rows'], 'widget channel logical length differs')
            require(row['widget_directory_bytes'] == row['widget_directory_capacity'] * row['widget_directory_slot_bytes'], 'directory byte accounting')
            require(row['widget_directory_len'] <= row['widget_directory_capacity'], 'directory dimensions')
            require(row['channel_bytes'][2] == row['widget_directory_bytes'] + row['widget_payload_bytes'], 'widget channel backing ledger')
            require(row['widget_slot_bytes'] > 0, 'widget slot size unavailable')
            if build['side'] == 'candidate':
                require(row['widget_slots_per_page'] == 16 and row['widget_pages'] <= row['widget_directory_len'], 'sparse page size or count')
                require(row['widget_payload_bytes'] == row['widget_pages'] * row['widget_slots_per_page'] * row['widget_slot_bytes'], 'sparse page payload bytes')
            else:
                require(row['widget_payload_bytes'] == row['widget_rows'] * row['widget_slot_bytes'] and row['widget_directory_bytes'] == 0, 'dense baseline widget ledger')
            shape = {name: row[name] for name in widget_fields}
            shape.update(channel_bytes=row['channel_bytes'], dense_capacities=row['dense_capacities'])
            if shape not in ledgers:
                ledgers.append(shape)
        result['full_layout_backing'] = ledgers
        result['stamps'] = len(stamped)
        peak = max(stamped, key=lambda r: r['peak'])
        result.update(peak_live_bytes=peak['peak'], peak_live_MiB=peak['peak']/MIB, within_145_MiB=peak['peak'] <= 145*MIB, first_observed_at=peak['stage'])
        events = lines(folder / 'events.jsonl')
        env, = [e['data'] for e in events if e['kind'] == 'environment']
        require(env['commit'] == build['source'] and env['hash'].lower() == build['exe'] and env['machine'] == build['machine'], 'source, observer process or runner mismatch')
        phases = [e['data'] for e in events if e['kind'] == 'phase']
        require(phases == ['warm','open-idle','before-edit','saved','restored','copied','closed-5','closed-30'], 'incomplete lifecycle')
        require(driver_exit == 0 and any(e['kind'] == 'exit' for e in events), 'tagged native driver did not exit cleanly')
        if gates == 'perf02' and build['side'] == 'candidate' and peak['peak'] > 145*MIB:
            result['failures'].append(f"{style} tagged peak exceeds 145 MiB: {peak['peak']/MIB:.3f} MiB")
    except (OSError, KeyError, TypeError, ValueError) as exc:
        result['failures'].append(str(exc))
    return result


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('root', type=Path)
    p.add_argument('style', choices=('plain','formatted'))
    p.add_argument('driver_exit', type=int)
    p.add_argument('gates', choices=('perf02','observational'))
    args = p.parse_args()
    result = inspect(args.root, args.style, args.driver_exit, args.gates)
    print(json.dumps(result), flush=True)
    (args.root / f'score-{args.style}.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    raise SystemExit(bool(result['failures']))
