# Track C · Native main-window validation

**The 11 focused Windows cases and standalone native dialogs passed across two runs.** One validation script failed on its first attempt. That run remains failed. The continuation exercised only the unfinished dirty-note case. These results address native behavior on the observed desktop. They do not clear footprint, independent acceptance, multi-display verification or integration.

## Product and driver identities

- [Production source](https://github.com/nxway/nxmd/commit/ed4f700924216b4a1459d912dbbbc6a8b105dc50) `ed4f700924216b4a1459d912dbbbc6a8b105dc50`, [Windows artifact 16797631061](https://github.com/nxway/nxmd/actions/runs/49364341770/artifacts/16797631061). ZIP SHA-256 `9e5c0655337295df8f6e8db0371e50ff409333387d3558252dd5c6ddbb96eff1`. EXE SHA-256 `d1eed0b12f93e9dc27fe39bbba0f73eb8dfbf906cdeae33c13d6faab3f427bd1`. The archive passed CRC, digest, commit stamp and manifest checks. Its manifest identifies NXMD 0.4.0-alpha, x86_64-pc-windows-msvc, unsigned.
- [First driver](https://github.com/nxway/nxmd/tree/58822c8bc005937a822130521abbae22e4e22b9f/lab/window) `58822c8bc005937a822130521abbae22e4e22b9f`, [run 49366182134](https://github.com/nxway/nxmd/actions/runs/49366182134) failed at the live lease observation. The other ten cases and [native dialogs](https://github.com/nxway/nxmd/actions/runs/49366182134/job/151926344431) succeeded. Each focused job checked the archived ZIP and executable. Dialogs checked out the exact product commit, downloaded its package by source run and artifact ID and verified the executable and source stamp before running the original package and dialog scripts.
- [Dirty-only driver](https://github.com/nxway/nxmd/commit/43906d1433d94ab2b609f0523f348a888ca771fe) `43906d1433d94ab2b609f0523f348a888ca771fe`, [run 49366733861](https://github.com/nxway/nxmd/actions/runs/49366733861). Same executable and ZIP. No production edits or rebuild. Both drivers retained GitHub's actual driver SHA separately from the package commit.
- Each worker used isolated portable data and disposable vaults. Observed Windows Server 2025 Datacenter 10.0.26100 on hosted image 20261207.335.1 with Microsoft Hyper-V Video. The placement probes saw one primary display, 1024 × 768 with 1024 × 720 available and 96 DPI. No host-wide display changes were made. Physical mixed-DPI, detached monitors, negative desktop origins and other physical display configurations remain unverified. Missing-monitor input and real primary-screen fallback were tested on this one topology.

## Results

| Control | Observed outcome |
|---|---|
| Geometry | Exact normal outer bounds (52, 36, 672, 436) survived close during the coalescing interval and unseeded restart. Minimize and restore, then minimized shutdown from normal restored the same rectangle. Maximized shutdown and minimized shutdown from maximized both restarted maximized. Restore returned exactly to (76, 48, 696, 448). |
| Absent display | A deliberately obsolete display and (-25000, 40000, 2500, 2100) resolved to (0, 0, 1024, 720) on the real primary work area. A subsequent move survived unseeded restart. |
| Mixed | Placement changes interleaved with opening Probe.md, checking its exact clipboard bytes, closing it, folder toggles, A → B → A via native vault confirmations, and a final close and restart. Final A retained Parent and Parent\\Child, B retained an explicit empty record, recents and the empty tab list matched. Final normal rectangle (68, 44, 688, 444). Four Explorer toggle logs measured 2.34–2.93 ms internally, 2.94–6.62 ms to observe. Tab open and close through publication were observed at 8.44 and 47.16 ms, including observer polling. |
| Explicit upgrade | Both v1 and v2 cancellations preserved exact preimages and created no backup. Confirmation produced exact per-version backups and v3. The second fixture was created by the archived Explorer, with two trailing spaces and CRLF added as normalization witnesses. The earlier legacy backup and same Explorer root identity survived. Both restarts were unseeded. |
| Migration | 38 launches over 18 cases. Six successful protected publications included two forced interruptions after backup with replacement deliberately denied. The resumed operations preserved backup identity, timestamp and bytes. Other cases included conflicting backups, malformed or oversized data, unsupported versions, duplicate keys, missing and malformed placement, positional arrays, unknown fields and v2 with a v3 field. Failed reads preserved input. |
| Real downgrade | Three actual binaries each refused six emitted v3 sessions, covering both v1 and v2 origins, populated, no-vault and resumed conversions. All 18 refusals exited 1. The released pre-B08 and integrated B08 readers rejected the vault map where a path was expected. Explorer rejected the unknown window key. Session and backup identity, timestamp, bytes and note, checkpoint and lease witnesses survived. The downgraded inputs came from the explicit CLI upgrader with a null placement. |
| Transient denial | One failed publication, new position plus Parent expansion, automatic successful publication, forced termination, then unseeded restart restored that latest combined state. |
| Persistent denial | Six failed attempts, Keep open and further motion did not renew the automatic budget. Moving the owner while its discard prompt was open invalidated the obsolete decision. Explicit Retry after releasing the denial saved the current position. Separately, explicit discard while denial remained left the earlier session byte-identical. Both restarted from the expected state. |
| External changes | External replacement and deletion each survived explicit Retry and workspace discard. The intervening unseeded restart restored the external writer's bounds. |
| Dirty and recovery | The corrected driver observed lease lock violations with code 33, rechecked the live zero-byte lease, moved the recovery window to (67, 101, 718, 400), and observed zero workspace publications from that auxiliary window. Main placement and original recovery bytes stayed unchanged. Dirty-note and denied-checkpoint vetoes took precedence over workspace discard. The first checkpoint stayed exact during refusal, generation 2 then published after release. External note bytes and the denied session survived termination. |
| Standalone dialogs | Fresh extraction under restricted PATH, unrelated working directory, all six callbacks, accepted Open vault, New note and Save as copy, move conflict and retry, editor selection and Undo, resizing, tables, images, three forced terminations, two draft generations, independent copy and exact original bytes passed. |

Old readers used release v0.4.0-alpha EXE `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b`, B08 [16719693295](https://github.com/nxway/nxmd/actions/runs/49218099605/artifacts/16719693295) EXE `140495fe0e38d47f1f73b45aa857fb465407b98a72d2b01c6e31bb5af7030354` and Explorer [16726132275](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726132275) EXE `211675450418a62be1264993c5e4cb20a6d106bd19fb9b065cecae9cdcee50f0`. The driver pinned the archive hashes as well.

## Publication and interaction costs

FileSystemWatcher observed destination renames with errors treated as fatal. A notification alone never satisfied the publication oracle. The controller matched complete final geometry and checked workspace contents. These are counts of successful destination notifications. They do not enumerate attempted writes, temporary files or kernel events.

| Sequence | From watcher start through final motion | Rename notifications from watcher start | Last move to last notification | SetWindowPos median / maximum | Additional WM_NULL median / maximum |
|---|---:|---|---:|---:|---:|
| 37 changes, no documents, 12 ms requested gaps | 919.1 ms | 1376.1 ms | 457.0 ms | 2.23 / 10.71 ms | 1.34 / 2.65 ms |
| 41 changes, open note, 85 ms requested gaps and four clipboard probes | 4404.5 ms | 2146.3, 4275.3, 4938.1 ms | 533.6 ms | 2.15 / 3.72 ms | 1.75 / 2.69 ms |

The 350 ms quiet interval coalesced the short burst. The 2 s maximum age also permitted publication during sustained changes. The observer saw roughly another 0.1–0.2 s around those configured delays, consistent with sampled delivery and observer scheduling. These durations are observations, not strict deadlines. Neither sequence added a further rename during 2.5 seconds of idle observation. A separate 2.5 s post-restart interval also observed zero new renames.

The four full copy probes used fresh clipboard sentinels, Select All, Copy, exact observation and returning to EOF. Median 123.45 ms, maximum 137.53 ms including controller dispatch and polling. WM_NULL indicates a responding message loop. It does not measure paint completion. The small sample supports no tail-latency guarantee.

| Sequence | Samples | Private MiB | Working set MiB | Handles | Threads | USER | GDI |
|---|---|---|---|---|---|---|---|
| Short | Before / settled / idle | 42.54 / 53.96 / 44.50 | 41.45 / 71.51 / 63.19 | 357 / 357 / 357 | 14 / 14 / 14 | 20 / 20 / 20 | 52 / 52 / 52 |
| Sustained | Before / settled / idle | 33.32 / 51.02 / 39.79 | 53.94 / 69.24 / 58.22 | 359 / 361 / 361 | 14 / 15 / 15 | 20 / 21 / 21 | 52 / 52 / 52 |

The two intervals are in the same process with different document and clipboard conditions. Gross handle changes within each were 0 and +2. This bounded observation cannot establish long-term retirement. Existing F4 conditions and historical anomalies remain unchanged.

## Failed receipt and interpretation

The first dirty run had confirmed a competing byte lock. Its observer then called Get-FileHash on the held lease and Windows refused that read before recovery review began. The corrected observation opens the lease with write and delete sharing, requires precisely zero length, compares the SHA-256 of that unique empty content and checks the live lock again during review. It retains the full original hashes before launch and after termination. The failure and continuation are separate receipts. Neither run performed footprint qualification or registry observation.

## Reproducibility

Each link below names a raw job artifact. The corresponding archives, SHA-256 manifest and short summaries accompany this report. Re-extraction into cases/<run>-<artifact-name> followed by python collect.py reconstructs collected.json from the original observations. The signed-off scope of each gate belongs to the independent reviewer.
- [window-conflict · 16798395991](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16798395991) · `bb11af9ace7c7a713e7608c0ffa4a6ea48d08d8e4e073fdff9cd9ce4be513a3b`
- [window-cost · 16798116976](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16798116976) · `9121fa7b4dcaaf0ac098e8df416b186aa6c4e1d9049b603bc23326871848102c`
- [window-dirty · 16796377240](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16796377240) · `ed6692d502b3b5b9c9f32022f86c89332d061c5ea650d6f7ba7f0a4b6827fafa`
- [window-discard · 16797997401](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16797997401) · `97e0e3750767381c4b5fa8d26d30cec9011440ff389a2e3b9e3728bf78fcbd0e`
- [window-geometry · 16797986111](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16797986111) · `2573a2ed92e4898d58c217ff6ffbff3b955720786bf9f4c3c3101fea9035baf8`
- [window-migration · 16798680854](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16798680854) · `09d8ab813e6a15eaea724805a6fb0f8a5810a146b29fc6e43727231a88120353`
- [window-missing · 16798781452](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16798781452) · `cd13f275f819d50273b66fa95ae8f7a078589ea4f508562c306043c5983b8948`
- [window-mixed · 16798086053](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16798086053) · `ab0302152ba9b8e1fe290f79ddde94a5ac9013fe763bce1ac17ad6cecf3d8558`
- [window-retry · 16796092703](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16796092703) · `776bf98c9e9d3c73da351160f3461b927cccdfcf5d6ab25ff83e437e2a934493`
- [window-transient · 16797876208](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16797876208) · `4e064c2cbb36d2e79c1c098c248d1e196e45462ced0e8d2e59c322176bf1c8ba`
- [window-upgrade · 16797997216](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16797997216) · `dc5e95410f156750fa0c88ffc59f143d8c8a96e296f43c6059565f31baa25112`
- [windows-dialog-regression-49366182134 · 16795329586](https://github.com/nxway/nxmd/actions/runs/49366182134/artifacts/16795329586) · `0c15c2ae0a8c7709f6c8607dcfd76f80fa478aa5bb076bd493ad3c04d702a179`
- [window-dirty · 16797902871](https://github.com/nxway/nxmd/actions/runs/49366733861/artifacts/16797902871) · `bb15f01dcdbc9607cd7727ac5cf9c30739abeeb865c1704bfdd289d8b38867e6`
