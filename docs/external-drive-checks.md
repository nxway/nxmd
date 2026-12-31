# External drive and icon candidate · extended checks

31 December 2026 · [Measurements and archive digests](external-drive-metrics.json) · [Windows run](https://github.com/nxway/nxmd/actions/runs/52912393427) · [Security run](https://github.com/nxway/nxmd/actions/runs/52912083578)

**Keep this build in development.** All ten Windows jobs completed successfully. The locked dependency audit failed. The earlier independent acceptance of the scoped fixes remains on record. These tests did not modify the product, its dependencies, the accepted branch or the public release.

| Check | Result |
|---|---|
| Identity | Authenticated the [original Windows x64 artifact](https://github.com/nxway/nxmd/actions/runs/52765037651/artifacts/18246189149) against the original successful workflow, manifest, archive and executable hashes |
| Locked tests | 111 Windows and 103 Linux passed with default features disabled |
| Native editing and safety | 14 controls passed on the distributed executable |
| Idle | Three ten-minute exFAT runs passed. Private commit 35.21–35.43 MiB, mean CPU 0.53–0.61% of one core, zero process write bytes and unchanged note/session timestamps |
| Open, edit, save and close | 200 measured cycles plus 40 warmups. Largest settled private growth +0.996 MiB. No monitored threshold crossings |
| Matched interactions | Type/select/copy +3.10 ms and Find +1.29 ms median vs Sprint 7. No material regression demonstrated |
| Security | Four Windows dependency advisories. Signature scan checked 18 files with zero detections |

- Product source [`8ebdf6368c10bfc865d241ad099cdb42b71e9e05`](https://github.com/nxway/nxmd/commit/8ebdf6368c10bfc865d241ad099cdb42b71e9e05). Previous review [`d211d4b323e8578208638760aa20eb6ac9f39db0`](https://github.com/nxway/nxmd/commit/d211d4b323e8578208638760aa20eb6ac9f39db0).
- ZIP SHA-256 `022be2723a39b6b2e366755169376f33a732e21a6f0f56a0045de71d68820211`
- EXE SHA-256 `fea190ca54f56af05c0aae500a5870005f092fc4c88fd298adc5e17d914c1e25`
- [Driver and frozen scope](https://github.com/nxway/nxmd/tree/2aca38bc30a0f84e597fe3950c58bb0e0ce2b834/verification). GitHub-hosted Windows image `20261213.340.1` for the seven settled workers. All workers used disposable data. Only the performance job also opened the older executable.
- Separate reviewer verified the dependency findings, ten Windows artifact digests, controls and logged checkpoint measurements. The reviewer recommends keeping this a development candidate until the dependency findings are addressed and retested.

## Security and integrity

**Dependency audit failed.** [Windows log](https://github.com/nxway/nxmd/actions/runs/52912083578/job/163811702499) · [Raw audit, PE and test receipts](https://github.com/nxway/nxmd/actions/runs/52912083578/artifacts/18307473281). The failure is preserved. Cargo Audit 0.23.0 used a hash-checked tool and the [pinned RustSec database](https://github.com/RustSec/advisory-db/tree/3231c6234257742c4c9db43aa07cf9eaad7f9279). The lock has 716 entries. Cargo's default Windows x64 normal dependency graph contains 281 distinct name/version pairs.

Nine package/version matches correspond to seven distinct vulnerability advisories. Four apply to versions in the Windows graph. The rest concern other targets. The graph identifies potential exposure. This review did not establish affected function calls on an NXMD input path, exploitability, data loss or compromise.

| Package | Locked | Scope | Advisory | Description |
|---|---|---|---|---|
| serde_json | 1.0.154 | Windows normal | [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) | Deserializing RawValue from Map skips JSON validation |
| serde_json | 1.0.154 | Windows normal | [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) | Parsing Value from untrusted input can overflow stack |
| serde_json | 1.0.154 | Windows normal | [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html) | Deserialization of `bool` in a map key can produce non-UTF-8 error message |
| url | 2.5.8 | Windows normal | [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html) | Stack overflow in `Url::origin()` on nested `blob:` URLs |
| zbus | 5.19.0 | Outside Windows default | [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html) | A message with an unknown header field can cut a program off from D-Bus |
| zbus | 5.19.0 | Outside Windows default | [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html) | One message can cut a program off from D-Bus or use up its memory |
| zbus | 6.2.1 | Outside Windows default | [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html) | A message with an unknown header field can cut a program off from D-Bus |
| zbus | 6.2.1 | Outside Windows default | [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html) | One message can cut a program off from D-Bus or use up its memory |
| zvariant | 5.15.1 | Outside Windows default | [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741.html) | Untrusted data can use up memory or cause a panic |

NXMD and GPUI both depend on `serde_json` and `url`. The active JSON features include `raw_value`. The [Sprint 7 to candidate diff](https://github.com/nxway/nxmd/compare/93639a2ea93529956c9f9c23b691bc33bef548bf...8ebdf6368c10bfc865d241ad099cdb42b71e9e05) leaves the dependency manifests and lockfile unchanged.

An independent reviewer confirmed the advisory mapping and matched 16 flagged package/version checksums to the official registry. Suggested test targets in priority order follow. These are published, non-yanked versions for evaluation. No dependency was changed and their combined compatibility remains untested.

1. Test `serde_json` ≥1.0.157 and `url` ≥2.5.9. Separately, nine unsoundness warnings affect `heapless` 0.9.3 through GPUI. Test ≥0.9.4 and verify the supported compiler.
2. Resolve `zbus` 5.19.0 and 6.2.1 to patched releases within each major (≥5.19.2 and ≥6.10.0 respectively) and `zvariant` ≥5.15.2. Replace the yanked 1.0.229 Serde family together and yanked `pin-project-lite` 0.2.17. Candidate versions are 1.0.230 and 0.2.19. Review the seven maintenance warnings separately. The [machine-readable results](external-drive-metrics.json) list every warning.
3. Repeat the locked audit and Windows graph check. Run the affected locked suites, malformed preferences/session, file identity, recovery and local link controls. Require independent review, a fresh authenticated Windows build and its own required native, footprint, dialog and resource checks before promoting any change.

**Archive and image checks passed.** The unsigned x64 executable has ASLR, high-entropy VA and NX enabled. No section had both write and execute permissions. The PE Control Flow Guard flag is absent. The package contained 18 expected top-level items. The [ClamAV scan](https://github.com/nxway/nxmd/actions/runs/52912827326/job/163814120730) checked all 18 extracted files with engine 1.5.5 and database 28226. It reported zero infections. A signature scan cannot exclude unrecognized threats. Retain the [first](https://github.com/nxway/nxmd/actions/runs/52912581138) and [second](https://github.com/nxway/nxmd/actions/runs/52912715717) scanner setup failures, involving log access and configuration. Neither completed a scan. Only the scanner was repeated with the distribution's supported configuration.

## File integrity and behavior

- Fresh `cargo test --locked --no-default-features` runs passed [111 Windows checks](https://github.com/nxway/nxmd/actions/runs/52912083578/job/163811702499) and [103 Linux checks](https://github.com/nxway/nxmd/actions/runs/52912581138/job/163813318796). Counts include shared tests across platforms. The overall workflows retain their respective advisory and scanner failures.
- Fresh native [editing](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741551) and [safety](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741572) panels passed 14 controls on disposable local fixtures. Coverage included opening files with and without an existing window, text and clipboard checks, Replace, interrupted publication, recovery, identity conflicts, overlapping owners and workspace changes.
- Retained [independent acceptance](external-drive-independent.md) for the identical archive covers the original New Folder failure, a Windows exFAT and NTFS challenge with 26 launches, same-byte substitution, native and embedded icons, full Windows aggregate, Japanese IME, standalone dialogs, default footprint and supplemental standalone capture. The two closed recordings included indexed exit and terminal witnesses with no unclassified destinations under the applicable policy. Those results are historical. No repeat encrypted capture or full rebuild was made. This run cannot establish behavior on a physical USB drive, abrupt unplug, power loss, every possible external writer race or a particular desktop's icon cache.

## Mounted exFAT and NTFS results

Each exFAT worker mounted its own file-backed 256 MiB Windows volume. Notes and the vault were on exFAT. The portable installation and profile stayed on NTFS. Each Windows process had its own workspace. No personal files or physical devices were used.

### Ten minutes idle

One open note per process. After a two-minute settle, sample every two seconds for ten minutes. The CPU gate is a median of at most 1% of one logical core. Mean CPU below uses the total CPU time difference over the entire interval. Memory and object counts are final-minute medians. Process I/O byte counters can include non-file operations.

| Worker | Samples | CPU median | CPU mean | Private MiB | Working set MiB | Handles | Threads | USER | GDI | Read / write bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [quietExternal1](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741460) | 301 | 0.778% | 0.609% | 35.41 | 16.11 | 349 | 9 | 19 | 52 | 6555 / 0 |
| [quietExternal2](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741435) | 301 | 0.000% | 0.531% | 35.43 | 14.54 | 345 | 8 | 18 | 52 | 6601 / 0 |
| [quietExternal3](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741613) | 301 | 0.777% | 0.609% | 35.21 | 15.97 | 343 | 8 | 18 | 52 | 6555 / 0 |

### Repeated open, edit, save and close

Ten warmups followed by 50 measured cycles per process. Each cycle used a Unicode standalone path, checked saved bytes and returned to the same live vault tab. Each checkpoint allowed 120 seconds to settle. The last 30 observations at two-second spacing supplied medians. The warmed checkpoint is zero. Cells show deltas from that checkpoint except the absolute memory values.

| Worker | After | Private MiB | Working set MiB | Δ handles | Δ threads | Δ USER | Δ GDI |
|---|---:|---:|---:|---:|---:|---:|---:|
| [external1](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741410) | 0 | 41.20 | 50.76 | 0 | 0 | 0 | 0 |
|  | 10 | 42.06 | 21.62 | -6 | -2.5 | -1.5 | 0 |
|  | 20 | 41.98 | 23.96 | -6 | -4 | -3 | 0 |
|  | 30 | 42.09 | 21.30 | 0 | -1 | 0 | 0 |
|  | 40 | 42.12 | 22.36 | 0 | -1 | 0 | 0 |
|  | 50 | 41.18 | 21.24 | -4 | -2 | -1 | 0 |
| [external2](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741111) | 0 | 41.10 | 50.94 | 0 | 0 | 0 | 0 |
|  | 10 | 42.02 | 21.50 | -2 | -1 | 0 | 0 |
|  | 20 | 41.90 | 23.95 | -6 | -3 | -2 | 0 |
|  | 30 | 41.10 | 21.73 | -2 | -1 | 0 | 0 |
|  | 40 | 42.09 | 22.30 | 0 | 0 | 1 | 0 |
|  | 50 | 42.01 | 21.30 | -6 | -1 | 0 | 0 |
| [external3](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741421) | 0 | 41.25 | 50.55 | 0 | 0 | 0 | 0 |
|  | 10 | 41.96 | 21.50 | -14 | -4 | -4 | 0 |
|  | 20 | 41.99 | 23.92 | -6 | -4 | -3 | 0 |
|  | 30 | 41.13 | 20.75 | -4 | -3 | -2 | 0 |
|  | 40 | 42.02 | 21.54 | -4 | -3 | -2 | 0 |
|  | 50 | 42.06 | 21.33 | -6 | -2 | -1 | 0 |
| [local](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741415) | 0 | 41.19 | 51.15 | 0 | 0 | 0 | 0 |
|  | 10 | 42.04 | 21.84 | -8 | -2.5 | -1.5 | 0 |
|  | 20 | 41.98 | 24.22 | -8 | -4 | -3 | 0 |
|  | 30 | 42.07 | 21.75 | -6 | -3 | -2 | 0 |
|  | 40 | 42.06 | 22.51 | -4 | -2 | -1 | 0 |
|  | 50 | 42.07 | 21.57 | -8 | -2 | -1 | 0 |

Thresholds for investigation are +8 handles, +2 threads, +4 USER or +4 GDI and working-set growth above the greater of 32 MiB or 20%. The private growth limit is the greater of 16 MiB or 10% of the warmed value. These tests cover the specified idle and lifecycle windows only. No conclusion about all-day growth, the 4 MiB/hour endurance target, GPU behavior or arbitrary note sizes follows from them.

The four processes showed final private-memory changes of −0.020, +0.910, +0.805 and +0.875 MiB from warm (exFAT 1–3, then NTFS). Every settled census passed its retired-folder check. No positive increase in settled handles, threads or GDI. USER peaked at +1. Working sets fell with time while private commit stayed near 41–42 MiB. A smaller working set alone cannot establish that the allocator freed memory.

The two-minute windows immediately following edits each recorded 697 process write bytes on exFAT and 769 on NTFS. These readings differ from the untouched idle control. The aggregate counters do not identify a destination or distinguish session publication from other I/O.

## Native comparison

[Same-host Windows controls](https://github.com/nxway/nxmd/actions/runs/52912393427/job/163812741413) used the original [Sprint 7 archive](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18200631896) and this candidate in baseline, candidate, candidate, baseline order. Each process used a new profile and the same small vault note. Medians use two fresh starts per build and 16 actions per build per interaction after two warmups per process. Memory is the end of a ten-second idle interval after editing. This is a regression sample on a hosted Windows desktop.

| Observation | Sprint 7 | Drive fix |
|---|---:|---:|
| Main window detected, ms | 165.62 | 153.34 |
| Startup through exact clipboard verification, ms | 1,807.19 | 1,613.21 |
| Type, select all and verify copy, ms | 233.44 | 236.54 |
| Find through visible highlight, ms | 85.09 | 86.38 |
| Private commit, MiB | 35.05 | 35.20 |
| Working set, MiB | 47.66 | 47.04 |

The keyboard and presentation observations include driver work. Startup through copy includes window setup, foreground checks and deliberate waits. These sample counts cannot establish a speedup, a tail latency guarantee or a rendering time. Neither interaction showed a substantial median shift in this sample.

Opening the same standalone file beside 10 versus 10,000 siblings used 35.39 versus 35.53 MiB private, with startup through verified copy of 1,637 versus 1,562 ms (two launches per size). Session and sibling checks passed. This measures a standalone file opened from a folder, with no vault scan expected.

### Open and close without editing, NTFS

| Checkpoint | Handles | Threads | GDI | USER | Private MiB | Working set MiB |
|---|---:|---:|---:|---:|---:|---:|
| cycle-0 | 355 | 14 | 52 | 20 | 35.09 | 46.38 |
| cycle-1 | 360 | 14 | 52 | 20 | 41.8 | 51.27 |
| cycle-5 | 360 | 14 | 52 | 20 | 41.87 | 51.28 |
| cycle-10 | 362 | 13 | 52 | 21 | 41.94 | 51.36 |
| cycle-20 | 360 | 13 | 52 | 22 | 42.84 | 51.44 |
| cycle-30 | 360 | 13 | 52 | 22 | 41.96 | 51.41 |
| cycle-40 | 360 | 13 | 52 | 22 | 41.92 | 47.64 |
| cycle-50 | 358 | 12 | 52 | 22 | 41.92 | 43.48 |
| cycle-50-plus-90s | 356 | 11 | 52 | 21 | 41.88 | 26 |

All nine handle censuses found zero resolved files or directories under the retired parent at the sampling points. Font files went from two to four in the first cycle and stayed there. One additional object of unidentified type remained at the last census. Private commit rose 6.71 MiB on the first opening and finished 6.79 MiB above the initial value. The data are consistent with a first-use step. They do not identify the owner of all retained memory or prove long-term stability. The largest handle delta was +7, below the +8 trigger.

## Evidence access

The [metrics file](external-drive-metrics.json) retains summaries, individual paired latencies, handle censuses and artifact hashes. Full logs, snapshots and time series remain subject to GitHub Actions permissions and expiry. The test drivers are separate from product history.

- [drive-external2](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18309401324)
- [drive-external3](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18309365655)
- [drive-quietExternal2](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18309275652)
- [drive-local](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18309052585)
- [drive-quietExternal1](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18308946785)
- [drive-editing](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18308655588)
- [drive-performance](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18308606214)
- [drive-quietExternal3](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18308129349)
- [drive-external1](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18307808970)
- [drive-safety](https://github.com/nxway/nxmd/actions/runs/52912393427/artifacts/18307169047)
