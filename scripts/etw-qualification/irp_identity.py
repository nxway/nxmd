"""Resolve a first NTFS metadata name only inside its still-owned write request."""
from bisect import bisect_left, bisect_right
from collections import defaultdict


def number(value):
    return int(str(value), 0)


class WriteLifetimes:
    def __init__(self, merged, device):
        self.rows = merged
        self.times = [r[0] for r in merged]
        self.metadata = {device.rstrip('\\').casefold() + '\\' + leaf for leaf in ('$logfile', '$mft')}
        self.requests = defaultdict(list)
        for t, kind, event, pid, tid, f in merged:
            if kind == 'File' and f.get('Irp'):
                self.requests[f['Irp']].append((t, event, pid, tid, f))

    def resolve(self, start, pid, tid, write):
        irp, obj, key = (write.get(name) for name in ('Irp', 'FileObject', 'FileKey'))
        if not (irp and obj and key) or obj == key:
            return None
        sequence = self.requests[irp]
        starts = [i for i, row in enumerate(sequence) if row[0] == start]
        if len(starts) != 1:
            return None
        i = starts[0]
        if sequence[i][1:4] != (16, pid, tid) or i + 1 == len(sequence):
            return None
        if i and sequence[i-1][1] != 24:
            return None
        end, op, end_pid, end_tid, completion = sequence[i+1]
        if (op, end_pid, end_tid) != (24, pid, tid) or end <= start:
            return None
        if number(completion['Status']) != 0 or number(completion['ExtraInformation']) != number(write['IOSize']):
            return None
        manifest_names, classic_names, peers = [], [], 0
        for t, kind, event, who, thread, fields in self.rows[bisect_left(self.times, start):bisect_right(self.times, end)]:
            if kind not in ('File', 'KF'):
                continue
            if (fields.get('FileObject') not in (obj, key) and fields.get('FileKey') not in (obj, key)
                    and fields.get('Irp') != irp and fields.get('IrpPtr') != irp):
                continue
            if kind == 'File' and (fields is write or fields is completion):
                continue
            if not start < t < end:
                return None
            if (kind, event) == ('File', 10) and who == 4 and fields.get('FileKey') == key:
                manifest_names.append(fields.get('FileName', '').casefold())
            elif (kind, event) == ('KF', 32) and fields.get('FileObject') == key:
                classic_names.append(fields.get('FileName', '').casefold())
            elif (kind, event) == ('KF', 68) and (who, thread) == (pid, tid):
                pairs = [('IrpPtr','Irp'), ('FileObject','FileObject'), ('FileKey','FileKey'),
                         ('Offset','ByteOffset'), ('IoSize','IOSize'), ('IoFlags','IOFlags'), ('TTID','IssuingThreadId')]
                if any(number(fields[a]) != number(write[b]) for a,b in pairs):
                    return None
                peers += 1
            else:
                return None
        if peers == 1 and len(manifest_names) == 1 and manifest_names == classic_names and manifest_names[0] in self.metadata:
            return manifest_names[0]
        return None
