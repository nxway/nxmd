# F4 runtime audit · consolidated recommendation

**CONDITIONAL PASS for owner review.** On the same production executable, two independent Windows processes completed the required eight uninterrupted half-hour blocks, restored the ten-tab workspace without reseeding and met both private-memory limits. The hosted run adds a second observation of the USER/GDI first-use increase. Gross handle counts exceeded the investigation threshold on both hosts. The hosted run ended 11 handles above its first block. The observations bound the measured interval only. The owner retains final F4 acceptance.

## Audit subject and evidence

- Shipping commit `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e`, nxmd.exe SHA-256 `74793c81e808b9c5b210d3af247eb68dfac699d521558478671df0d4f3df023f`. Both environment journals report this hash. Accepted main remains `08a4182de24df0bf46e21bf09e2decec8b00b8a2`. [Shipping Windows x64 package](https://github.com/nxway/nxmd/actions/runs/46942505461/artifacts/15638193453)
- Independent observer qualification ran on `1561e2aa4fa32613df9a4443c697cb6dea263fc2`. The roadmap recorded the PASS before starting the hosted run on audit driver `c1159ea3ee59f266796388ae9da28937b23ba5ef`. Only the audit runner, tests and documentation changed. [Qualification jobs](https://github.com/nxway/nxmd/actions/runs/47064652783) · [Hosted execution log](https://github.com/nxway/nxmd/actions/runs/47065195955/job/144110285137)
- The standard-account evidence comes from the previously accepted run. Its sibling hosted attempt stopped at 51 minutes with the visible vault and durable session in disagreement. Both original receipts remain available. The fresh hosted run used one new process for its entire four-hour interval. [Original attempts and dispositions](f4-vault-independent.md) · [B08 diagnosis and historical limits](f4-b08-diagnosis.md)

## Session observer qualification

Before the gesture the harness derives the expected vault, ordered recent history, ordered tabs, active index, sidebar width and visibility. At a rename of the intended destination it reads one complete published snapshot and closes it. Field presence and semantic equality are required. Legacy defaults apply only to the initial input. Table-driven Windows controls accepted the correct payload in 826 ms. Eight negative cases reached the unchanged 15 s deadline in 15.008–15.051 s. These included an unrelated rename while correct bytes already existed at the target, stale independent fields and missing published fields. [Executable qualification receipts](https://github.com/nxway/nxmd/actions/runs/47064652783/artifacts/15697808763)

Both hosted and standard accounts completed eight restore cycles, 16 verified vault switches and 88 row opens per account, followed by an unseeded ten-tab restart. All 32 switch intervals had zero PowerShell opens for reading the destination between confirmation and replacement. Each deliberately denied control recorded a failed publication, expired the deadline, reopened the stale second tab and preserved note, draft and lease bytes. Writable controls then succeeded. Preserve the earlier predicate false positives, picker and row-selection observations. [Hosted restoration](https://github.com/nxway/nxmd/actions/runs/47064652783/artifacts/15698639229) · [Standard restoration](https://github.com/nxway/nxmd/actions/runs/47064652783/artifacts/15698347904) · [Hosted denial](https://github.com/nxway/nxmd/actions/runs/47064652783/artifacts/15698567110) · [Standard denial](https://github.com/nxway/nxmd/actions/runs/47064652783/artifacts/15699371313)

## W0–W5 workload and budget ledger

The three-replicate short-suite measurements below are inherited from shipping `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250`. Subsequent production changes were in the native window teardown and picker backend. Their W2 lifetimes and W6 interactions have separate package-specific evidence. Diagnostic Rust counts, traced I/O and DXGI calls are labeled separately from ordinary production measurements. The original freeze is commit `7294c4b9a26c724764819fb044babde851d9dc84`. [Full measurement ledger, distributions and uncertainty controls](f4-resumed-audit-results.md) · [Frozen workload and budgets](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md)

| Workload | Evidence against the frozen criteria |
|---|---|
| W0 · startup and idle | Nine ten-minute cells across three launches, 601 samples each. Median CPU was 0% of one core against 1%. Time-weighted means ranged from 0.22% to 0.64%, peaks to 7.69%. The settled intervals recorded zero process writes. |
| W1 · catalogs, open tabs and input | All 250/1,000/10,000-note × 1/10/50/100-tab cells completed. Untraced 100-tab idle median met 3%. Across 1,200 ordinary acknowledgements, launch p95 was 184.7–279.5 ms against 400 ms. Maximum added p95 was 12.5 ms against 100 ms. Each independent large-document launch met its 1 s p95 threshold; two individual repeated-table operations exceeded 1 s. |
| W2 · document, window and vault lifetimes | The five completed primary launches on the reviewed candidate ended +14, +11, +47, +15 and +43 gross handles from warmup. The +8 investigation threshold remains active. All seven completed uninstrumented primary/standard controls rose 0.77–2.35 MiB private against a minimum 16 MiB allowance, with zero residual visible child windows. The owner conditionally accepted the measured handle deviation for this binary/workload. First use, incomplete individual ETW-provider/event/semaphore attribution and every historical interrupted trial remain on record. |
| W3 · Undo/Redo | Both 1 MiB × one editor and 256 KiB × four editors met the 384 MiB incremental private budget and the final-64-edit saturation gate. Equal-byte plain/formatted diagnostic controls retained 256 snapshots and 67,206,912 payload bytes each. A full 4 MiB history left an 18.4–22.4 MiB first-close private step; later third-minus-first warm closes ranged from −0.71 to +0.15 MiB in the repeat control. B01 remains measured byte-retention debt. |
| W4 · images, layout and resizing | Three launches at each of 0, 8 and 32 tables preserved copied source. p95 ranged from 192.0 to 220.5 ms; maximum added p95 was 13.8 ms. Same-fixture CPU stayed within 2×. The image series peaked at 126.8 MiB private and 151.3 MiB resident. Diagnostic controls covered decoded ownership and the 32 MiB logical cache limit. The hardware presentation and residency criteria remain unverified. |
| W5 · changes, recovery, queues and footprint | Five paired comparisons detected all 100 changes at each size within the 3 s ordinary and 5 s stress p95 gates. Durable drafts, unsafe-close vetoes, two-generation recovery, independent copies and exact original bytes passed. Diagnostic queue reconciliation took 228–231 ms, and forced watcher-construction failure converged in 5.006 s. Three broad captures each balanced 108 successful save-journal creations and retirements. Shell registry and OS activity are retained in the footprint report. B02 remains measurable periodic verification cost: 390.4–396.8 KiB/s for 100 × 8 KiB and 1,933.3–1,966.1 KiB/s for 4 × 1 MiB, within frozen read bounds. |

## Accepted corrections and open debt

- **F4-RS-01 and F4-IN-01 are closed.** Immutable table layout blocks removed the measured dense-document starvation. Independent 4 MiB distinct-table p95 was 339–426 ms. The Windows input correction preserved event order under the controlled two-loop backlog, including exact clipboard, generation, save, Undo and IME. [Independent corrective acceptance](https://github.com/nxway/nxmd/commit/bee779192b1b36c32b1cb2abe7ab97b8081b4541)
- **F4-LC-01 and the original F4-LC-02 are closed.** Releasing the registered OLE target eliminated the per-review graphics staircase. Persistent picker STAs held the Common Controls directory count at ten through 80 confirmations. The subsequent Open Vault option eliminated the one-per-selection 4 KiB Section pattern and preserved nxmd’s portable recent-vault history. [Window and renderer controls](f4-lifecycle-independent.md) · [Picker ownership](f4-lc02-independent.md) · [Section and handle measurements](f4-vault-independent.md)
- **B08 remains open at P2.** A failed session publication can show the new workspace yet restore the old one after restart. A status message reports the error. No automatic retry is scheduled. Denied controls preserved the note and recovery bytes. Track the latest unpublished session, a justified retry and an explicit close decision as follow-up. The owner-approved limitation applies to this audit. [B08 independent disposition](f4-b08-independent.md)
- **Coverage.** Hosted Hyper-V exposed a 1 Hz virtual display and no usable GPU residency signal. DXGI native Present API p95 of 0.191–0.276 ms does not establish 60 Hz scanout or physical interaction latency. Physical GPUs, other drivers and power loss remain unverified. Process-level counters cannot enumerate every internal task; separately instrumented controls cover specific workers and queues. The historical recovery clipboard sentinel, picker timeouts/focus, row-click failures, extra address character and the particular historical session-denying handles retain their original uncertainty. [Historical attempts and device limits](f4-resumed-audit-results.md) · [Session and picker receipts](f4-b08-diagnosis.md)


## W6 · two independent four-hour Windows processes

The hosted monotonic timer recorded 14,400.123 s and 480 edit cycles in PID 8516. The retained standard timer recorded 14,400.222 s and 463 edit cycles in PID 840. Both recorded 2,880 in-interval samples. The maximum intersample gap was 5.031 s or less across the complete raw series. Both safety and action journals completed without a watchdog or safety abort. The elapsed intervals below use UTC event boundaries. CPU is expressed as a percentage of one logical core. Peaks include active work. Checkpoint values are final-minute medians except for the individual object census and file inventory, which are point observations.

### Hosted account

| Plateau | Gross handles | Threads | USER | GDI | Private MiB | Working set MiB | ETW registration handles | Qualifying anonymous Sections | Portable bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| warm | 347 | 11 | 16 | 46 | 43.37 | 50.11 | 146 | 0 | 779 |
| block-1 | 706 | 10 | 29 | 72 | 51.74 | 16.45 | 249 | 0 | 779 |
| block-2 | 711 | 10 | 29 | 72 | 51.98 | 16.32 | 249 | 0 | 779 |
| block-3 | 711 | 10 | 29 | 72 | 53.64 | 16.26 | 249 | 0 | 779 |
| block-4 | 714 | 10 | 29 | 72 | 53.86 | 16.27 | 249 | 0 | 779 |
| block-5 | 716 | 11 | 30 | 72 | 51.38 | 16.32 | 249 | 0 | 779 |
| block-6 | 713 | 10 | 29 | 72 | 51.85 | 16.35 | 249 | 0 | 779 |
| block-7 | 716 | 11 | 30 | 72 | 52.61 | 16.31 | 249 | 0 | 779 |
| block-8 | 717 | 11 | 30 | 72 | 54.03 | 16.58 | 249 | 0 | 779 |

Measured event interval 14,400.39 s, 2,880 samples. CPU median 0.62%, time-weighted mean 16.47%, peak 111.20% of one logical core. Peaks were 105.52 MiB private, 130.83 MiB resident, 952 gross handles, 22 threads, 148 USER and 173 GDI.

After block one the median pairwise private slope was +0.25 MiB/hour (limit 4). Final private commit versus block two was +2.05 MiB (limit 24.00). From warm to final, gross handles changed by +370, threads by +0, USER by +14 and GDI by +26.

The measured PID was 8516. All eight blocks verified 1,000 catalog notes, 12 images, ten tabs, one window and zero pending user drafts. Blocks two and six checked external and recovery bytes and retired the corresponding slots. The journal includes final unseeded restart. Idle metadata changes across available phase pairs: none.

[Raw process counters, native census and action journal](https://github.com/nxway/nxmd/actions/runs/47065195955/artifacts/15716834657)

### Standard account

| Plateau | Gross handles | Threads | USER | GDI | Private MiB | Working set MiB | ETW registration handles | Qualifying anonymous Sections | Portable bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| warm | 348.5 | 11 | 16 | 46 | 44.02 | 47.09 | 146 | 0 | 920 |
| block-1 | 743 | 11 | 30 | 72 | 56.86 | 16.33 | 255 | 0 | 920 |
| block-2 | 748 | 10 | 29 | 72 | 56.70 | 16.32 | 254 | 0 | 920 |
| block-3 | 752 | 11 | 30 | 72 | 56.94 | 16.35 | 254 | 0 | 920 |
| block-4 | 749 | 10 | 29 | 72 | 56.62 | 16.78 | 255 | 0 | 920 |
| block-5 | 752 | 11 | 30 | 72 | 56.53 | 16.34 | 254 | 0 | 920 |
| block-6 | 748 | 10 | 29 | 72 | 57.40 | 17.20 | 254 | 0 | 920 |
| block-7 | 750 | 11 | 30 | 72 | 57.22 | 16.57 | 254 | 0 | 920 |
| block-8 | 750 | 11 | 30 | 72 | 55.57 | 16.35 | 254 | 0 | 920 |

Measured event interval 14,400.32 s, 2,880 samples. CPU median 0.94%, time-weighted mean 17.74%, peak 151.60% of one logical core. Peaks were 119.57 MiB private, 132.25 MiB resident, 1061 gross handles, 21 threads, 147 USER and 174 GDI.

After block one the median pairwise private slope was -0.11 MiB/hour (limit 4). Final private commit versus block two was -1.13 MiB (limit 24.00). From warm to final, gross handles changed by +401.5, threads by +0, USER by +14 and GDI by +26.

The measured PID was 840. All eight blocks verified 1,000 catalog notes, 12 images, ten tabs, one window and zero pending user drafts. Blocks two and six checked external and recovery bytes and retired the corresponding slots. The journal includes final unseeded restart. Idle metadata changes across available phase pairs: none.

[Raw process counters, native census and action journal](https://github.com/nxway/nxmd/actions/runs/46961398966/artifacts/15669762846)


## Durability and matched-state checks

All sixteen block endpoints reproduced the warm vault, ten ordered tabs, active tab, ten source hashes, one window and empty pending-draft set in the original PID. Each census counted a single named notify watcher. The two conflict exercises in each process preserved the external bytes (SHA-256 `16987729edf228dcbfbbaae98df3efb5ff57a0337b91432c019f77a2eca20384`) and the independent generation-1 draft (`489dea2e4809dc85430538bb821abef501af4ee163f739213e6aad6d9bb13236`). Each conflict used a distinct slot. All 242 hosted and 240 standard-account picker address receipts matched their requested paths, including preflight and restoration controls.

Hosted restarted in PID 9196 and standard in PID 8876. For hosted, the independent final check replayed successfully against the downloaded archive. The pre-restart, post-restart and final closed session files all hashed to `f3e1ef39b42cdd601eea53f8f3dc1d2f2262dff9ca6ed88c739200a133357751`. Independently derived fields matched the flat vault, the history ordered flat then images, all ten notes in order, active index 9 and a visible 256 px sidebar. The earlier standard-account archive retains its own restart journal and closed session. Its harness did not collect the three separate byte snapshots added for hosted.

## Native-resource deviations and decision requested

- **USER and GDI.** Both processes finished +14 USER and +26 GDI against the frozen +4/+4 investigation thresholds. Across the sixteen post-first-use endpoints USER was 29–30 and GDI was exactly 72. Threads finished at their warm count. The graphics shared-resource census stayed at three and visible child windows returned to zero. This supports a bounded first-use deviation over both measured four-hour runs. Individual object ownership remains incomplete.
- **Gross process handles.** Keep the +8 trigger and all counts. Both processes showed a large first-use step. Later hosted endpoints rose from 706 to 717, including reversals. Standard endpoints ranged from 743 to 752. Hosted key handles increased from 113 to 117 by block two and then plateaued. Hosted events rose from 120 to 125 between blocks one and eight, with an intermediate decrease. ETW registrations held at 249, semaphores at 36 and Sections at 28 across all hosted blocks. Common Controls directory handles held at ten and qualifying 4 KiB Sections stayed at zero after first use in both runs. The remaining small hosted drift has no demonstrated nonretiring application owner. Its long-term bound and the individual event, provider and semaphore owners remain unresolved.
- **Recommendation.** Carry the W6 native-count deviations as P2 monitoring for this executable and these workloads, subject to owner acceptance. Keep the existing conditional W2 disposition and all frozen thresholds. A new per-operation staircase, a nonretiring owner, or a backend change warrants renewed measurement. Preserve physical-display and GPU coverage as explicit limitations. The measured evidence supports continued product work after the owner's Foundation decision. F4 remains open for that decision.
