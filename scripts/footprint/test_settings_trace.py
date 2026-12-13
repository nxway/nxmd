import csv
import tempfile
import unittest
from pathlib import Path, PureWindowsPath as Win

import destinations
from settings_trace import observe


DATA, VAULT = Win("C:/portable/data"), Win("C:/vault")
NOTE = VAULT / "Trace.md"
JOURNAL = VAULT / ".nxmd-save-55bc0d8ce3cf22ea450fd56d9e5a61d42895b0357afe25c5ea42916ad59b3d6e"


def event(op, path, target=None):
    return dict(PID="17", Operation=op, Result="SUCCESS", Path=str(path),
                Detail="" if target is None else f"Flags: 0, FileName: {target}")


def rename(src, dst):
    return event("SetRenameInformationEx", src, dst)


def publish(folder, name, dst):
    tmp = folder / name
    return [event("WriteFile", tmp), event("FlushBuffersFile", tmp), rename(tmp, dst)]


class Witness(unittest.TestCase):
    def setUp(self):
        save = publish(DATA, ".tmp1", DATA / "settings.json")
        self.rows = [
            *publish(VAULT, ".tmp2", JOURNAL / "editor"),
            rename(NOTE, JOURNAL / "displaced"), rename(JOURNAL / "editor", NOTE),
            *save, *publish(VAULT, ".tmp3", VAULT / "explicit.json"),
            event("ReadFile", VAULT / "incoming.json"), *save,
        ]

    def assess(self, rows):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "events.csv"
            with path.open("w", newline="") as f:
                out = csv.DictWriter(f, fieldnames=rows[0].keys())
                out.writeheader()
                out.writerows(rows)
            return destinations.assess(path, DATA, VAULT)

    def test_nested_journal(self):
        self.assertTrue(observe(self.rows, DATA, VAULT, 17)["complete"])
        policy = self.assess(self.rows)
        self.assertFalse(policy["unclassified"])
        self.assertEqual(policy["payload_writes"], {"fixture vault": 2, "portable data": 2})

    def test_incomplete_or_wrong_chain(self):
        for i in range(len(self.rows)):
            self.assertFalse(observe(self.rows[:i] + self.rows[i+1:], DATA, VAULT, 17)["complete"])
        for bad in [rename(VAULT / ".tmp2", NOTE), rename(VAULT / "editor", NOTE),
                    event("WriteFile", VAULT / "incoming.json"), event("WriteFile", NOTE)]:
            self.assertFalse(observe(self.rows + [bad], DATA, VAULT, 17)["complete"])
        self.assertFalse(observe(self.rows, DATA, VAULT, 18)["complete"])

    def test_both_endpoints_and_original_rules(self):
        for name in ("SetRenameInformationFile", "SetRenameInformationEx", "SetLinkInformationEx",
                     "SetHardLinkInformationEx", "SetLinkInformationFile"):
            self.assertFalse(self.assess([event(name, NOTE, VAULT / "other")])["unclassified"])
            for other in ("C:/outside", "C:/vault/../escape", None, "relative"):
                self.assertTrue(self.assess([event(name, NOTE, other)])["unclassified"])
                self.assertTrue(self.assess([event(name, other, NOTE)])["unclassified"])
        for name, path in [("RegSetValue", "HKCU/Software/Vendor"),
                           ("WriteFile", "C:/other"), ("WriteFile", "/Device/NamedPipe/srvsvc")]:
            self.assertTrue(self.assess([event(name, path)])["unclassified"])


if __name__ == "__main__":
    unittest.main()
