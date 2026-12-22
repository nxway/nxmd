"""Portable rejection controls. Does not launch the product or touch the registry."""
import copy
import hashlib
import unittest

from audit import Win, assess, check_zone, extended, load, HERE, PHASES, NAMES

DATA, VAULT = Win("C:/tmp/install/data"), Win("C:/tmp/vault")
SIZES = {"incoming.json": 17, "invalid.json": 5}
ACTOR = 8121
ZONE = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap\ProxyBypass"


def row(op, path, detail="", pid=ACTOR):
    return dict(PID=str(pid), Operation=op, Path=str(path), Result="SUCCESS", Detail=detail)


def valid():
    rows = []
    editor = VAULT / (".nxmd-save-" + hashlib.sha256(b"trace.md").hexdigest()) / "editor"
    note = VAULT / "Trace.md"
    prefs = DATA / "settings.json"

    def stage(dest, replace=False):
        tmp = (DATA if dest == prefs else VAULT) / f".tmp{len(rows)}"
        rows.extend([row("WriteFile", tmp), row("FlushBuffersFile", tmp),
                     row("SetRenameInformationFile", tmp, f"ReplaceIfExists: {replace}, FileName: {dest}")])

    stage(editor)
    rows.extend([row("SetRenameInformationEx", note, "Flags: D, FileName: " + str(editor.parent / "displaced")),
                 row("SetRenameInformationEx", editor, "Flags: E, FileName: " + str(note))])
    stage(prefs)
    rows.append(row("ReadFile", VAULT / "invalid.json", "Offset: 0, Length: 5"))
    stage(VAULT / "explicit.json")
    rows.extend([row("ReadFile", VAULT / "incoming.json", f"Offset: {a}, Length: {b}")
                 for a, b in ((0, 4), (4, 13))])
    stage(prefs, True)
    return rows


def review(rows):
    report = {}
    events = list(extended(rows, ACTOR, report))
    result = assess(events, ACTOR, DATA, VAULT, SIZES)
    return not result["problems"] and not report["otherZoneMutations"]


class Independent(unittest.TestCase):
    def test_bad_legacy(self):
        self.assertIsInstance(load(HERE / "invalid.json"), list)
        self.assertEqual(len(load(HERE / "graphite.json")["colors"]), 61)

    def test_positive(self):
        self.assertTrue(review(valid()))
        self.assertTrue(review(valid() + [row("WriteFile", "D:/outside.log", pid=9)]))
        self.assertTrue(review(valid() + [row("WriteFile", r"C:\$Mft")]))
        self.assertTrue(review(valid() + [row("RegSetValue",
            r"HKLM\SYSTEM\CurrentControlSet\Services\bam\State\UserSettings\S-1-2\abc")]))

    def test_omissions(self):
        for i in range(len(valid())):
            with self.subTest(i=i):
                rows = valid()
                rows.pop(i)
                self.assertFalse(review(rows))
                rows = valid()
                rows[i]["PID"] = "2"
                self.assertFalse(review(rows))

    def test_endpoints(self):
        for bad in [
            row("RegSetValue", ZONE, "DWord, Data: 1"),
            row("RegSetValue", ZONE, "DWord, Data: 1", pid=8),
            row("RegCreateKey", r"HKCU\Software\RunMRU", "REG_OPENED_EXISTING_KEY"),
            row("RegDeleteValue", r"HKCU\Software\CIDSizeMRU\0"),
            row("RegSetValue", r"HKLM\SYSTEM\Software\Microsoft\TIP\AggregateResults\data"),
            row("WriteFile", r"\Device\NamedPipe\srvsvc"),
            row("SetPipeInformation", r"\Device\NamedPipe\srvsvc"),
            row("SetStorageReservedIdInformation", "C:/cache.db"),
            row("SetHardLinkInformationEx", DATA / "x", "FileName: C:/outside"),
            row("SetLinkInformation", "C:/outside", f"FileName: {VAULT}/new"),
            row("SetRenameInformationEx", VAULT / "x", ""),
            row("SetRenameInformationEx", VAULT / "x", f"FileName: {VAULT}/new, FileName: C:/outside"),
            row("SetRenameInformationEx", VAULT / "x", f"FileName: {VAULT}/../outside"),
            row("SetDispositionInformationEx", DATA / "settings.json"),
            row("WriteFile", DATA / "profile/injected.json"),
            row("WriteFile", VAULT / "cancelled.json"),
            row("WriteFile", VAULT / "occupied.json"),
            row("ReadFile", VAULT / "incoming.json", "Offset: 0, Length: 2"),
            row("TCP Send", "network"),
        ]:
            with self.subTest(bad=bad):
                self.assertFalse(review(valid() + [bad]))

    def test_paging_flush(self):
        rows = valid()
        paging = row("WriteFile", rows[0]["Path"], "I/O Flags: Non-cached, Paging I/O, Synchronous Paging I/O")
        rows.insert(2, paging)
        self.assertTrue(review(rows))
        rows[0] = paging
        self.assertFalse(review(rows))
        rows = valid()
        rows.insert(2, row("WriteFile", rows[0]["Path"]))
        self.assertFalse(review(rows))

    def test_missing_rename_flag(self):
        rows = valid()
        rows[11]["Detail"] = rows[11]["Detail"].replace("False", "True")
        self.assertFalse(review(rows))

    def test_zone_baselines(self):
        stages = ["before-observer", "before-launch", *PHASES, "exited", "idle", "finished"]
        for present in (False, True):
            value = dict(length=4, kind=4, sha256="F"*64) if present else None
            state = dict(present=present, modified=str(int(present)), values=dict.fromkeys(NAMES, value))
            samples = [dict(state=copy.deepcopy(state), stage=label, utc=str(i).zfill(3))
                       for i, label in enumerate(stages)]
            self.assertEqual(check_zone(samples), len(stages))
            with self.assertRaises(ValueError):
                check_zone(samples[:-1])
            for name in NAMES:
                bad = copy.deepcopy(samples)
                bad[4]["state"]["values"][name] = None if present else dict(length=4, kind=4, sha256="B"*64)
                with self.assertRaises(ValueError):
                    check_zone(bad)
            samples[6]["state"]["modified"] = "2"
            with self.assertRaises(ValueError):
                check_zone(samples)


if __name__ == "__main__":
    unittest.main()
