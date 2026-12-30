# Sprint 7 · Individual files and in-note Replace

30 December 2026 · [Development guide](everyday.md) · [Approved scope](s7-plan.md) · [Independent acceptance](s7-independent.md)

## Candidate

- [Change from the accepted main baseline](https://github.com/nxway/nxmd/compare/487c95790f8ea3c72ed75345b2684c715e2dc2d8...7d031b25f3900cd0e4660112152693159cff0a63) · [Windows run 52649301326](https://github.com/nxway/nxmd/actions/runs/52649301326) · [Windows x64 ZIP 18199087147](https://github.com/nxway/nxmd/actions/runs/52649301326/artifacts/18199087147)
- Source `7d031b25f3900cd0e4660112152693159cff0a63`
- Archive SHA-256 `fa819a9245b0ce0355043f571eed5eb6434e091041721359526b44c99857ced7`
- `nxmd.exe` SHA-256 `06c02cecbc8a281c6e21baa99a5e886f37740fb737483ecf73ffb0661237a481`

The five locked Linux suites passed 537 tests, comprising 102 without default features, 165 navigation/GPUI, 180 editor, 22 binary and 68 projection. Four measurement cases remain outside ordinary suite execution. The Windows matrix exercises Find at 10, 100, 1,024 and 4,096 KiB and Vault Search at 250, 1,000 and 10,000 notes. The separate decoration comparison is outside this push's applicability rule.

Windows editor, storage and workspace tests, build, general functionality and aggregate passed. The [functional receipts](https://github.com/nxway/nxmd/actions/runs/52649301326/artifacts/18200380766) include portable recovery, split permissions, tables, Quick Open, local links, fragment redirects, native window fixtures, multiline selection, LF/CRLF and clipboard, process metrics against the historical benchmark and Japanese IME. The historical benchmark is distinct from the 0.5 comparison below.

The [independent Windows run](https://github.com/nxway/nxmd/actions/runs/52651138234) used [driver c2c9c54](https://github.com/nxway/nxmd/commit/c2c9c54f863353329c6a8d1784b44a3385e9e9c7). [Editing](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18198658102) and [safety](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18199268444) passed 15 scenarios including actual Japanese input, focus after both corrected mouse actions, copy, conflict, interrupted publication and restart. Windows file arguments exercise the path an Open With launch delivers. No system association was registered.

[Standalone dialogs 52652756899](https://github.com/nxway/nxmd/actions/runs/52652756899) passed on this exact archived build after aggregate success. [Receipt 18200391554](https://github.com/nxway/nxmd/actions/runs/52652756899/artifacts/18200391554) identifies the same source, test commit and original release run. The nine release consumers, supplemental trace and dialogs returned 11 matching source, archive and executable identifications. The independent controls also verified their input separately.

## Portable footprint

The new public recipient is pinned through 28 February 2027 at 00:09:20 UTC. Local custody checks included both generations and historical archive 17640198434. Only public material entered Git and CI. The private evidence review rechecked the encrypted originals, indexed process lifecycle, post-exit terminal markers, complete PML/CSV counts, scoped destinations, registry reconciliation and exact saved bytes.

| Candidate workload | Encrypted / receipt IDs | Qualification rows | Product rows | Exit → terminal | Classified rows | Indexed / ETW value sets |
|---|---|---:|---:|---:|---:|---:|
| [Default](https://github.com/nxway/nxmd/actions/runs/52649301326) | 18198568753 / 18199652509 | 60,464 | 146,846 | 142,330 → 145,831 | 137 | 3 / 3 |
| [Single file](https://github.com/nxway/nxmd/actions/runs/52651458438) | 18198902667 / 18198992714 | 63,105 | 165,611 | 156,713 → 160,464 | 128 | 3 / 3 |

Both recordings had zero unindexed actor headers or unclassified writes. The [supplemental driver](https://github.com/nxway/nxmd/commit/5b23827cc20db8b898d64febeeb2dc2d5d0c57cf) prepared a published checkpoint and forced exit **before** tracing. The recorded launch read the draft, saved `controlledx` over `controlled` through checked staging and exited. It neither indexed the 10,000 sibling files nor accessed unexpected payloads. Scope includes adjacent staging and the portable profile. These observations apply to the measured paths. Neither driver belongs to the product tree.

## Matched Windows observations

[Performance receipt 18199861514](https://github.com/nxway/nxmd/actions/runs/52651138234/artifacts/18199861514) used Windows 10.0.26100, hosted image 20261213.340.1, 1024 × 720, with two launches per condition in ABBA order. Baseline is [0.5 Beta](beta/publication.md). Shared-workflow actions exclude two warmups per launch. Timings include automation, clipboard checks or presentation polling where applicable. These are small-sample medians. A composite copy check cannot isolate keystroke or render latency.

| Metric | 0.5 Beta | Candidate | File with 10 siblings | File with 10,000 siblings |
|---|---:|---:|---:|---:|
| Window handle observed, ms | 172.29 | 184.70 | 172.08 | 186.49 |
| Startup through verified copy, ms | 1,825.49 | 1,648.92 | 1,636.36 | 1,616.84 |
| Private commit, MiB | 35.05 | 34.53 | 35.49 | 35.47 |
| CPU ms over 10 s idle | 85.94 | 54.69 | 62.50 | 39.06 |
| Type, select and verify copy, ms (16) | 224.50 | 225.11 | — | — |
| Find to visible ink, ms (16) | 83.90 | 84.72 | — | — |

The window appeared about 12 ms later on the shared candidate fixture. Verified-copy medians moved in the opposite direction. These observations cannot establish a general startup change. The two editing medians differed by under 1 ms. The two file fixtures had similar private commit and verified-copy times. The independent directory-access check is essential to the conclusion about sibling reads.

See [independent lifecycle measurements](s7-independent.md#resource-comparison) for the 50 closes, 90-second wait, object census and monitoring limits.

## Integrated build

**Sprint 7 CLOSED.** [Independent post-integration PASS](s7-independent.md#independent-post-integration-confirmation) on 30 December 2026.

The independent reviewer merged [deb03e4](https://github.com/nxway/nxmd/commit/deb03e437908a3c5ab09241a66b2f7a12f790a11) into `487c95790f8ea3c72ed75345b2684c715e2dc2d8`. The [result](https://github.com/nxway/nxmd/commit/93639a2ea93529956c9f9c23b691bc33bef548bf) has the reviewed tree `fe7fa85cff36bad18e07401cb760b47e1bf96aa4`. The seven changes after `7d031b2` were documentation only. Source, dependencies, tests, observer and workflows are identical. The driver branches stayed separate.

- Integrated source `93639a2ea93529956c9f9c23b691bc33bef548bf` · [Windows run 52653458239](https://github.com/nxway/nxmd/actions/runs/52653458239) · [Unsigned x64 development ZIP 18200631896](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18200631896)
- ZIP, 7,748,603 bytes · SHA-256 `93845e590eb6f23bdb5512cd729837697c5174663449775b18a5eb876f5abe64`
- `nxmd.exe`, 19,676,672 bytes · SHA-256 `bf8fc5a2619246d232821e3d1a3e5fa8691165e568a3a3b72d26233410a3768a`

The fresh package kept the 18-member inventory and 0.5 Beta label. It has a new source stamp, manifest, executable, PE headers, checksums and commit-specific Markdown. The portable document includes the new guide. Independent binary comparison located all 23 changed EXE bytes in the COFF and debug timestamps and the CodeView identifier. The executable code and resources were byte-identical. Each package passed its own identity checks.

### Fresh checks

| Area | Integrated result |
|---|---|
| Locked suites | Linux 537 passed again. [Windows build](https://github.com/nxway/nxmd/actions/runs/52653458239/job/162944091120) and [editor tests](https://github.com/nxway/nxmd/actions/runs/52653458239/job/162944091584) passed the same 546 ordinary tests as the candidate (109 storage and system, 26 binary, 68 projection, 180 editor, 163 navigation). Both Windows builds additionally executed the catalog and Find benchmarks. |
| [Independent Windows retest](https://github.com/nxway/nxmd/actions/runs/52654838172) | [Editing](https://github.com/nxway/nxmd/actions/runs/52654838172/artifacts/18200178776) and [safety](https://github.com/nxway/nxmd/actions/runs/52654838172/artifacts/18201016481) passed all 15 scenarios including actual Japanese input, focus after refused copies and Inspect disk, handoff and crash recovery. [Driver 37ce209](https://github.com/nxway/nxmd/commit/37ce20955b0b62d8129fdd1f740ae88b9cb30e9e). Paired timings and 50 cycles remain measurements of the accepted candidate. |
| [Default footprint](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18201745318) | PASS. Encrypted original 18199574371. Qualification and product indexed PML/CSV counts agreed at 63,441 and 190,016. Exit 170,089 preceded terminal 174,961. All 135 scoped rows classified. Two registry sets matched ETW. |
| [Single-file footprint](https://github.com/nxway/nxmd/actions/runs/52655088608) | PASS. Encrypted original 18201785988, receipt 18201875679. Qualification and product counts agreed at 62,176 and 165,221. Exit 153,655 preceded terminal 157,475. All 130 rows classified. Three registry sets matched ETW. Verified the draft read, checked publication and exact saved bytes without sibling access or enumeration. |
| [Windows functionality](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18199809573) | PASS. Native launch, permission and recovery controls, responsive tables, Quick Open, links and junctions, window fixtures, selection and clipboard, process comparison and Japanese IME. All four Find sizes and three Vault Search sizes passed. The optional decoration comparison remained outside push applicability. Aggregate passed on the first attempt. |
| [Standalone dialogs 52656493116](https://github.com/nxway/nxmd/actions/runs/52656493116/artifacts/18202670397) | PASS after the aggregate, under the same build SHA. Eleven matching package pins across the nine release consumers, supplemental trace and dialogs. |

The two integrated recordings have complete process coverage and zero unindexed actor headers. Their `controlled` → `controlledx` result is byte-exact. No previous footprint exception applies. The integrated ZIP is an unsigned development artifact. No tag or public release changed.

## Earlier attempts and corrections

Work on the [approved scope](s7-plan.md) began on [487c957](https://github.com/nxway/nxmd/commit/487c95790f8ea3c72ed75345b2684c715e2dc2d8). See [certificate custody](repository.md) for the public recipient renewal. Encryption protects diagnostic traces. It does not sign the app.

- [a6807aa](https://github.com/nxway/nxmd/commit/a6807aae63dbea33563d52977628777d374baaa4) failed two local assertions. The extra button narrowed the tab strip by 28 px without changing the overflow calculation. The action moved to the path row. At 125% scale, intersection arithmetic returned 326.39996 for a 326.4 px canvas, rejecting a fully visible 93.59999 px preview. Compare the four text edges directly. Keep the original assertion and negative clips of 0.01 px. [Windows run 52644827729](https://github.com/nxway/nxmd/actions/runs/52644827729) stopped before packaging. The aggregate failed closed.
- [3e9ea25](https://github.com/nxway/nxmd/commit/3e9ea256dcd97449b3edff14ce2260958969c6e2) passed 535 local tests, [release CI](https://github.com/nxway/nxmd/actions/runs/52645739117) and [standalone footprint](https://github.com/nxway/nxmd/actions/runs/52647772155). Archive 18196968328, SHA-256 `b5d070b4d865863dbc50a6452f178bbc8c8edb427675328cbd68c13a1256a792`, EXE `965c3f2ebf3a7a26feb9020f12b7d5710ed2d10df59312d41692286c6b070128`. The two indexed product captures had 186,657 and 184,930 events respectively. All 136 and 129 write records were classified. These receipts apply only to that build. The separate dialog gate was reserved for its successor.
- [Independent controls 52647870469](https://github.com/nxway/nxmd/actions/runs/52647870469) on that build **failed**. In Transfer, the existing destination was preserved, but after Esc the editor did not own Ctrl+A/C. The workspace took focus on mouse-down before the prompt saved the previous focus. A GPUI pointer test reproduced this and exercises refused, cancelled and successful actions. In Choice, sparse screen sampling called a two-line inspection window uniform. Independent full-image inspection of the original 998 × 671 PNG found 48 colors and 2,778 non-background pixels, with both expected lines legible. The aborted steps do not count as successful.
- [a463cfb](https://github.com/nxway/nxmd/commit/a463cfbf6facf88dd46231e1f40f8dfb304afd2e) passed the pointer test. An additional real GPUI click on Inspect disk at the measured size, followed by closing that window, reproduced the same focus loss. [Run 52648971543](https://github.com/nxway/nxmd/actions/runs/52648971543) was stopped before packaging and the aggregate failed closed. The next revision also suppresses the parent focus transfer on Inspect disk. No change to native dialog policy or save decisions.

The first performance receipt (18197929620) recorded 353 handles before the loop, 361 at cycles 30 and 40, 359 at 50 and 354 after another 90 seconds. This crossed the F4 investigation threshold twice. The type census found no resolved handle under the standalone parent. The net change included first-use File and Section handles, I/O completion objects and an unidentified class. GDI stayed at 52 and USER went from 19 to 22 then 21. Private commit rose from 35.24 to 41.04 MiB and remained at 40.98 MiB after 90 seconds. This does not establish a leak, full reclamation or day-long stability. Keep the [F4 rules and held investigations](backlog.md).

## Design boundaries

The file argument is a capability for one local document. The installation still owns its existing lock and v5 publisher. A single nonblocking local message pipe uses the existing workspace tick, authenticated executable, Windows user, session and integrity on both ends. Only a counted, absolute Markdown path can be forwarded. The listener revalidates the target. An unavailable or busy owner cannot authorize a second workspace. A timeout does not retry the operation.

Checked file operations reuse the vault's relative-file primitives without installing the parent as an application vault. Canonical and physical identity, protected names, plain parents, the installed replacement and source bytes are checked. Recovery v1 stores the containing directory and relative leaf to identify the original for manual review. This does not grant catalog access. The ordinary no-clobber, save-conflict, close-veto and lease rules apply. Hostile external writers can still race final checks. The tests do not establish power-loss durability.

The editor remains authoritative for literal matches. The replacement action checks active tab, editor, source and query versions, composition and a painted source preview. It reuses the normal edit transaction. Identical text advances without an edit. A query-containing replacement resumes after the inserted bytes. No persisted search state, session schema change, folder scan for a standalone file or automatic recent-file list.

Replace All and the heading picker were optional and stayed out of this build. No change to the physical-display requirement, VIEWPORT-VAL-02, PERF-03 or public release status. Any volunteer feedback exercise stays owner-led.
