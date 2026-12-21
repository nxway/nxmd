# H01/H02 · Indexed footprint evidence

21 December 2026 UTC · [Integrated product and earlier tests](../../h01-h02.md#integrated-package) · [Measurements and hashes](recordings.json)

## Historical results and their limits

The previous stop path requested termination after the actor finished, without observing backing-file progress through shutdown. The qualification predicate could pass on a short but internally consistent index. The shipping filter also lacked a lifetime check. The export faithfully represented the indexed prefix. The precise internal reason Procmon omitted later records remains unknown.

| Recording | Indexed PML and CSV | Actor | Last indexed event before OS exit | Later actor headers outside index |
|---|---:|---:|---:|---:|
| [Candidate product](https://github.com/nxway/nxmd/actions/runs/50627279635/artifacts/17367116310) | 143,296 | 4248 | 26.7675 ms | 133 |
| [Main qualification, first attempt](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17368440903) | 52,876 | 2784 | 657.0963 ms | 21,663 |
| [Main qualification, continuation](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17371345248) | 48,809 | 2228 | 105.3493 ms | 7,312 |
| [Main product, continuation](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17371300407) | 152,377 | 4388 | 87.1738 ms | 547 |

- [Attempt 1](https://github.com/nxway/nxmd/actions/runs/50630096172/attempts/1) remains failed. The four missing canaries and exit occurred in the unindexed tail. No measured NXMD launch. [Original independent hold](integrated.md).
- [Attempt 2](https://github.com/nxway/nxmd/actions/runs/50630096172/attempts/2) ran only [footprint](https://github.com/nxway/nxmd/actions/runs/50630096172/job/156251073451) and [aggregation](https://github.com/nxway/nxmd/actions/runs/50630096172/job/156251493895) again. Both automated jobs passed. The writer had 2/2/2 file witnesses and one registry witness. Independent verification still held closure. The product index missed the final session publication and shutdown. [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/50638279312) authenticated the same release run, SHA and ZIP and passed. [Dialog receipt](https://github.com/nxway/nxmd/actions/runs/50638279312/artifacts/17371032725). The [incidental push](https://github.com/nxway/nxmd/actions/runs/50638245223) was cancelled during checkout.
- Both [candidate originals](https://github.com/nxway/nxmd/actions/runs/50627279635/artifacts/17366144368) and integrated originals were rechecked privately. The full indexed product exports and filtered subsets had zero successful RegSetValue events. Each supplemental kernel trace had three. All six followed the corresponding index cutoff. The raw tails contain two Notifications values and one BAM value per process, matching ETW value suffix and byte length. Candidate lengths were 1,854 / 1,862 / 24, integrated 1,834 / 1,842 / 24. BAM followed Process Exit by four and nine sequence numbers respectively. Empty ETW KeyName fields alone cannot establish destinations. Unindexed data remains diagnostic only.
- The candidate qualification did contain exit. It lacked the new controller witnesses. The candidate's historical automated decision and functional evidence stand, with end-to-end shutdown attribution **incomplete**. No product violation or retrospective exception follows from the missing tail.

## Corrected observer

[Reviewed change](https://github.com/nxway/nxmd/compare/1e7dffaea4348ebccb3d39fc0ff948eac7c33416...752b6d552aa5168d9bc6b3ad047996d7ee6949f5) · [Protocol](../../../scripts/footprint/README.md#completion-contract) · [Validation-only driver](https://github.com/nxway/nxmd/commit/4481a5ee5f92c7ef456176b2c2c577f27c984363)

Both paths use observed readiness and post-exit progress from the [Explorer implementation](https://github.com/nxway/nxmd/tree/dd1aaaa36cf5644c5619e5bd3174d1ef81c9015b/observation). Qualification drains the four canaries before its final witness because cleanup can continue after exit. The closed verifier checks both indexed lifetimes, requires successful controller writes in order and includes later activity for the same PID. It rejects evidence gaps even when the ordinary payload checks pass. Seven offline tests cover valid captures and corruption, including cross-domain physical reordering, matched truncation, missing drain, wrong dates and late actor data. Five historical recordings were rejected for their specific missing evidence. The existing destination policy, tool pin, CMS recipient, workflows and package verifier are unchanged.

## One corrected acquisition

[Run 50763260565](https://github.com/nxway/nxmd/actions/runs/50763260565/job/156647621663) · [PID receipts](https://github.com/nxway/nxmd/actions/runs/50763260565/artifacts/17421107201) · [Encrypted originals](https://github.com/nxway/nxmd/actions/runs/50763260565/artifacts/17421042492)

The single job checked out the driver, verified its observer parent and authenticated [17368107514](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17368107514) independently. No rebuild or repeated functional tests. Recipient validity and local custody were checked before acquisition. The runner verified Microsoft-signed Procmon 4.13. The downloaded archives matched Actions digests. Both decrypted recordings passed CRC checks and private in-memory rescoring. GitHub lists 20 January 2027 expiry. Restricted encrypted copies were retained. Renew the public recipient with verified custody before any capture after 24 December 2026 09:47:27 UTC.

| Indexed evidence, 1-based | Qualification | Integrated product |
|---|---:|---:|
| PID | 9924 | 10148 |
| Matched PML / CSV rows | 63,945 | 191,433 |
| Ready controller write | 1,773 | 3,126 |
| Process Start | 3,368 | 70,934 |
| Process Exit | 60,174 | 179,343 |
| Actor rows after exit | 166 | 22 |
| Separate canary drain | 61,131 | n/a |
| Final controller write | 62,486 | 182,707 |
| Suspect unindexed actor headers | 0 | 0 |

All three file canaries had two successful writes each and the exact registry canary had one. The shipping fixture autosaved `controlled` to `controlledx` and verified its exact eleven bytes after normal exit. Session publication is indexed at row 178,656. Two Notifications writes of 1,850 and 1,858 bytes precede exit. BAM wrote 24 bytes at 179,347. The last actor event was 179,380. All three registry sets match the supplementary ETW receipt, including multiplicity.

The unchanged default filter selected 138 rows and five further rename endpoints. Of 143 classifications, 48 were portable, 32 vault, 24 NTFS metadata, three handle tags, three Windows registry activity and 33 unsuccessful. Successful payload writes included 18 portable and 22 vault. No unknowns. A separate wider readback checked ten disposition operations, two filesystem controls and two additional rename operations with both endpoints. All 16 additional endpoints stayed inside the portable or fixture vault trees. The two replacement legs at 176,634 and 176,732 displaced Trace.md and published its replacement. This check grants no general extended attribution clearance.

This evidence covers the default disposable workload on the exact integrated executable. Any missing mandatory proof still fails closed. Earlier exceptions, other builds, unrelated platform observations and VIEWPORT-VAL-02 retain their own dispositions.
