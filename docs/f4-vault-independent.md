# Open Vault independent corrective acceptance

**Open Vault Section retention — PASS** on `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e`. **W2 has a bounded-deviation proposal for owner decision. W6 completed one of two required four-hour runs. F4 remains BLOCKED.** This review changed audit drivers and documentation only.

## Subject and scope

Remote main was `08a4182de24df0bf46e21bf09e2decec8b00b8a2` and the audit branch was at evidence record `7d89310516cf0f79fab1b4b8607fa8929e182870` before independent testing. The candidate descends from the accepted persistent-STA change. The evidence record matches its production tree. The independently downloaded shipping ZIP had SHA-256 `9b1b2cfdd5f4423785d4f1ba10995828d1432c6ab0ff03ac6b6ae8ed1267ef67`. Its commit receipt named the candidate, and nxmd.exe hashed to `74793c81e808b9c5b210d3af247eb68dfac699d521558478671df0d4f3df023f`. The control executable came from commit `00c1a07bf666a1c7a60f827564259a11ec1e6a36` and hashed to `4729e49aea2b83dda1e7ed37cc4e0908ce7ef4ed8214249f3b5936cf9a6cc6a5`. [Shipping package](https://github.com/nxway/nxmd/actions/runs/46942505461/artifacts/15638193453) · [Control package](https://github.com/nxway/nxmd/actions/runs/46921412835/artifacts/15631120811)

The only production delta adds four lines in the pinned Windows backend. A single directory-only request sets the Recent Documents suppression flag. The only matching production caller is Open Vault. File-open retains its original mask, Save As has a separate implementation, and picker ownership and session writes are unchanged. The retained native two-owner receipt shows the expected Unicode file-open and Save As paths, folder cancellation and two balanced worker shutdowns. This is source review and earlier native evidence for those other picker modes. [Backend](https://github.com/nxway/nxmd/blob/9c473f5f63c2b1ca4a824c40fbd91e57a16d188e/vendor/gpui-pre-windows/src/platform.rs#L1615) · [Caller](https://github.com/nxway/nxmd/blob/9c473f5f63c2b1ca4a824c40fbd91e57a16d188e/src/ui.rs#L752) · [Two-owner control](https://github.com/nxway/nxmd/actions/runs/46942505454/artifacts/15640422465)

## Fresh shipping controls

Two disposable standard-account NTFS processes used the same field-verified gesture. Each returned the requested vault on all 42 confirmations (two warmup and 40 measured), kept the same tab, bytes and window at equivalent checkpoints, and reopened the retained session. Each cell below gives warmup followed by five checkpoints. Section counts cover independently enumerable anonymous 4 KiB SEC_COMMIT handles. Gross totals include every process handle.

| Package | Anonymous Sections | Common Controls directory handles | Gross median handles |
|---|---|---|---|
| Prior | 2, 10, 18, 26, 34, 42 | 10 throughout | 806, 806, 832, 846, 854, 850 |
| Corrected | 0 throughout | 10 throughout | 804, 804, 828, 828, 828, 811 |

Total enumerable Sections were 39, 48, 56, 64, 72, 80 on the prior package and 37, 38, 38, 38, 38, 38 on the candidate. A stable Windows file-backed mapping accounts for the first-block increment on the candidate. The one-per-confirmation pattern discriminates the two executables. [Prior raw census](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15645538748) · [Corrected raw census](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15647905414)

On freshly allocated, logged-in desktops, the prior package created two vault shortcuts. The saved binary shortcuts each contained the exact UTF-16 fixture path. The corrected package created zero. Both observers then detected an explicitly registered, unique file shortcut. Both shipping packages confirmed the native Unicode address on three selections, preserved the A/B portable recency ordering and deduplication through cancellation and revisiting B, and reopened the correct note bytes and session on two unseeded launches. [Prior shortcuts and events](https://github.com/nxway/nxmd/actions/runs/46955982395/artifacts/15644404525) · [Corrected history and events](https://github.com/nxway/nxmd/actions/runs/46955982395/artifacts/15646616380)

## Residual W2 assessment

The frozen +8 total-handle rule triggers investigation. A specific fixed pool needs an identified owner and a repeatable plateau before it qualifies for the plan's allowance. The assessment uses every gross process handle. Object censuses are instantaneous and can miss the names of protected handles. The comparison uses the final 60 sampled seconds of each matched-state pause, paired within the same PID. A census cannot be subtracted from a plateau median to make the gate pass. [Frozen rules](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md)

Recomputing the original raw CSV across five completed primary launches gives +14, +11, +47, +15 and +43. Corresponding final absolute medians clustered at 748–754 despite warm medians of 704–742. The earlier failed replicate 2 remains in the table. Both standard-account controls had a larger first-block step. The two instrumented standard-account controls reached 827–828 at block one and ended at 821–822. Memory in the seven uninstrumented completed primary/standard controls rose 0.77–2.35 MiB private, inside the 16 MiB minimum budget, with zero residual visible child windows. The two 100-cycle elevated controls reached 753 and 752 handles. For each, the median of pairwise gross-handle slopes over blocks 1–10 was zero handles per ten-cycle block. These observations explain why the warm-to-final delta alone is insufficient to identify a leak.

The two prior standard-account censuses show a repeated step in registry Keys (108→115→116), semaphores (33→39), named Common Controls directories (9→10) and the file-backed Windows cversions mapping (+1). Those groups stayed level after initialization over the observed blocks. Verified names included shell folder-view Bags/ComDlg and NetworkProvider registry keys. Event, thread and I/O-completion counts varied between samples. These are counts of handles to objects, not a byte estimate or proof of which subsystem owns every handle. No accumulating application editor, worker or dialog owner was demonstrated.
| Control | Warm and successive block medians, all process handles | End − warm |
|---|---|---:|
| [mixed-1](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15643227964) | 737 / 748 / 756 / 748 / 750 / 751 | +14 |
| [mixed-2](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15641087372) | 704 | Incomplete |
| [mixed-2 replay](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15643822707) | 742 / 750 / 753 / 747 / 751 / 753 | +11 |
| [mixed-3](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15643676527) | 704 / 745 / 753 / 747 / 750 / 751 | +47 |
| [mixed-4](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15644295918) | 739 / 748 / 755 / 756 / 750 / 754 | +15 |
| [mixed-5](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15643123518) | 705 / 758 / 756 / 755 / 756 / 748 | +43 |
| [standard NTFS-1](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15640614709) | 780 / 823 / 827 / 822 / 830 / 831 | +51 |
| [standard NTFS-2](https://github.com/nxway/nxmd/actions/runs/46945879267/artifacts/15642674746) | 783 / 827 / 825 / 826 / 826 / 827 | +44 |
| [standard-census-1](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15643746629) | 777 / 828 / 827 / 824 / 828 / 821 | +44 |
| [standard-census-2](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15644961189) | 782 / 827 / 829 / 830 / 825 / 822 | +40 |
| [admin-census-1](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15644462807) | 741 / 747 / 756 / 755 / 746 / 753 / 750 / 746 / 755 / 752 / 753 | +12 |
| [admin-census-2](https://github.com/nxway/nxmd/actions/runs/46947473686/artifacts/15644382652) | 745 / 746 / 756 / 755 / 753 / 756 / 747 / 756 / 748 / 756 / 752 | +7 |
| [acceptance-corrected-extended-standard](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15646354987) | 783 / 829 / 819 / 820 / 819 / 827 / 799 / 803 / 798 / 805 | +22 |

## New extended standard-account control and W6 decision

The single additional limited-token NTFS process completed nine of ten matched blocks. Gross median handles were 783 at warmup, then 829, 819, 820, 819, 827, 799, 803, 798 and 805. The median of all pairwise slopes after block one was −3.42 handles per ten-cycle block. Private commit was 44.03 MiB at warmup and 43.98 MiB at block nine. Each checkpoint had one visible window and identical note and draft hashes. The anonymous Sections stayed at zero. Named directories settled at ten, Keys at 116, semaphores at 39 and total Sections at 38. The graphics-resource count stayed at three. A separate observer on the same boot registered 16 distinct ETW providers and released them. Exactly one type index changed 42→58→42. That index in nxmd rose 240→257 after block one, then stayed at 257. This identifies the type of the 17-handle increment. Individual ETW provider identities and the owners of all semaphores and events remain unresolved. [Calibration, census and raw series](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15646354987)

During block ten the native picker address and visible vault both correctly identified the requested small vault. The final session still named the previous large vault when the 15-second persisted-switch watchdog expired. The screenshot shows the small vault's two notes and a session access-denied status. The pre-existing recovery journal still had its original SHA-256. No tenth matched plateau or unseeded restart was obtained in that run. This demonstrates the known P2 B08 failure mode in a standard-account workload without deliberate ACL denial. The source of this particular OS denial remains unknown. Earlier picker/focus timeouts retain their own receipts and unresolved causes. [Failure screenshot and session](https://github.com/nxway/nxmd/actions/runs/46956218210/artifacts/15646354987) · [Session persistence error path](https://github.com/nxway/nxmd/blob/9c473f5f63c2b1ca4a824c40fbd91e57a16d188e/src/ui.rs#L202)

**Diagnostic W6 prerequisites satisfied.** The independently accepted correction removed the per-confirmation Section pattern, and the earlier named-directory and graphics-resource patterns did not recur. Neither completed 100-cycle control nor the nine matched standard-account blocks show continuing progressive gross-handle growth. The session error imposes a real persistence limitation and invalidates the incomplete W2 endpoint. It establishes no loss of note or draft bytes and no new P0/P1. The owner-authorized exception permits both original four-hour soaks on the exact accepted package. W2 remains under investigation with the full +8 trigger. F4 remains incomplete.


## Diagnostic W6 measurements

The owner’s execution-order exception was recorded in roadmap revision 42 before either job started. Both runners checked the commit receipt and hash of the same shipping executable. Each ran the original four-hour driver with its eight 30-minute blocks, unchanged watchdogs, conflict checks and resource guards. External observers added checkpoint-only inventories. Preflight and final restart are outside the measured PID interval. The table includes every gross handle. Each checkpoint uses 12 five-second samples from the last minute. ETW counts use the independent same-boot type calibration. [Gate decision](https://github.com/nxway/nxmd/commit/db05619fb1d0b4d77ff53215636765864ba8ebcf) · [Diagnostic workflow](https://github.com/nxway/nxmd/actions/runs/46961398966)

### Standard account · all eight blocks

| Checkpoint | Gross handles | Threads / USER / GDI | Private / resident MiB | ETW / Keys / semaphores | Sections / qualifying 4 KiB | Portable bytes |
|---|---:|---|---:|---|---|---:|
| warm | 348.5 | 11 / 16 / 46 | 44.02 / 47.09 | 146 / 20 / 9 | 18 / 0 | 920 |
| block-1 | 743 | 11 / 30 / 72 | 56.86 / 16.33 | 255 / 112 / 39 | 29 / 0 | 920 |
| block-2 | 748 | 10 / 29 / 72 | 56.70 / 16.32 | 254 / 116 / 39 | 29 / 0 | 920 |
| block-3 | 752 | 11 / 30 / 72 | 56.94 / 16.35 | 254 / 116 / 39 | 29 / 0 | 920 |
| block-4 | 749 | 10 / 29 / 72 | 56.62 / 16.78 | 255 / 116 / 39 | 29 / 0 | 920 |
| block-5 | 752 | 11 / 30 / 72 | 56.53 / 16.34 | 254 / 116 / 39 | 29 / 0 | 920 |
| block-6 | 748 | 10 / 29 / 72 | 57.40 / 17.20 | 254 / 116 / 39 | 29 / 0 | 920 |
| block-7 | 750 | 11 / 30 / 72 | 57.22 / 16.57 | 254 / 116 / 39 | 29 / 0 | 920 |
| block-8 | 750 | 11 / 30 / 72 | 55.57 / 16.35 | 254 / 116 / 39 | 29 / 0 | 920 |

Private-commit slope after block one was -0.11 MiB/h against the 4 MiB/h budget. Block eight was -1.13 MiB relative to block two (limit 24.00 MiB). From warmup, gross handles changed by +401.5, threads by +0, USER by +14 and GDI by +26.

Elapsed measured period 14400.32 s, 2880 samples. Process CPU used 17.74% time-weighted mean, 0.94% median and 151.60% peak of one logical core. Peak private and resident memory were 119.57 MiB and 132.25 MiB.
 [Workflow evidence](https://github.com/nxway/nxmd/actions/runs/46961398966/artifacts/15669762846)

### Hosted account · interrupted in block two

| Checkpoint | Gross handles | Threads / USER / GDI | Private / resident MiB | ETW / Keys / semaphores | Sections / qualifying 4 KiB | Portable bytes |
|---|---:|---|---:|---|---|---:|
| warm | 350 | 12 / 18 / 46 | 44.00 / 47.06 | 146 / 19 / 9 | 18 / 0 | 870 |
| block-1 | 708 | 11 / 30 / 72 | 53.05 / 16.36 | 248 / 113 / 36 | 28 / 0 | 870 |

Elapsed measured period 3060.60 s, 613 samples. Process CPU used 18.42% time-weighted mean, 0.94% median and 126.70% peak of one logical core. Peak private and resident memory were 118.54 MiB and 131.18 MiB.
 [Workflow evidence](https://github.com/nxway/nxmd/actions/runs/46961398966/artifacts/15655032361)



### Correctness, ownership and data integrity

The standard-account NTFS soak ran 14,400.22 seconds on the driver’s monotonic clock in PID 840. Its event-to-event interval was 14,400.32 seconds. It recorded 463 edit/save/Undo/close cycles. The driver verified the native address on 240 selections including preflight. External and draft hashes survived the distinct generation-1 recovery slots in blocks two and six. Each conflict retired after restoring the intended bytes. The final fresh process reopened the ten original tabs, selected note and exact clipboard contents from the retained session.

All nine standard-account checkpoints had the same active note, all ten open-note hashes, one visible application window and zero pending drafts. The external observer verified the hashes of all 1,000 catalog notes, 12 PNGs and image note at each checkpoint. The four portable files totaled 920 bytes at every checkpoint and their timestamps and sizes stayed unchanged during each ten-minute idle interval. Idle CPU medians were 0.62–0.64% of a logical core. The longest sampler interval was 5.03 seconds in either launch. Every checkpoint had one named watcher thread and one handle to the current vault directory. Shared graphics-resource handles stayed at three. The shipping binary does not expose exact internal task queues, cache sizes, disposal timestamps or per-provider ETW owners. The thread, directory, journal and byte observations are proxies for that internal state. No lifetime budget is granted on an unmeasured counter.

The hosted PID 5940 completed block one and stopped 51.01 minutes into the measured period during block two. At the last switch, the native address edit and confirmation both matched the requested flat vault. The screenshot shows its notes and the status “Session: Access is denied. (os error 5).” The saved portable session still identified the images vault with its single open note. The window was responding. The external bytes and generation-1 durable draft had passed the block-two conflict checks. No host memory, disk or commit safety guard fired. There was no post-failure restart in this PID. This independently reproduces B08's stale session outcome. The error message does not distinguish temporary-file creation, write, flush or replacement, and does not identify a competing handle owner. [Hosted soak receipts](https://github.com/nxway/nxmd/actions/runs/46961398966/artifacts/15655032361)

At the two comparable checkpoints, the candidate held zero qualifying anonymous Sections and one visible window. The warm measurement followed the prescribed restart. That PID had yet to open a picker or load the image workload. Its first block changed gross handles from 350 to 708, ETW registration handles from 146 to 248, named Common Controls directory handles from two to ten, and Sections from 18 to 28. One picker worker appeared. Private commit rose from 44.00 to 53.05 MiB. This is a first-use step with only one measured post-use endpoint. It cannot establish a continuing slope or a plateau by itself. All ten active-note hashes and all 1,000 catalog and 12 image hashes matched at the completed checkpoint. The idle file-inventory controls recorded zero portable file modifications during the first two 10-minute idle periods.

USER and GDI counts rose 18→30 and 46→72 across the first-use interval. Both exceeded their +4 investigation thresholds. The full named-thread census contained one current-vault watcher, a replacement watcher TID following the vault switch and one picker worker. Only the current flat-vault directory was held at the two checkpoints. The raw counters cannot enumerate every GPUI task or prove a drained internal queue. The hosted memory-slope and block-eight budgets require more matched blocks than this process completed.


## Dispositions and owner decision

| Deviation | Attribution and observed bound | Severity and release impact |
|---|---|---|
| Gross W2 handles above +8 | Five primary endpoints were +11 to +47. Two standard-account endpoints were +44 and +51. The completed 100-cycle controls settled at +12 and +7. Same-boot calibration identified a 17-registration ETW step in the additional standard-account W2 run. The named shell keys, semaphore totals and Windows cache mapping leveled off. Some events, semaphore owners and individual providers remain unidentified. | **P2, proposed conditional disposition for the handle deviation only.** The repeated tests found no progressive picker ownership defect. No new production change is justified. |
| First-use W6 native-resource step | The restart created a new shipping PID before the warm baseline. On the completed run the first use of shell and media raised 348.5 gross handles to 743. Blocks one through eight stayed within 743–752, ending at 750 (+401.5 versus warm). ETW counts remained 254–255 after first use. USER stayed at 29–30 and GDI at 72, ending +14 and +26 against their +4 investigation thresholds. One picker worker appeared. Allocation stacks for all GUI objects are unavailable. | **P2, bounded in one four-hour observation.** The second process lacks enough completed checkpoints to establish a comparable bound. The measurements cover these runner builds and workloads only. |
| B08 and mandatory W6 completion | A session access-denied error accompanied a correct visible vault and a stale on-disk session in the extended W2 control and the hosted W6 run. The captured note and draft hashes matched and the window remained responsive. The receipts establish a persistence failure. They do not identify which filesystem operation returned access denied or which component caused it. | **B08 remains P2 and blocks completing this audit gate.** One of two required uninterrupted soaks completed. The hosted result supplies no block-eight comparison or four-hour slope. F4 and release progression remain on hold. |

**Decision requested.** Accept the observed W2 handle deviation conditionally for this exact candidate and Windows workload, with the +8 trigger and gross ledger retained. Reassess on a reproducible per-operation increment, a nonretiring picker or watcher, a growing object class after first use, or a Windows backend change. This decision would resolve only the handle investigation. Separately authorize a bounded diagnosis of B08 at session creation, flush and publication, including the timing of the external reader. Require exact vault/session equality and an unseeded restart before counting a new, uninterrupted hosted four-hour run. The failed receipt remains part of the release evidence. Until that mandatory result exists, withhold F4 acceptance and the release.

The historical recovery clipboard sentinel, picker/focus timeouts and selection/image-test anomalies retain their original receipts and unresolved causes. B01 and B02 retain their measured-debt dispositions. The implementation and accepted main are unchanged. [Earlier corrective evidence](f4-open-vault-recents.md) · [Resumed F4 audit ledger](f4-resumed-audit-results.md)
