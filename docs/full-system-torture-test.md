# nxmd full-system diagnostic report

**Disposition: validation completed with exceptions.** The accepted Sprint 4 executable preserved the modeled note bytes across the seeded editing, navigation, conflict and recovery workloads. B08, the known P2 session-publication defect, reproduced on this executable. A watcher publication can also make a historical image test's intermediate task assertion false while the image and caret end in the correct state. Two native lifecycle checkpoints remained incomplete.

**Practical capacity.** At 50,000 notes, Quick Open presented a matching filename in 102 ms median. A complete warm content scan took 22.4 s median. The tested process continued acknowledging window messages during scans. The 4 MiB mixed document supported repeated Find, offscreen reveal, editing and Undo. A separate 4 MiB plain-text control reached 620 MiB of private commit. Note count, directory count, document structure and the operation being performed all matter to the capacity estimate.

## Subject and method

Remote main was `eaeba7f25ab5582e90d122bec162a4e568f7a470`. The shipped integration artifact was built from `efaa766fbae47b00841156523f7420143d6d9f7f`. Git comparison showed exactly one changed file between them, ROADMAP.md. The Windows tests extracted the existing archive into disposable installations, checked the source stamp and hashed the actual executable. Linux tests called the production Rust APIs in disposable GPUI windows and temporary vaults. Source for both platforms is identifiable independently of the diagnostic driver.

| Package | Verified value |
|---|---|
| Windows integration run / artifact | 47986520110 / 16134982776 |
| Windows x64 artifact ZIP SHA-256 | `0725d0118db6490eab9b89bd9518830b3b5ea7052c6b123ded6942effe29a324` |
| nxmd.exe SHA-256 | `402585a5b00e46afa61d97ddf068dc336c6aab206c974dfa3dd58230a6aeac13` |

