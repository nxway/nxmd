"""One pair shares a desktop (counterbalanced), one runner per work group and lane."""
import argparse
import json
from pathlib import Path


GROUPS = {
    'memory': ('peak-4096-plain', 'peak-4096-formatted', 'peak-100-plain'),
    'edit': ('edit-100-plain', 'edit-4096-plain', 'edit-4096-formatted', 'edit-dense', 'edit-4096-distinct'),
    'paint': ('paint-100', 'paint-4096'),
    'retire': ('retire-4096-plain', 'retire-100-plain'),
    'frozen': ('frozen-8-plain', 'frozen-4096-plain', 'frozen-4096-formatted', 'frozen-4096-distinct', 'frozen-4096-thirty-two-tables'),
    'cold': ('cold-100-plain', 'cold-4096-plain', 'cold-4096-formatted'),
}
ALL = [case for cases in GROUPS.values() for case in cases]


def cases(request):
    selected = []
    for key in request.split(','):
        key = key.strip()
        if key == 'full':
            selected.extend(c for c in ALL if not c.startswith('cold-'))
        elif key == 'cold-dense':
            selected.extend((*GROUPS['cold'], 'edit-dense'))
        elif key in GROUPS:
            selected.extend(GROUPS[key])
        elif key in ALL:
            selected.append(key)
        else:
            raise ValueError(f'unknown work group or case {key!r}')
    return list(dict.fromkeys(selected))


def matrix(selected):
    cells = []
    for group, members in GROUPS.items():
        ordered = [case for case in members if case in selected]
        if not ordered:
            continue
        for lane in (1, 2, 3):
            # Rotate fixtures across lanes, preserving the original odd/even large fixture order.
            shift = (lane - 1) % len(ordered)
            if group == 'memory' and all(c in ordered for c in GROUPS['memory'][:2]):
                run = ['peak-4096-formatted', 'peak-4096-plain'] if lane % 2 else ['peak-4096-plain', 'peak-4096-formatted']
                run += [c for c in ordered if c not in run]
            else:
                run = ordered[shift:] + ordered[:shift]
            cells.append(dict(group=group, lane=lane, cases=','.join(run)))
    return {'include': cells}


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('selection')
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('a', encoding='utf-8') as output:
        print('matrix=' + json.dumps(matrix(cases(args.selection)), separators=(',', ':')), file=output)
