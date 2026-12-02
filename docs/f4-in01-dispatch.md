# F4-IN-01 Windows input dispatch correction

**Integrated candidate:** `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250`. The corrected backend delivered the translated character before the later selection under the reproduced backlog. All 80 launches met the frozen latency gate. F4 remains **BLOCKED** pending independent retest. Native dialog validation produced a failed attempt and a successful same-package replay, recorded below.

## Scope and implementation

The owner authorized this work in Revision 25, commit `1e27ae700565a387f70d0009434813c45b5546bb`, on the F4 audit branch. It builds on layout implementation `73b253e23d4b5ae27e467c5811a28d710ef6ab4d` and its evidence record `902bf7f9eb0c6a6ba13722cf83bd44a66afe35d8`. The two P1 findings have separate evidence and remain open for independent acceptance.

In the ordinary Windows GPUI loop, GetMessageW retrieves a message, the existing accelerator gets its normal opportunity to handle keydown, and TranslateMessage/DispatchMessageW handle the rest. TranslateMessage can post WM_CHAR for later delivery. After a foreground task exceeds its existing 10 ms budget, a nested pump services paint and drains hardware input using PM_QS_INPUT. That filtered drain could dequeue a later Shift+Left before the posted character. The earlier alignment recorded a real replacement of the final byte, followed by an otherwise correct autosave of those wrong bytes.

The backend patch changes the stopping condition of the nested hardware drain. Before each input-only removal it peeks, without removing, for a posted message in the native keyboard through IME composition range. When there is one, the drain ends. The ordinary pump handles pending messages with their original window handles and the existing accelerator, translation, character, dead-key and IME paths. The queue is thread-wide. The patch introduces no text buffer, new key translation, extra dispatch, sleep, timeout or synthetic character. The existing wake handoff and paint servicing remain in place.

Cargo resolves the existing 0.3.12 backend through a local path patch. The registry archive has SHA-256 `7201762420222d5b5ce5bdf0056996199212a3349bfb2457a3a0238c688681f3`. A file-by-file comparison found one changed source file, `src/platform.rs`. The snapshot retains the published build manifest, shaders, build script and Apache license. The upstream crate's redundant manifest template and its package-local lockfile are omitted. The workspace lockfile changes only the backend source identity. The editor, layout, host, storage and recovery source trees match the layout candidate.

For an upstream update, compare the ordinary and nested pump policies against the archived failing input trace. Rebase or remove this override only after the aligned regression qualifies on the new backend. An upstream fix can live in the same foreground pump without depending on nxmd or changing the editor API.

## Trace qualification and the first comparison

The original historical trace remains attached to Revision 24. A fresh run using the instrumented layout candidate reproduced the identical wrong saved hash. Its Q-down and WM_CHAR happened on adjacent Windows clock ticks. The first comparison script assumed identical MSG.time for both and rejected that trace even though the original application oracle failed as expected. The timing matrix did not start on this attempt. The release executable's cold and settled controls and the patched queue-order cases are retained. [First comparison](https://github.com/nxway/nxmd/actions/runs/46819172437) · [Uncorrected trace](https://github.com/nxway/nxmd/actions/runs/46819172437/artifacts/15575815766) · [Corrected trace](https://github.com/nxway/nxmd/actions/runs/46819172437/artifacts/15575461761)

In the integrated verifier the file rendezvous after the real TranslateMessage brackets exactly one Q-down and one matching WM_CHAR on the same window. Ordered assertions follow both native loops, the application selection, revision, Undo depth, dirty generation and completed autosave. The verifier checks the complete appended file hash in addition to the driver's byte-for-byte comparison. A fresh build of the pinned prior backend supplies the negative control even after the historical Actions artifact expires. The diagnostic compiler edits only its own checkout and private Cargo registry. Neither the file rendezvous nor the event logger is present in the release build.

## Integrated native input results

