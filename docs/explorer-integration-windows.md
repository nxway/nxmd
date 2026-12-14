# Explorer integration · archived Windows continuation

**PASS on the 13 previously skipped build steps.** The [original run](https://github.com/nxway/nxmd/actions/runs/49366789550) remains failed at footprint qualification. The [continuation](https://github.com/nxway/nxmd/actions/runs/49368823148) collected no footprint evidence and grants no exception.

Integrated product [e61423f8a260535303d30b469e0a33235d1667a9](https://github.com/nxway/nxmd/commit/e61423f8a260535303d30b469e0a33235d1667a9) and [artifact 16797954438](https://github.com/nxway/nxmd/actions/runs/49366789550/artifacts/16797954438). The separate [validation driver 3a82498bf2b81b3e8c8481d288da20e547c0a43a](https://github.com/nxway/nxmd/commit/3a82498bf2b81b3e8c8481d288da20e547c0a43a) changed only the Windows workflow. Its generator and assertions match the previous Explorer continuation, with six updated parameters in validation/night-general-integration. Each of the six native jobs authenticated the archived ZIP, source checkout, stamp, target, manifest and PE before running the integrated scripts. All six downloaded result archives matched their SHA-256 receipts and embedded package identities. The two ignored Rust measurements ran explicitly in separate locked release-mode test targets without rebuilding the archived product.

- ZIP SHA-256 40f8d7112f88e53628a1ad14dbc0c40a4a73d9e92e3e781127eacf9d0cd11027
- Executable SHA-256 17f998b386ddce45a750fb1d10bc96f00ca86917f57df78df5b52671b3dec69a

| Original skipped build step | Actual job | Result |
| --- | --- | --- |
| Exercise responsive table layouts in native Windows windows | [native (table)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761965) | PASS |
| Measure catalog filtering in the release build | [measurements](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761457) | PASS |
| Measure source Find matcher | [measurements](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761457) | PASS |
| Exercise packaged Quick Open and measure presented results | [native (links)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761944) | PASS |
| Follow local links with the packaged editor | [native (links)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761944) | PASS |
| Verify live fragment navigation after an NTFS junction redirect | [native (links)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761944) | PASS |
| Native window smoke test | [native (smoke)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761961) | PASS |
| Verify multiline mouse selection and clipboard on Windows | [native (selection)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935762113) | PASS |
| Download comparison baseline | [native (performance)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761775) | PASS |
| Compare native process metrics | [native (performance)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761775) | PASS |
| Install Japanese basic typing on the disposable Windows runner | [native (ime)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761949) | PASS |
| Activate the Japanese input profile for the probe | [native (ime)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761949) | PASS |
| Observe native IME composition when the runner has Japanese input | [native (ime)](https://github.com/nxway/nxmd/actions/runs/49368823148/job/151935761949) | PASS |

The seven downstream native Find and Vault Search jobs belong to the original run. No continuation of these commands was dispatched.

- [vault-search-native (250)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909037) success · Replay overlapping and sequential result activations
- [vault-search-native (1000)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909062) success
- [find-native (10)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909155) success · Compare Find range and projection frames
- [vault-search-native (10000)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909176) success
- [find-native (1024)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909213) success
- [find-native (4096)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909263) success
- [find-native (100)](https://github.com/nxway/nxmd/actions/runs/49366789550/job/151934909292) success

## Native interaction controls

All seven table fixtures ran, including the oversized endpoint, span pair, RTL resize and desktop Cyrillic cases. The native smoke control included image, source, table, history, rejected vault, crash/recovery, conflict and retention checks. All eight forward/reverse clipboard results matched. Typed LF and CRLF receipts showed both four-pixel blank-line markers at 96 DPI. Both NTFS junction controls retained the originating dirty tab and exact draft through redirected fragment resolution. The Japanese profile was actually available (0411, openStatus 1). The IME control committed か once and exercised cancellation, Undo, Quick Open, Find, Search and composition-close handling. External bytes and the prior dirty generation survived forced termination and recovery review. All these are hosted interactions.

## Quick Open

Two warmups and 20 measured cycles at each size. Timings include presentation and observation. Gross resources were sampled at closed cycles 0, 10 and 20.

| Files | Median / p95 ms | Handles | Threads | Private MiB |
| ---: | ---: | ---: | ---: | ---: |
| 250 | 83.88 / 100.40 | 581 / 585 / 587 | 14 / 16 / 17 | 52.9 / 53.2 / 38.9 |
| 1000 | 82.21 / 99.91 | 590 / 590 / 590 | 16 / 16 / 16 | 55.5 / 40.6 / 39.4 |
| 10000 | 109.12 / 126.68 | 581 / 583 / 585 | 14 / 15 / 16 | 53.2 / 40.4 / 40.4 |
| history | separate checkpoints | 375 / 375 / 375 | 15 / 15 / 15 | 38.0 / 38.9 / 38.0 |
| links | separate checkpoints | 373 / 375 / 375 | 14 / 15 / 15 | 37.4 / 38.8 / 38.9 |

These observations lack a settled idle interval and cannot establish long-term bounds or worker ownership. Preserve F4 monitoring, including the +8 handle and +2 thread investigation references.

## Original historical comparator

The [Stage 2 baseline](https://github.com/nxway/nxmd/actions/runs/46531785911/artifacts/15432263361) was available. Its source stamp was e43335ef9890634cadc294b3a9814a16ba3c9b22, executable SHA-256 cd8639c434cae1c603d018987a32f6ba7273c16812dfcf2cf8d75d4c64764a7b. Each variant used three launches and 15 scripted input/select/copy round trips per fixture. Medians below include observation costs. Window appearance is distinct from readiness. The historical comparison spans unrelated changes and cannot isolate a B08-to-Explorer effect.

| Fixture | Window appearance ms, Stage 2 → integrated | Private MiB | Input and copy ms |
| --- | ---: | ---: | ---: |
| short | 157.80 → 214.40 | 38.20 → 37.24 | 225.20 → 175.80 |
| formatted | 161.20 → 213.40 | 49.69 → 44.01 | 254.00 → 236.80 |

## Locked release-mode test targets

The six catalog queries each had 30 measured observations. Values below are the maxima among query medians and p95s. The Find test exercised prose, mixed Unicode Markdown, tables and dense input at 10 KiB, 100 KiB, 1 MiB and 4 MiB. These scans exclude native input and presentation.

- 250 files, 0.178 ms median and 0.198 ms p95
- 1000 files, 0.572 ms median and 0.905 ms p95
- 10000 files, 5.537 ms median and 5.654 ms p95
- Find 4 MiB prose, 18.974 ms median
- Find 4 MiB mixed, 115.815 ms median
- Find 4 MiB tables, 96.959 ms median
- Find 4 MiB dense, 28.310 ms median

## Comparison limits

The formatted window appeared later in all three pairs (161.2 → 213.4, 123.2 → 171.4 and 170.6 → 239.9 ms). The original Explorer build also showed this direction against the same historical comparator. The short-note window appeared later in two of three pairs. This comparison has no elapsed-time pass threshold and covers changes since Stage 2, well before B08. Preserve the observation alongside the matched B08 controls. No controlled evidence here attributes the change to Explorer.


At 250 files, +3 threads crossed the existing F4 +2 investigation reference again. The +6 handle change stayed below +8. At 1,000 files gross counts held steady. At 10,000 files the sample reached +2 threads and +4 handles. The [earlier Explorer measurements](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925553) and [S4.1 controls](https://github.com/nxway/nxmd/blob/e61423f8a260535303d30b469e0a33235d1667a9/docs/s4-quick-open-independent.md) retain the original +3 observation and separate worker-pool evidence. These controls do not establish worker identity in this run. Keep the existing investigation policy and uncertainty.

The 10,000-file presented-query median rose from 85.05 to 109.12 ms on different hosted launches of equivalent production sources. The observation includes input and screen capture. A single unpaired launch does not isolate a production change or a host effect.