The Windows runners used build 26100, four logical processors, approximately 16 GiB RAM and runner image 20261129.326.1. Processor models varied by job, including AMD EPYC 9V74, 9V45 and 7763 and Intel Xeon Platinum 8573C. Each receipt identifies its runner. The Linux environment had three available CPUs, kernel 6.18.64 and rustc 1.99.1. Linux tests used the locked graph, debug/test optimization and separate build targets for the final cross-revision comparison. A prior shared-target build failed to compile after switching revisions. Its log is retained and excluded from product results. The first Windows driver incorrectly looked for a second ZIP inside the extracted artifact. It stopped before product launch. All subsequent drivers verified the outer archive. [Package](https://github.com/nxway/nxmd/actions/runs/47986520110/artifacts/16134982776) · [Initial packaging diagnostic](https://github.com/nxway/nxmd/actions/runs/48051413314)

## Workload ledger

| Workload | Attempts and outcomes | Independent observation |
|---|---|---|
| Seeded Linux GPUI workspace | 4 × 2,500 operations. 9,408 completed, 592 expected rejections, zero unverified | Every open tab checked after each step against independent source strings, disk bytes, dirty generations, active path and valid caret boundaries. Edit/Undo/Redo use separate per-note model stacks. |
| Seeded Linux filesystem churn | 512 attempts. 212 completed, 300 expected rejections, zero unverified | Every action checked the entire live file tree. 60 trashed originals retained their bytes. The live catalog converged to the 22 remaining paths. Includes collision, external overwrite and equal-byte replacement beneath a held file identity. |
| Packaged Windows mixed sequence | 96 attempted, 96 verified in one process, seed 20261208 | Typing through paste, prepend, Find, Quick Open, native Undo/Redo, copy and save. Each action required a fresh full-note clipboard publication. The final disk hash matched the external string model. |
| Native primary driver | 19 of 20 scenarios completed. The first IME setup failed | Separate verified scenarios covered tables, image import/view, dialogs, note move, clipboard, history, latest-result activation, Search query focus, recovery and vault scaling. |
| Focused Windows controls | Six of six completed | Configured Japanese IME, split NTFS permissions, eight repeated vault/window cycles, 48-cycle Find at two document sizes and a 6 MiB document. |
| Session, latency and large-input controls | Four of four completed | Writable versus denied session replacement, measured save/checkpoint/Undo/Redo and the 4 MiB formatted/plain pair. The denial control passed its assertion that the old session survives. |
| Live imports | All four size checkpoints completed in one PID | An open, initially empty Quick Open query acquired the new target after an atomic directory import. Confirmed the selected path, copied content and exact note hash. |
| Handle attribution and traversal | Both native traversal runs completed. Both three-cycle fan-out runs stopped before their final checkpoint | Four complete wide-to-flat matched returns, five populated-wide censuses. Original failed checkpoints and screenshots retained. |
| Existing locked Rust suites | 316 passed | 20 library, 69 workspace, 66 projection, 11 image, 10 storage and 140 editor tests. Six added opt-in tests and three pre-existing opt-ins are excluded from this total. |

The GPUI seeds were 20261208, 44071, 71237 and 90001. Each operation records its pre-action intent, result, source digest, active note and whole-operation duration. A composite history step switches notes, goes Back and goes Forward. A supersession step issues two owned jumps before compatible paint and checks Cancelled/Visible and the final byte offset. The state machine also exercises a deliberate equal-byte edit, an empty Undo/Redo stack, clipboard, panel focus and synchronous checkpointing. These are counts of modeled operations, not keystrokes or operating-system durability acknowledgments. The separate filesystem seed was 48920381. The replay runner also reproduced the first three steps of seed 44071 with the same intents, outcomes, document identities and source hashes. This driver check is excluded from the 10,000.

The historical keymaps, image work, Find cancellation and Vault Search stale-completion tests also ran in the locked suite. Packaged paired mouse and keyboard activations verified the latest result, query focus, copied matched text, active tab in the portable session and absence of a new draft. The mouse selection control handled Cyrillic CRLF text. Native table checks covered widths, RTL drag release and full-range Find reveal. The image control expanded a synthetic 1,500-image catalog and opened 12 images, including separate missing, ambiguous and corrupt-image cases. The native session and recovery controls used only test-owned files. [Primary Windows receipts](https://github.com/nxway/nxmd/actions/runs/48051611985) · [Focused Windows controls](https://github.com/nxway/nxmd/actions/runs/48052438165) · [Fault and latency receipts](https://github.com/nxway/nxmd/actions/runs/48053036503)

## Vault capacity

| Markdown notes | Linux catalog ready / full scan | Windows Quick Open p50 / p95 | Windows warm full search p50 / max | Live Windows import to matching row |
|---:|---:|---:|---:|---:|
| 100 | 21 / 19 ms | 85 / 102 ms | 135 / 167 ms | 333 ms |
| 1,000 | 36 / 147 ms | 84 / 114 ms | 550 / 750 ms | 473 ms |
| 10,000 | 231 / 1,464 ms | 85 / 102 ms | 4,584 / 4,831 ms | 883 ms |
| 50,000 | 1,208 / 6,797 ms | 102 / 138 ms | 22,425 / 27,426 ms | 2,499 ms |

The Linux fixture generator uses seed 20261208, 41 top-level groups and a distinct manifest of expected paths and hits. Every third note uses CRLF, every 53rd starts with BOM, every 317th includes the case-folded needle, and every 811th uses an extra long Unicode subpath. Linux used these seeded vaults with nested duplicate filenames, Unicode and long paths, formatted text, BOM, LF and CRLF, images, invalid media and tables. The scanner checked every note and the exact original UTF-8 start of every case-folded needle, against the independently generated manifest. At 50,000 notes it found all 158 hits across 6,781,954 Markdown bytes. Creating, renaming across directories and deleting a file became visible in 249, 270 and 243 ms at that size. These catalog/search timings are a single launch per size. Kernel file cache was available.

Windows Quick Open used two warmup cycles and 20 measured cycles per size. The native content-search fixture at 50,000 notes contained 9,625,733 Markdown bytes. Its first matching row appeared after 283 ms on the first scan, which finished in 21,985 ms. The warm distribution spans 18 scans with empty, dense and superseding queries. Dense queries counted 131,561 matches under the existing bounded presentation policy. The 13,191 message-pump probes during those searches had p99 4.19 ms and max 18.02 ms. The observer saw the cancelled worker reach idle in 157 ms. Cached Explorer expansion on the separate image fixture took 0.21 ms in a single measurement. Explorer click-to-paint and process-launch-to-catalog-ready were not independently timed at every tier on Windows.

The incremental column uses independently generated disjoint subtrees in one process. It times directory publication to the first selectable row for an already-entered query. At the final tier, exact session activation followed at 2,524 ms and copied source at 2,649 ms. The vault had grown and four targets had been opened. Those endpoints have different live ownership. [Live imports and fixture receipts](https://github.com/nxway/nxmd/actions/runs/48053580896)

## Editing, reveal and storage latency

Windows measurements include native input dispatch and polling or pixel observation. A save acknowledgment means the expected bytes became readable. A checkpoint acknowledgment requires the expected note and payload in a published draft. Neither measures physical-media latency in isolation. Medians use the middle sample or middle-pair average. The reducer reports nearest-rank p95 for n ≥ 20 and p99 for n ≥ 100. Samples within one launch are correlated.

| Windows action | n | p50 | p95 | Max |
|---|---:|---:|---:|---:|
| Type, select character and observe its clipboard publication | 24 | 127 ms | 145 ms | 221 ms |
| From input to observed matching draft, including clipboard check | 24 | 585 ms | 681 ms | 695 ms |
| Explicit save to observed expected bytes | 24 | 47 ms | 66 ms | 66 ms |
| Undo and copy full source | 24 | 198 ms | 237 ms | 270 ms |
| Redo and copy full source | 24 | 190 ms | 222 ms | 234 ms |
| Activate heading link to persisted path selection | 42 | 47 ms | 65 ms | 144 ms |
| Back to persisted path selection | 21 | 78 ms | 101 ms | 163 ms |
| Forward to persisted path selection | 21 | 72 ms | 102 ms | 103 ms |
| Find query to painted first match, 4 MiB | 48 | 249 ms | 305 ms | 360 ms |
| Find next to painted second match, 4 MiB | 48 | 111 ms | 139 ms | 147 ms |
| Three successive Find queries to painted final result, 4 MiB | 48 | 506 ms | 633 ms | 664 ms |

The navigation timer stops at persisted selection. The native test separately checked offscreen heading placement by copying `# Deep`. The separate 6 MiB mixed Find run recorded 12 queries with median 324 ms and maximum 547 ms. Editing with Find open reached the expected painted match in 308 ms at 4 MiB and 402 ms at 6 MiB, one observation each. On the short-note timing runner, startup through full-note copy took 2.74 s, including guard, profile setup and clipboard observation. Five small initial launches in the timing, denial and dense controls took 98–151 ms from the process launch timer to foreground window. These are different endpoints.

On the F4 4 MiB table-dense fixture and its equal-byte plain control, both processes settled for 120 seconds. Ctrl+Home, three single-character autosaves, three Undo restorations and full-source copy succeeded in each. Native autosave acknowledgments took 1.015–1.061 s including debounce. Of 2,079 formatted and 2,081 plain heartbeat samples, each series recorded two unsuccessful probes, including a 200 ms timeout around cold open. The tests completed without the historical 15 s starvation. Peak sampled private commit was 375 MiB formatted and 620 MiB plain. The final pre-exit samples were 157 and 151 MiB respectively. They do not measure post-exit leakage.

The Linux reducer also reports p99 for adequately sampled GPUI operations. Examples are 50.7 ms for 592 composite history steps and 24.1 ms for 637 superseding jump pairs. Those timings include test-window updates and oracle checks. They cannot establish Windows presentation latency.

## Resource ownership

![Native handle, memory, GUI object and Find checkpoints](evidence/full-system-torture/lifetimes.png)

A native process returned to the original vault, tab and note bytes with no pending drafts after each of eight two-vault/minimize/restore cycles. Handles were 371 warm, then 771, 778, 780, 788, 796, 798, 799 and 798, settling to 782 after 25 seconds. From cycle one to idle, type censuses showed File 62 → 62, graphics shared resources 3 → 3, Section 29 → 29, ETW registrations 249 → 249, Event 146 → 151, Key 111 → 115 and Thread handles 26 → 31. Process threads ranged from 25 at cycle one to 20 after idle. USER/GDI were 18/46 warm, 44/72 after first use and 43/72 at idle. Private commit was 37.4 MiB warm and 44.2 MiB at idle. Gross handle counts and the separately sampled type census can differ by a few objects.

The frozen F4 +8 handle and +4 USER/GDI investigation triggers still apply. The 12-cycle 4 MiB Find process grew from 372 to 381 handles. A fresh 48-cycle process ranged from 369 to 380 at matched checkpoints and ended at 377 after idle. The 100 KiB control went from 369 to 374 after idle. These endpoints include reversals and leave individual ownership unresolved. They do not explain the historical +8 observation. The short active 50,000-note search series recorded CPU median 263%, time-weighted mean 254% and peak 302% of one logical core. Repeated vault/window activity recorded 6%, 24% and 268% respectively. One-second samples, interval widths, CPU calculations and per-process memory and I/O counts are in the machine-readable ledger.

The live expansion process reached 1,587 handles as the vault grew. A separate control kept note size small and varied the count of watched directories. Every populated wide census identified all 256 test directories by name. All four completed flat returns across two launches had zero handles naming those directories. This provides attribution for directory-dependent ownership. It cannot attribute every handle in the 50,000-note process. Neither fan-out launch reached its final 25-second idle checkpoint. [First fan-out and traversal](https://github.com/nxway/nxmd/actions/runs/48054201850) · [Paint-qualified control](https://github.com/nxway/nxmd/actions/runs/48054620806) · [Accepted Foundation monitoring conditions](f4-hosted-completion.md)

## Prioritized finding register

| Priority and affected contract | Reproduction and evidence | Disposition |
|---|---|---|
| **P2 · B08 · session persistence** | In a disposable two-tab session, hold session.json open for reading without delete sharing, close the active tab, release the handle and restart without reseeding. The old session survived the quiet interval and restart, 1/1 forced-denial run. The writable control restored the new state, 1/1. Both preserved the independent note, draft and lease manifest. The same defect was previously confirmed on F4. | Keep B08 open. Its accepted follow-up is to retain the latest unpublished session, safely retry where justified and provide an explicit orderly-close decision if persistence remains unavailable. |
| **P3 · test reliability · pending-image observation** | Between painting the image request and polling it, publish a new image catalog revision through the real watcher. With that barrier the first poll had no pending task. With stable catalog state it had a pending task. Both decoded the image at 90 × 180, revealed the requested CJK caret and preserved source and generation. Each paired control passed on accepted main and on pre-S4.5 main `3186f7d2` using separately rebuilt project crates. The original, unchanged assertion passed six focused main launches. | The intermediate task-presence predicate depends on scheduling. Future test maintenance can gate that assertion on the catalog revision it intends to sample, while retaining decode, caret, bounds and source assertions. The historical Windows failure lacks a matching trace. Its cause remains open. |

**Two unresolved native observations.** On the first fan-out launch, the third return to the flat vault persisted the correct empty session but a subsequent single coordinate click did not open the target row within 15 s. The failure frame shows the row and an empty editor. Its state at click delivery was unobserved. In the next launch the driver waited for painted row ink before each click. On the third outbound switch, the window visibly installed the wide vault while the recorded session still named the flat vault and its tab at the 15 s deadline. The screenshot and copied session corroborate the discrepancy. Its filesystem operation and competing handle were not captured. The symptom matches B08. The cause of this unforced occurrence remains unknown. Preserve both failed checkpoints and their incomplete final census. The separate eight-cycle run completed. [Historical B08 diagnosis](f4-b08-diagnosis.md)

**Native input and paint.** The initial English-only Windows runner committed literal `ka` and a line break. Its Japanese IME assertion failed. After activating the Japanese input profile for the test account, the exact executable passed provisional-byte exclusion, cancellation, single commit, Undo, focus handling and recovery. The initial result remains in the evidence. The original 850 px QA table-border control passed on this campaign's packaged run, with screenshots after each scroll. The eight restore probes detected no fully white 16-point sample in the first observed frame (25–55 ms). Sub-frame flashes, physical display behavior and the reason for the earlier white frame remain unresolved.

## Durability boundaries and coverage limits

The Linux fault parent killed seven actual child processes using the production vault and recovery-slot implementations. It synchronized at first published checkpoint, before the next checkpoint, observed checkpoint staging, second published checkpoint, observed save staging, acknowledged save and acknowledged retirement. The two staging files were observed at zero length. Recovery held generation 1 before publication of generation 2 and generation 2 after its acknowledgment. Before save, the BOM/CRLF original survived. After save, the new bytes survived. After retirement, no draft was discoverable. Raw receipts include both hashes. A stage-file observation cannot identify the exact kernel instruction at termination.

The packaged Windows recovery scenario separately exercised conflicted close/exit vetoes, three forced process terminations, two checkpoint generations, fresh review windows and save to a separate file with the external original preserved. The NTFS split-permission test refused editable startup when it could write a file but could not create a child recovery directory, then checked saving, recovery and two clean starts with access restored. Named-junction and held-handle controls cover different identity boundaries. No campaign assertion promises durability for input preceding a completed checkpoint.

These measurements cover local synthetic files on hosted machines. Cold physical disks, power loss during a Windows kernel replacement, filesystems on network shares, physical Japanese keyboards, physical presentation timing, GPU residency, and indefinite resource bounds remain unmeasured. The randomized workspace model and native matrix cover complementary routes; they do not generate every possible feature combination. Ordinary native navigation, search and retention numbers have fewer launches than a new F4 acceptance would require. The existing conditional F4 decision, B01/B02/B08/B09 and other backlog items retain their dispositions. No product implementation or release decision is part of this campaign.

## Replay and evidence

The Linux runner creates a new receipt directory and each test creates private fixtures. Use a fresh build target for each source revision. To replay a mixed failure prefix, supply the journal seed and end at the last attempted step. The workload is deterministic in its input sequence. OS scheduling and observation time remain variable.

```sh
python3 scripts/diagnostics/run_local.py /tmp/nxmd-torture-new --offline
python3 scripts/diagnostics/run_local.py /tmp/nxmd-prefix --only mix --seed 44071 --steps 200
python3 scripts/diagnostics/fixtures.py /tmp/nxmd-vault-new /tmp/nxmd-manifest-new.json --count 50000
python3 scripts/diagnostics/reduce.py extracted-receipts summary.json
python3 scripts/diagnostics/graphs.py extracted-receipts lifetimes.png
```

For native replay, use a disposable interactive Windows account with PowerShell 7 and the pinned portable ZIP. The five full-system workflows under `.github/workflows/` give the exact launch commands, fixture arguments, timeouts and IME setup for each lane. A Linux replay needs the repository's Rust and GPUI test build prerequisites and Python 3. Generating the graph also requires Matplotlib.

The diagnostic branch's Windows workflows pin the source artifact and executable hash before native launch. Their job logs identify each driver commit. The evidence bundle includes raw native screenshots, action logs, per-process CSVs, Linux journals, failed attempts, workflow metadata, summary and replay sources. The repository retains the compact result ledger, the Linux receipts and the lifecycle graph. [Machine-readable ledger](evidence/full-system-torture/summary.json) · [Raw Linux receipts](evidence/full-system-torture/local-receipts.zip) · [Defect and observation register](evidence/full-system-torture/findings.json)
