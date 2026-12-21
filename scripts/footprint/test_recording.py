"""Tiny v9 structural fixtures. No Windows runtime or capture required."""
import struct
import unittest

from recording import HEADER, KEY_EVENTS, Incomplete, verify


def utc(i):
    return f'1601-01-01T00:00:00.{i:07}Z'


def fixture(product=True, cut=None, tail=False):
    image = r'C:\actor.exe'
    paths = [r'C:\portable', r'C:\vault', r'C:\denied']
    ready, terminal = [dict(path='C:\\' + c * 32 + '.ok', progress=[dict(seen=True)],
                            requested=utc(i), observed=utc(i + 1)) for i, c in [(0, 'a'), (7, 'b')]]
    record = dict(ready=ready, terminal=terminal, controller=17, targetPid=20, processStart=utc(2), started=utc(0),
                  exitUtc=utc(7), executable=image, writer=20, writerPath=image, writerStart=utc(2),
                  writerExit=utc(7), armUtc=utc(0), destinations=[dict(path=x) for x in paths], reg='test',
                  stopRequested=utc(9), stopped=utc(10), exported=utc(11))
    events = [dict(provider='Microsoft-Windows-Kernel-' + provider, pid='20', id='5',
                   fields='{"Status":"0","DataSize":"24","ValueName":"denied"}')
              for provider in ('File', 'Registry')] if product else None
    b = bytearray(0x3a8)
    struct.pack_into('<4sII', b, 0, b'PML_', 9, 1)
    offsets, rows = [], []

    def add(pid, kind, path='', detail=''):
        i = len(rows) + 1
        offsets.append(len(b))
        payload = struct.pack('<I', 17 if kind == (1, 7) else 0) + path.encode()
        if path:
            payload = bytes(64 if kind == (3, 24) else 0) + struct.pack('<H', 0x8000 | len(path))
            payload += bytes(2 if kind == (3, 24) else 14) + path.encode()
        b.extend(HEADER.pack(pid + 1, 0, *kind, 0, i, 0, i, 0, 0, 0, len(payload), 0) + payload)
        rows.append({'PID': str(pid), 'Operation': KEY_EVENTS[kind], 'Path': path, 'Result': 'SUCCESS',
                     'Detail': detail, 'Time of Day': f'12:00:00.{i:07} AM'})

    add(17, (3, 24), ready['path'])
    add(20, (1, 7), detail=image)
    for path in paths:
        add(20, (3, 24), path)
    if product:
        add(20, (1, 2), detail='Exit Status: 0')
    add(20, (2, 4), r'HKCU\test\denied', 'Length: 24')
    if not product:
        add(20, (1, 2), detail='Exit Status: 0')
        record['drain'] = dict(path='C:\\' + 'c'*32 + '.ok', progress=[dict(seen=True)],
                               requested=utc(7), observed=utc(8))
        add(17, (3, 24), record['drain']['path'])
        terminal.update(requested=utc(8), observed=utc(9))
    add(17, (3, 24), terminal['path'])
    if tail:
        add(20, (3, 24), 'late')
        rows.pop()
        offsets.pop()
    elif cut:
        del b[offsets[cut]:]
        del rows[cut:]
        del offsets[cut:]
    index = len(b)
    for x in offsets:
        b.extend(struct.pack('<IB', x, 0))
    procs = len(b)
    b.extend(struct.pack('<5I', 2, 18, 21, 20, 92))
    for pid in (17, 20):
        b.extend(struct.pack('<III60x', pid + 1, pid, 17))
    strings = len(b)
    encoded = image.encode('utf-16le')
    b.extend(struct.pack('<III', 1, 8, len(encoded)) + encoded)
    struct.pack_into('<I', b, 0x234, len(rows))
    struct.pack_into('<QQQQ', b, 0x240, 0x3a8, index, procs, strings)
    return b, rows, record, {}, events


class Recording(unittest.TestCase):
    def test_complete(self):
        for product in (True, False):
            case = fixture(product)
            verify(*case)
            self.assertEqual(case[3]['afterExitRows'], int(product))

    def test_qualification_requires_drain(self):
        case = fixture(False)
        del case[2]['drain']
        with self.assertRaisesRegex(Incomplete, 'missing or duplicated'):
            verify(*case)

    def test_interleaved_domains(self):
        # The network event is physically last but indexed just before terminal.
        b, rows, record, report, events = fixture()
        index = struct.unpack_from('<Q', b, 0x248)[0]
        network = HEADER.pack(18, 0, 5, 1, 0, 1 << 29, 0, 9, 0, 0, 0, 0, 0)
        b[index:index] = network
        slot = index + len(network) + 35
        b[slot:slot] = struct.pack('<IB', index, 0)
        for offset, delta in [(0x248, len(network)), (0x250, len(network)+5), (0x258, len(network)+5)]:
            struct.pack_into('<Q', b, offset, struct.unpack_from('<Q', b, offset)[0] + delta)
        struct.pack_into('<I', b, 0x234, 9)
        rows.insert(-1, dict(rows[-1], Operation='TCP Send', Path='', **{'Time of Day': '12:00:00.0000009 AM'}))
        verify(b, rows, record, report, events)

    def test_matching_short_exports(self):
        # The cut after row five still contains every ordinary file write.
        for cut in (5, 6, 7):
            with self.subTest(cut=cut), self.assertRaises(Incomplete):
                verify(*fixture(cut=cut))

    def test_unindexed_after_terminal(self):
        with self.assertRaisesRegex(Incomplete, 'unindexed'):
            verify(*fixture(tail=True))

    def test_actor_outside_witness_day(self):
        for slot in (1, 5, 6):
            b, rows, record, report, events = fixture()
            index = struct.unpack_from('<Q', b, 0x248)[0]
            offset = struct.unpack_from('<I', b, index + slot * 5)[0]
            struct.pack_into('<Q', b, offset + 28, 864000000000 + slot + 1)
            with self.subTest(slot=slot), self.assertRaises(Incomplete):
                verify(b, rows, record, report, events)

    def test_corruption(self):
        changes = {
            'short CSV': lambda b, rows, r, e: rows.pop(),
            'short PML': lambda b, rows, r, e: b.__delitem__(slice(-20, None)),
            'gap': lambda b, rows, r, e: struct.pack_into('<I', b, 0x3a8 + 16, 5),
            'PID': lambda b, rows, r, e: rows[-1].update(PID=20),
            'false exit': lambda b, rows, r, e: rows[5].update(Detail='Exit Status: 1'),
            'operation': lambda b, rows, r, e: rows[-1].update(Operation='ReadFile'),
            'clock': lambda b, rows, r, e: rows[-1].update({'Time of Day': rows[0]['Time of Day']}),
            'premature': lambda b, rows, r, e: r['terminal'].update(requested=utc(3)),
            'reused': lambda b, rows, r, e: r['terminal'].update(path=r['ready']['path']),
            'wrong path': lambda b, rows, r, e: rows[-1].update(Path='other'),
            'no progress': lambda b, rows, r, e: r['ready']['progress'][0].update(seen=False),
            'missing ETW': lambda b, rows, r, e: e.pop(),
            'unmatched registry event': lambda b, rows, r, e: e.append(e[-1]),
        }
        for label, change in changes.items():
            b, rows, r, report, events = fixture()
            change(b, rows, r, events)
            with self.subTest(label=label), self.assertRaises(Incomplete):
                verify(b, rows, r, report, events)


if __name__ == '__main__':
    unittest.main()
