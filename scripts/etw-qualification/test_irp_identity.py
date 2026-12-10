"""A missing, ambiguous or out-of-lifetime witness must leave the write unresolved."""
import unittest
from irp_identity import WriteLifetimes

DEVICE = r'\Device\HarddiskVolume4'
NAME = DEVICE + r'\$LogFile'
START = (11, 'File', 16, 8, 9, dict(Irp=3, FileObject=4, FileKey=5, IOSize=4096,
                                     IOFlags=34, ByteOffset=128, IssuingThreadId=9))
PEER = (12, 'KF', 68, 8, 9, dict(IrpPtr=3, FileObject=4, FileKey=5, IoSize=4096,
                                  IoFlags=34, Offset=128, TTID=9))
NAME_M = (13, 'File', 10, 4, 17, dict(FileKey=5, FileName=NAME))
NAME_K = (14, 'KF', 32, None, None, dict(FileObject=5, FileName=NAME))
END = (15, 'File', 24, 8, 9, dict(Irp=3, Status=0, ExtraInformation=4096))
BASE = [START, PEER, NAME_M, NAME_K, END]


def altered(row, **fields):
    return (*row[:5], dict(row[5], **fields))


def resolve(rows):
    return WriteLifetimes(sorted(rows, key=lambda row: row[0]), DEVICE).resolve(11, 8, 9, START[5])


class RequestIdentity(unittest.TestCase):
    def test_complete_bracket_and_later_address_reuse(self):
        self.assertEqual(resolve(BASE), NAME.casefold())
        self.assertEqual(resolve(BASE + [(16, *START[1:])]), NAME.casefold())

    def test_missing_and_conflicting_evidence(self):
        bad = [[r for r in BASE if r != missing] for missing in BASE]
        bad.extend([
            [START, PEER, NAME_M, (16, *NAME_K[1:]), END],
            [START, PEER, NAME_M, altered(NAME_K, FileName=DEVICE+r'\$Mft'), END],
            [START, PEER, altered(NAME_M, FileName=DEVICE+r'\out'), altered(NAME_K, FileName=DEVICE+r'\out'), END],
            [START, altered(PEER, Offset=129), NAME_M, NAME_K, END],
            [START, PEER, NAME_M, NAME_K, altered(END, Status=5)],
            [START, PEER, NAME_M, NAME_K, altered(END, ExtraInformation=4095)],
            [START, PEER, NAME_M, NAME_K, (15, 'File', 24, 9, 8, END[5])],
            BASE + [(14, 'File', 14, 8, 9, {'FileObject':4})],
            BASE + [(14, 'File', 27, 8, 9, {'FileKey':5})],
            BASE + [(14, 'KF', 35, None, None, {'FileObject':5})],
            BASE + [(14, 'File', 16, 8, 9, dict(START[5], FileKey=7))],
            BASE + [(14, 'File', 10, 4, 11, dict(NAME_M[5]))],
            BASE + [(14, *PEER[1:])],
            BASE + [(10, *START[1:])],
            BASE + [(15, 'File', 11, 4, 9, {'FileKey':5})],
        ])
        for i, rows in enumerate(bad):
            with self.subTest(case=i):
                self.assertIsNone(resolve(rows))


if __name__ == '__main__':
    unittest.main()
