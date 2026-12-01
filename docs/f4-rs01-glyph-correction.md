# F4-RS-01 bounded ownership correction

**FAIL. F4-RS-01 remains open at P1 and F4 remains BLOCKED.** Tested candidate `a19029a12aee6ec1cb555490b50f0fb41e3868fe` on `foundation/f4-runtime-audit`. The two original 4 MiB reproductions passed. Equal-byte documents with distinct table bodies still exceeded the frozen one-second p95 on multiple Windows launches. A measured sequence also missed the 15-second watchdog and left observable source and clipboard differences. Production work stopped at the authorized scope boundary.

**One packaged executable.** SHA-256 `c9310d5ef964d5235ed455d50e97a0be1f914eea1025eb0d32d58e693847cc4b`. ZIP SHA-256 `af4c2801b75f37bf8ac88badd92cafaa5e8b733ebdf5e7c6a3f440e70d2528fa`. The commit and executable hash match the original probes, matrix, release receipt and independent dialog receipt. Windows x64 release and dialog validation both passed on their first attempts, including the recorded native Japanese IME PASS, portable ACL recovery controls and existing native editor regressions. [Release](https://github.com/nxway/nxmd/actions/runs/46739236852) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/46742030452)

## Original packaged tests

Cold open from a neutral tab and exact select-all/copy completed in **709 ms**. All five original edit/select/copy checks returned, with a maximum of **589 ms**. Undo, exact final saved bytes and clean shutdown passed.

After 120 seconds at rest, Ctrl+Home and the original two-second pause, all three dense-case edits autosaved exactly `x` plus the original source in **969, 1065, 1075 ms**, including the 900 ms debounce. Undo restored the original SHA after each trial. Of 2,053 main-window message probes, two timed out individually. The longest consecutive failed-probe span was 202 ms. The equal-byte plain settled control also completed all three durable and Undo assertions.

## Packaged scaling results

All **80 scheduled process launches** produced receipts, with 7,999 of 8,000 planned measured acknowledgements and 79 complete 100-observation blocks. Each cell below shows the range of launch p95s in milliseconds and the number of complete blocks out of launches. A p95 is calculated only for a complete block. All 800 warmups were recorded. Seventy-eight launches also reached the complete close and retained-state checks. All 166 resource and heartbeat collectors exited successfully. Every incomplete attempt remains in the evidence. The 15-second deadline and the exact clipboard oracle applied throughout.

| KiB | Plain | 32 tables | Dense | Distinct bodies |
|---:|---:|---:|---:|---:|
| 8 | 183–200 (5/5) | 193–223 (5/5) | 183–262 (5/5) | 186–221 (5/5) |
| 256 | 194–251 (5/5) | 190–245 (5/5) | 191–207 (5/5) | 184–208 (5/5) |
| 1024 | 184–193 (5/5) | 175–201 (5/5) | 205–244 (5/5) | 246–341 (5/5) |
| 4096 | 298–408 (5/5) | 307–409 (5/5) | 512–830 (5/5) | 857–2021 (4/5) |

The 8 KiB controls met the 400 ms ordinary threshold. The paired 8 KiB dense-minus-plain median p95 difference was 1.2 ms, with a descriptive 95% launch bootstrap interval of −16.7 to +78.5 ms. All five observed differences stayed within the 100 ms allowance. The evidence bundle includes each paired comparison, with 10,000 launch-level resamples and seed 419.

### 4 MiB with distinct table bodies

| Launch | Measured acknowledgements | p95 ms | Max acknowledged ms | Evidence |
|---:|---:|---:|---:|---|
| 1 | 100 | 903 | 930 | tab close watchdog |
| 2 | 100 | 1230 | 1262 | p95 exceeds 1,000 ms |
| 3 | 99 | — | 1331 | edit/select/copy watchdog |
| 4 | 100 | 2021 | 2290 | p95 exceeds 1,000 ms |
| 5 | 100 | 857 | 878 | Completed within budget |

**Failed input receipt.** On launch 3, the 100th edit/select/copy failed after 99 measured acknowledgements. The target PID owned the foreground HWND and the collector recorded zero clipboard-busy reads. The clipboard contained one period instead of `q`. The 4,194,304-byte on-disk note equalled the original distinct fixture through its penultimate byte, with its final period replaced by `q`. Of the 15 message probes in the final 15 seconds, 14 returned successfully. The evidence establishes an incorrect observable outcome. The failing key, input dispatch order and causal relationship between the disk bytes and the copied selection remain unverified.

**Close receipt.** Launch 1 completed all 100 input acknowledgements. Its close observer subsequently timed out. The screenshot shows only the neutral tab, while the captured session file still lists both notes. All 15 message probes in that interval succeeded. The clipboard and note SHA matched the original distinct source. Post-close memory verification was unavailable for that launch. The evidence does not establish the cause of the session discrepancy.

## Measured shaping and retirement

Three warmed passes per fixture on the Windows GPUI test backend yielded the following medians. Both revisions used the same source bytes, window dimensions and operation order. The table reports the distinct wrapped objects present when each shaping pass returned.

| 4096 KiB fixture | Partial ms | Candidate ms | Partial wrapped values | Candidate distinct wrapped objects |
|---|---:|---:|---:|---:|
| plain | 300.0 | 116.2 | 171,195 | 68 |
| 32 | 304.2 | 130.1 | 171,195 | 30 |
| dense | 696.0 | 414.0 | 171,195 | 30 |
| distinct | 767.8 | 606.7 | 171,195 | 28,561 |

The 4 MiB dense file contains 171,195 logical rows and 28,532 tables. The candidate builds each row's geometry and shares equivalent immutable wrapped glyphs. The 4 MiB file with different body text per table requires 28,561 distinct glyph objects on a warmed pass. Linux GPUI controls measured the following medians on the same inputs.

| 4096 KiB fixture | Partial ms | Candidate ms | Partial wrapped values | Candidate distinct wrapped objects |
|---|---:|---:|---:|---:|
| plain | 258.9 | 92.1 | 171,195 | 68 |
| 32 | 293.6 | 84.6 | 171,195 | 30 |
| dense | 578.0 | 336.7 | 171,195 | 30 |
| distinct | 770.4 | 567.9 | 171,195 | 28,561 |

### Packaged process counters

Ranges below cover independent launches. CPU is the time-weighted mean percentage of one logical processor across the sampled scenario. Raw one-second samples, median and peak CPU, process identity and clocks are available per launch. Peak private memory is the largest sampled private byte count. The final column compares five one-second neutral-tab readings before opening the fixture and after closing it, on launches that reached both checkpoints.

| KiB | Fixture | Full launches | Mean CPU % | Peak private MiB | Post-close private minus pre-open MiB |
|---:|---|---:|---:|---:|---:|
| 8 | plain | 5 | 60.2–72.6 | 46–47 | 5.6–7.9 |
| 8 | thirty-two-tables | 5 | 59.6–74.1 | 45–48 | 6.8–8.0 |
| 8 | formatted | 5 | 57.7–71.8 | 46 | 5.8–7.2 |
| 8 | distinct | 5 | 59.0–75.2 | 46–48 | 6.5–8.4 |
| 256 | plain | 5 | 49.6–71.9 | 72–76 | 7.5–9.1 |
| 256 | thirty-two-tables | 5 | 59.1–72.8 | 63–94 | 7.2–11.2 |
| 256 | formatted | 5 | 50.8–80.1 | 75–79 | 6.7–7.7 |
| 256 | distinct | 5 | 54.6–76.8 | 89–103 | 6.0–8.9 |
| 1024 | plain | 5 | 65.9–84.0 | 109–215 | 8.2–9.2 |
| 1024 | thirty-two-tables | 5 | 65.8–85.1 | 223–231 | 8.0–9.0 |
| 1024 | formatted | 5 | 70.0–88.4 | 108–170 | 7.1–8.1 |
| 1024 | distinct | 5 | 79.3–91.9 | 218–270 | 9.8–11.3 |
| 4096 | plain | 5 | 75.3–93.3 | 271–540 | 12.6–14.0 |
| 4096 | thirty-two-tables | 5 | 75.0–94.6 | 492–709 | 12.8–14.4 |
| 4096 | formatted | 5 | 90.4–102.7 | 275–466 | 7.9–10.2 |
| 4096 | distinct | 4 | 97.4–104.1 | 704–799 | 19.0–21.6 |

These short post-close observations include the allocator, GPUI, fonts and host state. The weak-reference tests establish that the observed superseded glyphs retired. Long-duration process retention and post-50-cycle plateaus remain outstanding F4 workloads. Test-backend shaping timings do not measure native input latency or GPU presentation.

## Change and ownership

The accepted main baseline is `08a4182de24df0bf46e21bf09e2decec8b00b8a2`. The reference for the performance comparison is the partial correction `e7e37df4c736d3034f68d9fceba2255bd0516f2f`. Its FAIL record is `e691f8212c011d4df899491fc33c5953b6e7870d`. Authorization was recorded in `70f68bb38468a18a981c425fe4cc7ae2dca7fdfb` before implementation. The frozen audit plan is `7294c4b9a26c724764819fb044babde851d9dc84`.

During one call to `shape_document`, equivalent raw grid rows can reference the same immutable GPUI `WrappedLine`. The lookup uses exact source text and font-size bits. Reuse additionally requires an unwrapped row, no widget, identity between shaped and source text, and equality of the actual text runs. Those runs include fonts, colours and decorations. Text determines glyph direction for these raw rows. The window, text system and scale are fixed for the call. Responsive column allocation, RTL table direction, cell projections, source ranges, row heights and hit rectangles continue to be computed and published per row. The same pass shapes the first empty placeholder with the actual base font size and wrap width and reuses it for subsequent placeholder rows.

The lookup is a local variable and dies when shaping returns. Measurement transfers references through prepaint into the published layout. Replacing the publication or dropping the last editor owner releases its references. The implementation retains the previous layout stamp, ordered region traversal and intrinsic measurement improvements. [Editor implementation](https://github.com/nxway/nxmd/blob/a19029a12aee6ec1cb555490b50f0fb41e3868fe/vendor/zorite-editor/src/element.rs#L3887) · [Corrective diff](https://github.com/nxway/nxmd/compare/e691f8212c011d4df899491fc33c5953b6e7870d...a19029a12aee6ec1cb555490b50f0fb41e3868fe)

## Evidence collection

Each matrix cell owns its executable copy, vault, process and final output directory. The process exits or is stopped after a failed attempt. Both external writers exit, flush and close their files before artifact upload. Original timestamps and partial ledgers are retained. The clipboard observer counts temporary clipboard-open contention within the original polling deadline. It requires the complete expected text and sends each input sequence once. On error the collector records the foreground window and process, target process state, disk bytes and clipboard text, or the observer error if either snapshot was unavailable.

The matrix scheduled five launches for every combination of four sizes and four densities. This covers the extended replicate count in the frozen plan without selecting launches after observing timings. Each launch requested ten warmups and 100 measured end/type/select/copy acknowledgements with Undo. Plain and 32-table controls preserve the dense document's byte count. The distinct-content control gives each body row a different equal-length label while preserving the original table count, headers, separators and line endings. A separate WM_NULL observer samples once per second in the matrix and on the cold path. The original settled probe retains its 50 ms interval and two-minute settle. The process-counter sampler runs once per second. These observers measure clipboard acknowledgements and message servicing. Neither measures physical frame presentation.

The 4 MiB dense fixture has SHA-256 `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e`. Every native reader verifies the package commit and SHA-256 before launch. The package artifact ID is fixed before the matrix begins. [Corrective workflow](https://github.com/nxway/nxmd/actions/runs/46739236881) · [Windows package](https://github.com/nxway/nxmd/actions/runs/46739236852/artifacts/15539200296)

## Regression and lifetime evidence

The locked Linux invocations passed 260 tests across the vendored editor (132), host navigation/image tests (20), source projection (66), and headless host/storage suites (42). The new GPUI tests verify shared glyph identity with separate table widths, Unicode source offsets, diagnostic run differences, replacement after edits, document reset and final window closure. Existing tests exercise wrapping, selection, hit testing, stale-layout navigation and captured RTL divider release. A separate Linux GPUI font/viewport probe changed the measured width of the same Hebrew/CJK source row from 67.2 to 115.2 px, verified retirement of the old glyph and confirmed the exact source bytes.

Isolated test builds on Windows and Linux instrumented the actual production shaping path. Wall time ends after positioning rows and before counting allocations. The reported count is the number of distinct wrapped glyph objects carried by one complete shaping result. It excludes other heap allocations and GPUI's internal caches. Both builds also opened, painted and closed a real workspace table tab ten times. The probe held a weak pointer to its published glyph and checked that it expired after every tab closure. Test-only counters and weak pointers were absent from the packaged executable.

## Disposition

The bounded ownership change reduced shaping work, and its retirement tests passed. The complete evidence does not satisfy the stress latency and correctness gates. The prior FAIL record is preserved. F4-RS-01 remains open. Further diagnosis or production changes require a new owner decision. W2–W6 remain outstanding.
