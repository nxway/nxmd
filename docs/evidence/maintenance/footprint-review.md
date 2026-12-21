# H01 and H02 · Independent footprint completion review

**PASS · 21 December 2026 · Independent acceptance agent `completion_review`.** I reviewed the design before implementation, challenged the candidate before capture and independently reconstructed the Windows evidence. Observer [752b6d5](https://github.com/nxway/nxmd/commit/752b6d552aa5168d9bc6b3ad047996d7ee6949f5) is eligible for integration and H01/H02 closure after the final ancestry, diff and remote checks. No waiver. Keep the acquisition driver separate and every unrelated hold in force.

## Identity and prior gates

[Run 50763260565](https://github.com/nxway/nxmd/actions/runs/50763260565/job/156647621663) executed one acquisition on image `20261213.340.1`. Its validation-only [driver 4481a5e](https://github.com/nxway/nxmd/commit/4481a5ee5f92c7ef456176b2c2c577f27c984363) directly descends from the observer with identical scripts and CI helpers. I verified the [CMS originals](https://github.com/nxway/nxmd/actions/runs/50763260565/artifacts/17421042492) and [receipts](https://github.com/nxway/nxmd/actions/runs/50763260565/artifacts/17421107201) against Actions sizes and SHA-256, checked CRCs, recipient validity, private in-memory decryption, the pinned distribution and Microsoft signature receipt for Procmon 4.13.

I rechecked all 18 members of [artifact 17368107514](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17368107514), source `c002deb1a03f4d222c798b349e4846d4a01871cd`, stamp, manifest, x64 PE, checksum and traced identity. ZIP SHA-256 `7049db2be537ee6bec6e9243f65ed39f2469ab5ccbf0c10ba052c51703c6e3f5`. EXE SHA-256 `28860b37807d43c0139a75f136deaf53c65daeda9b0a2bc93193925083d01c42`.

[Attempt 1](https://github.com/nxway/nxmd/actions/runs/50630096172/attempts/1) remains failed before product launch. [Attempt 2](https://github.com/nxway/nxmd/actions/runs/50630096172/attempts/2) retained ten successful executions and passed aggregation. Decoration controls remained inapplicable. I verified [standalone dialogs](https://github.com/nxway/nxmd/actions/runs/50638279312/artifacts/17371032725) against that build, the 42-member archive, extraction identity and six-callback receipt. The separate cancelled branch push supplied no clearance.

The historical candidate and integrated exports 17367116310 and 17371300407 stop 26.7675 and 87.1738 ms before OS exit. Both have zero indexed registry sets against three successful ETW sets with empty key names. Diagnostic decoding matched three late unindexed sets per trace by value and size, including BAM after Process Exit. Neither short index earns completion credit. The reason for truncation remains unknown.

## Independent reconstruction

I replayed the verifier on both captures and separately checked every indexed PID and timestamp, offset bounds, main and network sequences, actor image and parent, start, clean exit, unique controller writes and live observations before stop. Independent PML decoding matched PID, operation, status and path for all 29,619 actor rows. The two backward physical offsets crossed sequence domains.

| Recording | Indexed PML / CSV | Ready | Start–Exit | Last actor | Drain | Terminal | Terminal after OS exit |
|---|---:|---:|---:|---:|---:|---:|---:|
| Writer 9924 | 63,945 | 1,773 | 3,368–60,174 | 60,466 | 61,131 | 62,486 | 210.0081 ms |
| NXMD 10148 | 191,433 | 3,126 | 70,934–179,343 | 179,380 | — | 182,707 | 79.9833 ms |

Qualification completed before product readiness. All three file canaries had the expected non-paging length and a paging write. The exact HKCU value was present. I confirmed the driver’s byte and registry readback assertions. The 3,516 and 537 sequential unindexed headers contained no actor events and supplied no positive evidence.

NXMD autosaved `controlled` → `controlledx` and exited cleanly with matching final bytes. The 11-byte write and flush at 175,926/175,933 staged the journal editor at 176,524. Rows 176,634 and 176,732 displaced and replaced Trace.md. The 227-byte profile write and flush at 178,281/178,282 preceded session publication at 178,656.

- I reproduced the default 138 rows and 143 endpoints. Successful payload counts were 18 portable, 22 vault and 24 NTFS metadata.
- My wider check reviewed CreateFile flags, ten additional dispositions, two extended renames including both endpoints and two mutating filesystem controls. All seven rename destinations matched raw records. The 152 rows yielded 159 endpoints under unchanged policy, comprising 55 portable, 41 vault, 24 NTFS, three handle tags, three Windows registry updates and 33 unsuccessful operations. Zero unclassified.
- Independent ETL decoding found 73 buffers with zero loss and matched all 4,856 file and 2,061 registry events by provider and ID. ETW corroborated 89 write lengths in order, seven rename destinations and ten dispositions. All three successful registry sets matched by name and size. Indexed paths establish Notifications at 179,218/179,224 (1,850/1,858 bytes) and BAM at 179,347 (24 bytes). The BAM write was one of 22 NXMD rows after Process Exit. Empty ETW key names grant no destination permission.

Seven committed tests passed. I rejected all five historical recordings, 27 independent synthetic corruptions and 14 additional recording or policy perturbations in memory. A valid interleaved network control passed. This verdict covers the exercised archived executable and default workload only. It grants no broader attribution, release authority or successor clearance.