Candidate `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250` contains production patch `91a11f9d8ed0ecd9b28099ed39ba09b49c4e5694` and a test-only follow-up. Both comparison executables were rebuilt from pinned sources. The diagnostic negative control has SHA-256 `1be4a3bed9402b2dff3522fa3f1ffff3befc5994582a471f75756d1a815741cf`. The patched diagnostic executable has SHA-256 `d170db6870dd1da3b6e5c63e245a36a7d061ca9e06df8accde5d62311d719178`. The two-loop trace and file rendezvous are diagnostic instrumentation. They establish the order under a controlled backlog. The timings below come from the shipping configuration. [Probe implementation](https://github.com/nxway/nxmd/tree/ad24c14e5d4cad080c8ae57bc89b947b3d6c3250/scripts/audit/dispatch)

| Observation | Fresh prior-backend control | Integrated backend |
|---|---|---|
| Q translated, then later input packet submitted | Filtered Left-down ran ahead of the pending character. | The ordinary loop delivered WM_CHAR for `q` before Left-down. Both targeted the original HWND. |
| Source and selection | Shift+Left selected the period at 4,194,303..4,194,304 on revision 1. Insertion replaced it, revision 2, length 4,194,304. | On revision 1, insertion received the collapsed EOF range. Revision 2 had length 4,194,305 and one Undo entry. Shift+Left selected exactly 4,194,304..4,194,305. |
| Clipboard and publication | No selection remained on Copy. The sentinel remained and the original watchdog fired. Generation 1 saved the wrong final byte. | Clipboard returned exactly `q`. Generation 1 saved the full original document plus one `q`. |
| Undo | Revision 3, empty Undo stack, generation 2 restored original bytes. | Revision 3, empty Undo stack, generation 2 restored original bytes. |

The expected negative control qualified on the reproduced application failure. Its wrong-file SHA-256 was `637da7c3a04a302343bd9fcfce86420ca2addc379f5eec462696fb18fabd4d4e`. Both corrected packet variants produced appended hash `cf7c91867aa995dfba42e71f42eea928dfbb9ae08a69a0be2c06dd6e86e30c06` and restored hash `5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5`. [Fresh failing trace](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15574484840) · [Corrected trace](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15575049865) · [Modifier rollover and ordered packet](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15575847712)

The unchanged rapid driver passed 100/100 timed cycles after ten warmups on the diagnostic candidate. Its p95 was 432 ms. The separately acknowledged driver passed 16/16 and checked commit, selection, clipboard, Undo and saved bytes. [Rapid trace](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15575543341) · [Acknowledged control](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15574764452)

The shipping binary and the trace build both passed the native text and focus control. The trace recorded WM_DEADCHAR for the US-International apostrophe and WM_CHAR for `é`, the two characters in `東京` and the UTF-16 surrogate pair for `🧩`. Exact autosaved text and clipboard contents matched. Ctrl+N opened the native dialog, its field accepted and copied `候補`, Escape returned focus, and editing and Undo in a second tab left the first file unchanged. The release IME receipt verified actual Japanese composition, cancel, single commit, Undo, clean close and crash recovery. [Packaged keyboard control](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15577215164) · [Observed native messages](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15577285096) · [Windows regression receipts](https://github.com/nxway/nxmd/actions/runs/46821829163/artifacts/15576667105)

## Package and recovery evidence

Windows release artifact `15576221234` contains the exact candidate. Package SHA-256 is `0350935a4115b292e7a01ff566a8e164710b46c6fc003648d1745de183ec9a35`. Its executable SHA-256 is `272c48ae5dbd72e87e018a9fb294a1cf533fda94c922caefa126297867ad30c2`. [Windows x64 package](https://github.com/nxway/nxmd/actions/runs/46821829163/artifacts/15576221234) · [Release workflow](https://github.com/nxway/nxmd/actions/runs/46821829163)

The retained layout-candidate failure read the observer's clipboard sentinel on writable restart. Its independent same-package replay returned `before` and matched the original disk hash. Those remain separate observations. On this integrated package the denied-permission startup refused editing, writable restart returned `before`, ordinary autosave produced `beforey`, and crash recovery returned `beforeyz`. The original missed publication has no corresponding native dispatch trace. Its cause remains unknown. [Historical failure](https://github.com/nxway/nxmd/actions/runs/46786423452) · [Historical same-package control](https://github.com/nxway/nxmd/actions/runs/46787949778/artifacts/15560363688)

## Frozen Windows corrective matrix

The release executable ran on 20 hosted Windows jobs. Each of four sizes had five independent runner jobs. Each job launched fresh processes for all four equal-byte document types. Every launch completed ten warmups and 100 measured rapid acknowledgements, then closed the workload and reopened the neutral document. All 8,000 measured operations are included. Each cell below gives the range of the five per-launch p95s in milliseconds and the number meeting the applicable frozen gate (400 ms for ordinary 8 KiB, 1,000 ms for stress). Each process separately passed its original exact clipboard oracle. No 15-second watchdog fired. The longest observed run of missed heartbeat replies was 3.83 seconds on cold transition to distinct 4 MiB content. [Complete corrective matrix and raw artifacts](https://github.com/nxway/nxmd/actions/runs/46821829068)

| KiB | Plain | 32 tables | Dense | Distinct bodies |
|---:|---:|---:|---:|---:|
| 8 | 183–214 (5/5) | 184–205 (5/5) | 175–269 (5/5) | 184–206 (5/5) |
| 256 | 183–208 (5/5) | 187–214 (5/5) | 172–204 (5/5) | 183–208 (5/5) |
| 1024 | 186–199 (5/5) | 182–207 (5/5) | 191–221 (5/5) | 184–207 (5/5) |
| 4096 | 254–484 (5/5) | 233–496 (5/5) | 214–431 (5/5) | 323–545 (5/5) |

One timed operation took 1,229 ms on the 4 MiB repeated-table fixture. Its launch p95 was within budget. The maximum same-runner 8 KiB p95 difference from plain text was 55.2 ms against the 100 ms allowance. Median paired deltas were +0.6 ms for 32 tables, +6.8 ms for repeated tables and +8.2 ms for distinct tables. The preceding layout candidate measured 314–394 ms on 4 MiB distinct content. This integrated package measured 323–545 ms. Both cohorts passed. Different hosted machines limit causal comparisons.

The original 4 MiB dense cold open through exact Select All/Copy took 809 ms, and the distinct-content control took 4,705 ms. Five subsequent rapid edit acknowledgements passed on each. Following 120 seconds of settling, Ctrl+Home, the original two-second pause and typing, the dense fixture passed all three edit/save/Undo checks, with durable acknowledgement intervals of 1,013–1,019 ms. All 2,081 heartbeat samples returned on the settled dense path. Its equal-byte plain control had one 245 ms heartbeat miss. Cold open and durable acknowledgement include different work from the timed rapid operation.

### Resource measurements and layout ownership

CPU figures are percentages of one logical core. Mean CPU is total process CPU time divided by measured elapsed time. The median and peak are per-sampling-interval observations. Each range spans the five launches for that cell. Private-memory deltas compare short-window post-close and pre-open medians. Hosted results describe the sampled intervals only.

| KiB | Fixture | Time-weighted mean CPU % | Median CPU % | Peak CPU % | Peak private MiB | Post-close delta MiB |
|---:|---|---:|---:|---:|---:|---:|
| 8 | Plain | 54.2–69.5 | 58.0–73.9 | 72.8–333.1 | 45.1–46.6 | 5.6–7.8 |
| 8 | 32 tables | 60.2–70.7 | 58.8–76.7 | 99.5–259.4 | 45.2–47.0 | 6.4–8.2 |
| 8 | Dense | 56.6–71.0 | 58.0–76.1 | 93.9–235.1 | 45.4–46.8 | 6.1–7.1 |
| 8 | Distinct | 58.4–75.0 | 58.4–75.1 | 99.0–325.2 | 45.8–47.0 | 6.3–8.3 |
| 256 | Plain | 52.3–74.5 | 52.5–81.5 | 79.7–258.6 | 62.2–71.9 | 6.9–9.0 |
| 256 | 32 tables | 52.3–72.5 | 54.3–78.2 | 80.0–278.4 | 87.1–88.2 | 6.7–8.4 |
| 256 | Dense | 52.1–73.4 | 51.5–79.2 | 81.1–256.9 | 57.6–79.5 | 6.8–8.5 |
| 256 | Distinct | 49.0–74.8 | 51.4–81.4 | 68.5–115.5 | 86.6–99.5 | 7.8–11.0 |
| 1024 | Plain | 63.1–77.2 | 66.7–84.1 | 90.0–257.7 | 97.4–210.4 | 8.3–9.8 |
| 1024 | 32 tables | 64.0–79.0 | 68.4–85.5 | 86.4–123.9 | 91.8–216.6 | 8.1–9.4 |
| 1024 | Dense | 62.3–76.8 | 66.5–82.4 | 84.8–117.5 | 89.8–158.4 | 6.5–9.4 |
| 1024 | Distinct | 66.4–79.2 | 70.1–86.9 | 91.0–126.5 | 208.9–259.2 | 10.8–12.8 |
| 4096 | Plain | 68.8–101.4 | 73.3–106.2 | 93.1–141.8 | 322.2–628.2 | 12.6–13.8 |
| 4096 | 32 tables | 70.2–102.1 | 74.2–106.6 | 93.1–141.0 | 221.2–676.0 | 12.7–15.4 |
| 4096 | Dense | 64.9–99.5 | 69.9–105.5 | 92.1–133.1 | 229.8–441.0 | 8.8–10.6 |
| 4096 | Distinct | 81.3–104.7 | 84.9–108.3 | 107.5–146.2 | 666.6–771.4 | 19.7–89.6 |

The 4 MiB distinct fixture reached 667–771 MiB peak private memory. In one launch, the post-close median was 126 MiB and the last of the five post-close samples was 56 MiB. Other launches settled near 56–59 MiB. This short interval cannot establish a multi-hour plateau.

The unchanged eager-reference tests compare source projections, row extents and published grid geometry, with invalidation on edits, reveal, style and width changes. Ten host tab-close cycles on each OS verified release through weak grid and glyph references. The 4 MiB distinct Windows warm shaping median was 450.13 ms on the earlier partial candidate `a19029a` and 63.67 ms on the integrated candidate. Linux measured 520.41 ms and 76.36 ms respectively. The warm pass reused 28,532 blocks and made 26 raw shaping calls, previously 28,560. The first local reveal and tail edit each reused 28,531, rebuilt one and performed zero width allocations, with 29 and 30 raw shaping calls respectively. A cold layout still constructed the entire geometry. These counters come from instrumented GPUI builds. The native timings above use the packaged release executable.

## Regression coverage and limits

The isolated locked Linux suites passed 135 editor, 20 navigation-enabled host, 66 projection, 20 headless library, 11 image and 10 storage tests. Six overlapping default-host tests also passed. An earlier shared-target build had picked up a diagnostic host binary; those results are excluded. Windows release validation exercised selection, clipboard, Unicode, image imports, table spans and RTL resizing, captured gestures, navigation, portable storage, external conflicts, recovery and physical Japanese IME. Project-owned editor, layout, host and storage sources match the tested layout baseline. The observer tests cover selected keyboards, layouts, accelerator and focus transfers on hosted Windows Server with Hyper-V graphics. Independent physical desktop, assistive-input and other IME implementations remain outside this evidence.

The release package, native matrix and dialog replay all identify the same executable hash. The baseline and corrected queue traces are from distinct instrumented processes. A same-package replay is evidence about the replay only. [Cold case](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15576655599) · [Settled case](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15575244987) · [Distinct-content case](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15577165585) · [Windows shape and retirement logs](https://github.com/nxway/nxmd/actions/runs/46821829068/artifacts/15576690204)

### Native dialog follow-up

The separate native dialog workflow failed its first Open Vault persistence assertion. Both requested/completed pairs were logged. The screen showed the empty editor and “Visual Studio 18” in Explorer. The failure artifact contains neither the chosen shell path nor the resulting session JSON. The package's release run passed the same dialog checks, and an unmodified separate replay passed on the same executable. This was a vault-selection timeout. The earlier recovery-restart clipboard sentinel is tracked separately above. [Initial failure and screenshot](https://github.com/nxway/nxmd/actions/runs/46823977289/artifacts/15576987109) · [Same-package unmodified replay](https://github.com/nxway/nxmd/actions/runs/46828495033/artifacts/15579461922)

A bounded follow-up captured the shell address before confirmation and the portable session immediately after the callback, keeping the original actions, deadline and assertions. All six addresses matched the six requested targets, and all six sessions contained those targets, on both the exact package and a separately built callback observer (SHA-256 `8a38c609e760e9943ec61db2e17f0038b59ec016279a51c7c703b30ee61b0149`). The observer's end-of-suite log archive retained the later recovery sessions. The six earlier callback return values are unavailable in that archive. The original timeout remains unexplained. No reproduced test connects it to the translated-character ordering defect. [Packaged picker and session snapshots](https://github.com/nxway/nxmd/actions/runs/46828969856/artifacts/15578877959) · [Callback-observer snapshots](https://github.com/nxway/nxmd/actions/runs/46828969856/artifacts/15579830677)

## Independent retest inputs

Use the release package from run `46821829163` and verify both its commit manifest and the executable digest above. The corrective workflow runs the retained backlog rendezvous on both backends, the unchanged rapid oracle, and the separately acknowledged control. Keep the two-loop traces, the native editor log and the exact before/append/Undo byte checks together. The release executable is the subject of the cold, settled, scaling, keyboard, native IME and storage checks. Each scaling job records its package hash. [Pinned workflow](https://github.com/nxway/nxmd/blob/ad24c14e5d4cad080c8ae57bc89b947b3d6c3250/.github/workflows/f4-rs01.yml) · [Frozen audit plan](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md)

The submission gate is independent retest of **both P1 findings**. F4 remains BLOCKED, B08 remains P2 backlog, and W2–W6 remain outstanding. The accepted main baseline is `08a4182de24df0bf46e21bf09e2decec8b00b8a2`.
