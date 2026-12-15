# B13 · catalog retirement

## Frozen protocol · r157, 15 December 2026

Owner authorization lifts the implementation pause only for B13 on `fix/b13-catalog-retirement`.
Accepted main `c3c6067859f45531d532317ee6d49c90c8a05423` differs from its [validated Windows build](https://github.com/nxway/nxmd/actions/runs/49391717722/artifacts/16807859233)
`538d2a47bc2b1eef911a44de1be0587f4cdbf3c7` only in ROADMAP and three docs.
Use that exact archive (SHA-256 `dbdb59f842c1295e19ec3cc3458b7df7f5553b72c8db81a492155ddcc6b7085a`, executable `789e66308441919b3b4d0b6a183276a31e2176b425dbada6c8fb3d8d5cc9b59c`) for M.

- Reproduce M first. Compare M, candidate, candidate, M as four fresh isolated processes on one hosted Windows machine and the same local NTFS fixture. Require authenticated archives, source stamps and binaries. Keep validation branches separate. Replay both positions in independent review and on integrated main.
- Retain [the original protocol and failed setup](large-vault-switch.md) and [input driver](https://github.com/nxway/nxmd/tree/f53debc59444ced717727427b80527ce66fdd1b3/lab/switch). Use both Explorer toggles, the 86,000 files in A/Z, departure during the startup refresh after ready, return to A, then departure during initial enumeration. Record actual phases. Preserve foreground, picker readback, partial model, paint, 15 s watchdog, complete v2 payloads, ordering, source inventory, recovery and lease checks.
- **Every** corrected Ctrl+Shift+L send to observed session rename (second publication for hidden, third for idle shown) must be 0–500 ms. Include notification latency. Report paint separately with desktop polling cost. Keep WM_NULL probes, mount write, destination model readiness, worker cancellation and final retirement distinct. Neither input enqueue nor catalog readiness proves command completion.
- Repeat pending switches after the primary comparison. Sample at matched idle B with the sidebar shown, then again after idle. Record gross handles, threads, USER/GDI, private commit, worker ownership and exit. Apply [F4 investigation conditions](backlog.md#runtime-monitoring). No subtraction or threshold waiver.
- Require bounded ownership, cooperative cancellation within listing, sorting and indexing, immediate publication revocation, stale-event isolation, ready/partial, natural order, watch/refresh and containment parity. Exercise rapid replacement, inaccessible paths, tab identity and shutdown under deterministic interleavings. Document limits of synchronous OS operations separately.
- Require locked suites, consolidated Windows functional and footprint gates on the same package, standalone dialogs, independent engineering and native PASS, then authorized integration and validation of the resulting main package before closure. No policy exceptions. Other milestones, held candidates, audits, branch retirement and publication remain outside scope.

## Implementation and evidence boundaries

[Candidate 6c8ef8b](https://github.com/nxway/nxmd/commit/6c8ef8b1f9398d6f0d70586bd73d4cd48bbba9e5) follows [the freeze](https://github.com/nxway/nxmd/commit/6abdb632ec1d136a69b0f52eead6bde9936d2f0c).
The old assignment dropped a Catalog and joined its thread inside the vault callback. A cancellation flag was only checked between directories. The old release therefore finished listing and sorting Z before handling another command.

- Workspace reuses its Catalog. Installation invalidates the old endpoint under the same short lock that swaps a publication. Each lifetime gets a separate snapshot, revision sequence, 512-message channel and overflow signal. No filesystem operation, watcher call, scan, clone or bulk reclamation is performed under the publication lock. The existing vault ID still scopes Explorer, tabs, image and search state.
- One worker starts with the first vault. The first replacement adds one more. A single replaceable waiting job has no watcher or scan. A busy pair can delay the latest scan, but switching never joins either worker. Only final accepted close or owner drop cancels and joins the workers. A veto retains the catalog.
- Listing checks between directory entries and before resolution. Large sorts cache the same natural keys, sort stable runs of up to 2,048 and merge left-first on ties with checks between comparisons. Image indexing, refresh and watcher processing can also abandon a generation. Cancellation publishes no truncated directory, spurious unreadable state or final ready snapshot. The root publication, readiness, containment, debounce and fallback behavior are retained.
- A slot retires its snapshot and watcher off the UI thread, then waits for the notify callback owner to release the sender before reuse. Verbose diagnostics distinguish cancellation request, listing interruption, scan stop and completed retirement. Retirement counts completed jobs. Reusable worker threads stay alive. notify 8.2.2 uses an asynchronous stop on Windows. The backend can retain a request if CancelIo fails. A missing callback release occupies that slot. Only during shutdown can the timeout check log an unconfirmed release and exit without reusing it. Such a signal, a panic or a missing retirement fails the measured control.
- An OS call already in progress, watcher teardown, a sort run and bulk operations such as snapshot clone, equality, moving a merge tail or dropping allocations can still take time. Close can wait for an outstanding OS call. Destination identity and session persistence retain their own synchronous filesystem costs. The 500 ms gate is confined to the tested local switch command.

### Baseline and engineering controls

[Baseline acquisition](https://github.com/nxway/nxmd/actions/runs/49483426815/artifacts/16852326680) at [driver c692743](https://github.com/nxway/nxmd/commit/c6927438e9701357ce2db48d52508edecc61f648) reproduced 5,728.74 / 6,342.57 ms for the hidden publication and 2.62 / 2.75 ms for idle shown. The corresponding missed WM_NULL counts were 34 and 38. Keep this launch separate from the matched series. The existing invalid-window-handle message appeared at teardown.

Locked Linux suites on the candidate passed 60 storage/application, 76 navigation-enabled, 140 editor, 9 default binary and 66 projection executions. Four opt-in measurement occurrences were ignored. Counts overlap. New tests cover the two blocked slots with 101 replacements, saturated old event queue, before-swap rejection, paused listing/index/refresh, natural order including ties and cancellation within a large merge, inaccessible root, accepted shutdown and repeated A → B → A with a live editor, session, draft and lease. These deterministic checks supplement the Windows desktop measurements.

Independent engineering review found no blocking defect. Separate locked storage and navigation runs passed 136 cases. A Linux probe with 8,193 files, 64 partial departures, 1,000 immediate switches and 800 writes in a retired vault checked ordering, images, filtering, retained snapshots and shutdown. Sampled threads/file descriptors/inotify instances were 4/7/1 warm, 5/11/2 peak, 4/7/1 settled, 1/4/0 after drop, matching prelaunch.

### Matched native controls

Each process began with a fresh portable directory. The old and new builds ran on one NTFS host per series with 96 DPI, 1024 × 768 and Windows Server 2025 x64 build 26100. The paired run used four virtual processors on Xeon Platinum 8573C. These are small, controlled samples. Polling, logging, desktop capture and OS notifications are included. No disk durability or physical display guarantee follows.

- [First ABBA acquisition](https://github.com/nxway/nxmd/actions/runs/49485973533/artifacts/16853478178) **FAILED** at [75c30bc](https://github.com/nxway/nxmd/commit/75c30bca817553a77d8ed1d782b64dc566cb7a1c). In 3-C the address bar read back the full A path but the Folder field contained just A. The Shell displayed “Path does not exist”. The 15 s callback watchdog fired before NXMD received the second result. All 399 post-confirmation pulses answered, no sidebar input was sent for that transition and the stored state stayed B. Keep the three completed launches and partial observations outside the matched result. No original deadline was extended.
- [Complete ABBA](https://github.com/nxway/nxmd/actions/runs/49486911722/artifacts/16854171596) at [2a0d8e1](https://github.com/nxway/nxmd/tree/2a0d8e16a0d1654142cd4d84e84b4c58785d849d/lab/switch) added explicit absolute Folder entry, focused text and clipboard readback before confirmation, plus the retained F4 census after each gross sample. Address readback, publication counts, command, paint, byte and timeout checks remained. All 44 picker transactions, 80 full v2 session comparisons, partial and ready toggles, destination trees, recovery/lease zero and bulk and sentinel notes passed. No stale epoch or unconfirmed retirement. Both builds retain the historical late invalid-window-handle observation.
- [Independent reverse pair](https://github.com/nxway/nxmd/actions/runs/49486203362/artifacts/16852438567), [8f2b465](https://github.com/nxway/nxmd/commit/8f2b4657b8c766952498f451735c8708f9545e70), on EPYC 9V74 used the original address-only driver. Three departures on each build gave 3,230–3,382 ms on main and 1.81–2.41 ms on candidate. During the initial scan the candidate published at callback +106.63 ms, **14.18 ms before** the old job retired. One active job remained at each settled sample, all six retired by shutdown. No missed candidate pulses. The extra pair remains separate.

Original positions in milliseconds. C is candidate, M is the authenticated main baseline. Write and hidden paint start at input. Model means callback to observed ready destination in the UI. Watcher retirement and interruption start at cancellation. The baseline has no worker-level markers.

| Process | Departure | Write | Hidden paint | Idle write | Model | Scan interrupted | Retired |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-M | refresh | 1648.35 | 1687.87 | 2.02 | 1772.16 | — | — |
| 2-C | refresh | 2.61 | 65.75 | 2.10 | 40.91 | 0.02 | 1.96 |
| 3-C | refresh | 2.69 | 65.99 | 1.96 | 9.17 | 5.00 | 7.22 |
| 4-M | refresh | 2302.22 | 2366.22 | 1.95 | 2432.36 | — | — |
| 1-M | initial | 2242.02 | 2292.79 | 2.21 | 2357.57 | — | — |
| 2-C | initial | 2.24 | 64.00 | 2.28 | 89.57 | 9.26 | 10.36 |
| 3-C | initial | 2.07 | 63.88 | 2.02 | 34.67 | 0.02 | 7.91 |
| 4-M | initial | 2240.41 | 2286.11 | 2.33 | 2356.10 | — | — |

Including four more initial-scan departures per process gives 12 departures per build. Main median key-to-publication was 2,246.31 ms, candidate 2.00 ms. All 24 candidate shortcut publications (including idle) took ≤2.70 ms. Hidden paint reached 68.86 ms, shown 111.27 ms. Candidate destination workers were ready in 1.27–2.01 ms. Listing interruption took 0.019–9.257 ms, stop 0.399–10.083 ms and retirement 0.686–10.359 ms. All were in enumeration. Sorting and image cancellation are deterministic Rust controls. Main missed 160 timed WM_NULL probes, candidate zero. Missed probes are individual samples.

### Gross resources and monitoring

B after the original sequence, four additional A/B cycles at 1.5 s idle, then an extra 6 s. Private commit in MiB. No handle subtraction.

| Process | Handles | Live threads first → last | USER / GDI | Private first → last | Changed handle classes |
| --- | --- | --- | --- | --- | --- |
| 1-M | 757 766 766 767 768 768 | 23 → 23 | 46 / 78 | 42.83 → 42.02 | +6 Shell keys, +5 Thread |
| 2-C | 757 758 759 761 762 762 | 23 → 22 | 40 / 78 | 42.26 → 43.33 | +4 Thread, +1 Event |
| 3-C | 753 758 761 761 761 761 | 23 → 23 | 40 / 78 | 42.90 → 42.16 | +6 Thread, +2 Event |
| 4-M | 758 759 761 761 761 762 | 22 → 22 | 40 / 78 | 41.96 → 42.98 | +3 Thread, +1 Event |

The +11 and +8 investigation flags retained their gross increases through idle. All 24 census totals matched gross counts. The three named vault handles belonged to B, Parent and Child. File, Semaphore and Section counts stayed fixed. Each candidate sample retained one current catalog and no retiring jobs. All 24 candidate jobs retired across both processes. Thread handles are distinct from live threads. Individual Thread and Event owners and the stable unnamed type index 55 lack full attribution. The original incomplete series included +9 main and +12 candidate with no class census, so its identities remain unknown. The short plateaus and Linux probe give no evidence of progressive catalog retention in this interval. They establish no indefinite bound. Keep F4 thresholds and investigate renewed growth, nonretiring owners or unexplained per-operation steps.

### Windows receipts

Candidate [run 49484642226](https://github.com/nxway/nxmd/actions/runs/49484642226) used [artifact 16854020626](https://github.com/nxway/nxmd/actions/runs/49484642226/artifacts/16854020626). ZIP SHA-256 `30380eafe9db2a6e6999b392440b00a6a3ca2972462a5e211a606cb215043052`, EXE `ba162dd4c15ddcbb4c2d26ef50a18899cfbca6e0b4835c1b057c6801507a9e0c`.

[Attempt 1 FAILED](https://github.com/nxway/nxmd/actions/runs/49484642226/attempts/1). [Footprint](https://github.com/nxway/nxmd/actions/runs/49484642226/job/152341724137) stopped before launch. The archived 4.13 distribution returned HTTP 429 and the current distribution hash differed. [Functional](https://github.com/nxway/nxmd/actions/runs/49484642226/job/152341724128) independently reached explicit spaces. Its parked first-row ink rectangle was [307,153,435,179), compared with [309,161,435,174) on timeout. The parked frame included a 26 px first-row caret before the Ctrl+End paint. Hover-to-timeout removed only the grip, with the caret now on the last row. The failure preceded that drag. Preserve the original screenshots, skipped later steps and failed aggregate. The evidence supports a sampling race. It does not settle historical paint anomalies.

After cooldown the failed jobs ran with unchanged assertions on the same artifact. [Footprint](https://github.com/nxway/nxmd/actions/runs/49484642226/job/152345998835) qualified 53,180 matched rows, three file canaries and a registry write, verified exact bytes, 18 portable and 22 vault payload writes and zero unclassified destinations under the existing policy. This scoped check does not confer extended attribution. Raw receipts remain encrypted. The pinned certificate and private custody were verified locally without sending any private material to CI. Renew the recipient before use beyond **24 December 2026 09:47:27 UTC** and retain the old key privately.

[Attempt 2](https://github.com/nxway/nxmd/actions/runs/49484642226/attempts/2) passed the previously failed functional job including the unchanged hover, clipboard, marker and source assertions. All 12 applicable jobs passed, with only the PERF-01 branch-specific job inapplicable. Build, editor, Find and Vault Search successes were carried over. The nine archive consumers matched the package, its run, driver and source. Windows locked suites reported 353 passes and three ignored occurrences, with separate optimized catalog and Find measurements. Process comparison and Japanese IME ran. [Standalone dialogs 49488951313](https://github.com/nxway/nxmd/actions/runs/49488951313) passed on the original ZIP.

## Integration and closure

**Independent engineering and native PASS.** The independent reviewer fast-forwarded main from `c3c6067859f45531d532317ee6d49c90c8a05423` to `6c8ef8b1f9398d6f0d70586bd73d4cd48bbba9e5`. The [reviewed diff](https://github.com/nxway/nxmd/compare/c3c6067859f45531d532317ee6d49c90c8a05423...6c8ef8b1f9398d6f0d70586bd73d4cd48bbba9e5) includes the protocol, production code and tests. The integrated tree matches the reviewed candidate. The driver stayed separate. A second locked Linux run on integrated main repeated the 351 successful and four ignored occurrences above.

[Main Windows validation](https://github.com/nxway/nxmd/actions/runs/49490057139) built [artifact 16854658646](https://github.com/nxway/nxmd/actions/runs/49490057139/artifacts/16854658646) at that exact SHA. Verified CRC, manifest, executable stamp, x64 header and hashes.

- ZIP SHA-256 `0bbe3cd8c2770f5edd1a90c1135da68197c24538325e240c828913144bc1ae64`
- EXE SHA-256 `8363fac51aa43be70fd50e58e58974b77036b3fc140d66b118921edf6d0ba0f5`

The two 18,022,400-byte executables differed in 24 bytes confined to COFF and debug timestamps and the CodeView GUID. Each package passed its own gate. [Main footprint](https://github.com/nxway/nxmd/actions/runs/49490057139/job/152360725534) recorded 62,446 matching qualification rows, three file witnesses with two writes each and a registry write. Exact saved bytes and exit passed, with 19 portable and 22 vault payload writes and zero unclassified destinations under the default policy. Certificate validity and custody were rechecked before capture. The private recording was authenticated separately.

### Integrated desktop comparison

[Post-integration pair](https://github.com/nxway/nxmd/actions/runs/49491773886/artifacts/16856208255) used [driver 0abbeaf](https://github.com/nxway/nxmd/tree/0abbeafc4ab277ca6dd62e381c262e873e5df587/lab/switch) on a separate NTFS host with four AMD EPYC 7763 vCPUs. Compare within each pair. The old build ran first. All 12 integrated commands passed the frozen 500 ms gate.

| Measurement in ms | Old main M | Integrated I |
| --- | ---: | ---: |
| Refresh departure, key to hidden publication | 5,434.36 | 3.90 |
| Initial enumeration departure, key to hidden publication | 6,054.63 | 3.28 |
| Six departures, min / median / max | 5,434 / 6,024 / 6,187 | 2.634 / 3.316 / 3.897 |
| Six hidden paints | 5,489–6,230 | 63.61–80.51 |
| Six idle shown publications | 2.61–5.25 | 2.74–3.24 |
| Six shown paints | 64.77–88.54 | 80.38–88.46 |
| Picker callback to complete destination model | 5,570–6,322 | 23.09–103.41 |

Integrated callback to worker ready was 1.89–2.50 ms. From cancel request, enumeration observed cancellation in 0.013–2.298 ms, stop took 0.444–2.860 ms and final job retirement 0.609–3.029 ms. All six departures hit enumeration. Timed WM_NULL misses fell from 210 to zero. All 12 integrated jobs retired by final shutdown. The 22 requested and selected directory pairs and all 40 session comparisons matched across both processes. The complete session and Explorer states, source bytes, empty recovery and lease checks passed. Both builds logged the historical late invalid-window-handle message.

- Integrated settled B handles were 752, 753, 755, 756, 756, 756 (+3 Thread, +1 Event). Live threads stayed at 23, USER/GDI at 40/78. Private commit was 41.90 → 42.08 MiB, maximum 42.95. Each checkpoint had only the current job. Only B and its two expected subdirectories had named vault handles.
- Old main recorded 755, 755, 756, 759, 764, 764 (+4 Thread, +4 Event, +1 IoCompletion). One intermediate gross 756 preceded a census of 755. Live threads were 23 → 21, USER 45 → 46 and GDI 78. Private commit was 41.96 → 41.13 MiB. Keep the +9 investigation flag and incomplete individual ownership.


### Other F4 observations

These single-vault CI controls do not replace catalogs. Their first worker stays active and the second is only added on replacement. They show no mechanism for accumulating retired catalog workers. Preserve their gross observations and unknown individual ownership.

- Candidate Find at 10 and 1,024 KiB measured 373 → 380 handles and 14 → 16 threads each. History and Quick Open at 1,000 and 10,000 files also reached +2 threads. Vault Search at 1,000 files measured 510 → 519 handles, unchanged across all six closes. Threads reached 16 and returned to 14.
- Integrated Find at 10, 1,024 and 4,096 KiB and Quick Open at 1,000 files reached +2 threads. Vault Search at 1,000 files measured 510/14 → 515/17 handles/threads through the idle control. At 10,000 files the initial +3 threads settled at +1. The [pre-change run](https://github.com/nxway/nxmd/actions/runs/49391717722) also recorded +3 threads at 1,000 files and +2 in separate Find and Quick Open controls. These short intervals leave long-term bounds open. Retain the [F4 triggers](backlog.md#runtime-monitoring), including +8 gross handles, +2 threads and +4 USER or GDI.

### Post-integration checks

The first main attempt passed all 12 applicable jobs. The PERF-01 branch-specific job remained inapplicable. All nine consumers matched the archive and source. Windows repeated 353 ordinary passed occurrences, three ignored occurrences and the two separate measurements. The 11 release artifacts passed size, digest and archive checks. Functional receipts include seven table fixtures, three Quick Open sizes, Find and Vault Search with reveal and activation controls, links, both live fragment forms, history, portable execution, window smoke, eight selection and clipboard cases, process comparison and native Japanese IME.

[Standalone native dialogs](https://github.com/nxway/nxmd/actions/runs/49493538927/artifacts/16857360909) passed on the integrated package. Provenance and extraction receipts identified source run 49490057139, matching commit and executable. No candidate clearance was transferred.

**B13 CLOSED · r158.** Independent post-integration verification passed the locked suites, exact Windows package, scoped footprint, native replay and standalone dialogs. The measured outgoing scan wait is removed. Reopen on reproduced blocking retirement, stale publication or nonretiring catalog ownership. No exemption or release was issued. The main-window display hold, S5.2 block, PERF-03 deferral, B08 and Explorer closures and other [ledger dispositions](backlog.md) stand.
