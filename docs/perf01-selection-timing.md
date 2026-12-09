# PERF-01 · Clipboard and selection paint on integrated main

**The original first-capture assertion passed in all 12 diagnostic gestures.** Each exact Unicode clipboard check passed. All first captures reproduced the independently recorded selected-line RGB crop byte for byte, and all final checks preserved the source, selected note and foreground window. The previous standalone failure remains open. Its first capture contained zero qualifying pixels, and its later exception capture contained the expected 7,448 pixels. The elapsed time between those historical observations remains unknown. [Diagnostic run](https://github.com/nxway/nxmd/actions/runs/48326943776) · [Original failed run](https://github.com/nxway/nxmd/actions/runs/48143839330) · [Original independent frame comparison](evidence/performance-program/integrated-selection.zip)

## Subject and scope

The three Windows jobs downloaded and hashed artifact `16204512557` from release run `48139647636`. Source and integrated main were `33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5`. The ZIP SHA-256 was `ccba676167f1ea96dd8ec2f94cc63385e758d87fbabeec94c01e5010fc7a13f2` and the executable SHA-256 was `01e67eaccef2427eafcac025dcb15bf1ad71336aeefc33c2d57bc659deb8d0fd`. The diagnostic driver was `6f1b8f4a77bf1c4416410d45ac08d291e52e1fa6`. The fixed matrix was one original gesture and three warm repetitions per fresh process; each warm repetition first verified that the preceding selection had cleared. There were three independent launches and no reruns. [Method and driver](https://github.com/nxway/nxmd/tree/6f1b8f4a77bf1c4416410d45ac08d291e52e1fa6/scripts/perf-selection) · [Integrated package](https://github.com/nxway/nxmd/actions/runs/48139647636/artifacts/16204512557)

The original smoke setup opened the geometry fixture in an 850-pixel-wide native client. Ctrl+Home and Shift+End selected the first line. After seeding a distinct clipboard sentinel and sending Ctrl+C, the original exact-text comparison and immediate framebuffer assertion ran on every gesture. Every first capture reported a single band, x=307–681, center y=168. Every settled capture passed. The note SHA-256 before and after each trial was `1ca515ff73c9f169523ebcc783cb45eea8cb7092f1937a188307b40f7debefb6`.

## What was observed

Times in the table are milliseconds relative to the start of sending Ctrl+C. The copy sequence column brackets the Windows sequence number associated with the verified full clipboard text. The frame column gives the start and end of the earliest desktop capture that passed the original geometry test and matched the reference RGB bytes. Negative values mean the capture started before Ctrl+C. The copy operation followed selection.

| Lane and gesture | Final clipboard sequence | First verified selected capture | Original assertion |
|---|---:|---:|---|
| Control · initial | 43.5 to 45.1 | 46.7 to 66.9 | PASS |
| Control · warm 1 | 60.1 to 61.4 | 62.3 to 85.3 | PASS |
| Control · warm 2 | 46.4 to 47.9 | 48.7 to 85.7 | PASS |
| Control · warm 3 | 62.2 to 63.5 | 64.3 to 85.5 | PASS |
| Sampled A · initial | 26.2 to 27.6 | −7.3 to 25.9 | PASS |
| Sampled A · warm 1 | 45.4 to 46.9 | −32.7 to 0.8 | PASS |
| Sampled A · warm 2 | 77.8 to 79.2 | 14.9 to 32.9 | PASS |
| Sampled A · warm 3 | 38.6 to 41.8 | −12.4 to 24.5 | PASS |
| Sampled B · initial | 75.2 to 77.6 | 80.5 to 126.4 | PASS |
| Sampled B · warm 1 | 61.5 to 62.7 | −34.1 to 16.3 | PASS |
| Sampled B · warm 2 | 30.8 to 35.9 | −31.9 to 16.7 | PASS |
| Sampled B · warm 3 | 76.7 to 77.7 | −16.4 to 17.6 | PASS |

In seven of eight continuously sampled gestures the matching capture **finished before the lower bound of the final clipboard-sequence change**. In the initial gesture on sampled B, an unselected capture spanned 42.9–93.1 ms, and the original selected capture spanned 80.5–126.4 ms. Those acquisitions overlap. Its first verified selected capture ended 47.4 ms after the exact-text check. The observations cannot distinguish the two possible paint/publication orderings in that trial. On the control lane, screen sampling began at the original assertion. Earlier presentation on that lane is unobserved.

## Precision and limitations

All observations used one 10 MHz monotonic clock per host. A read-only poll sampled the clipboard sequence without opening it. The exact-text oracle read the payload. Calculated sequence brackets were 0.93–5.15 ms wide. Windows reported a null clipboard-owner HWND on every final sequence, making the corresponding raw PID field unusable for ownership attribution. These receipts time the final verified sequence and observed text availability. They do not identify the application's precise internal publication instruction or intermediate clipboard formats.

The two continuous lanes returned 330 screen-region acquisitions. Median start-to-start spacing per trial was 31.1–32.9 ms and the longest gap was 78.6 ms. Capture start and end both matter, particularly when two screen readers overlap. The original acquisition ended 20.1–63.0 ms after exact-text observation across all lanes. The capture records represent hosted desktop readback. Physical display scanout, compositor presentation timestamps and the effect of the observer on the rare historical failure remain unmeasured. Three initial attempts and nine warm repetitions do not support a reliable recurrence probability or a universal latency budget.

## Disposition

**Diagnostic PASS. The historical standalone failure remains open.** This fixed experiment reproduced correct selection bytes and painted geometry on all attempts. It establishes no production regression, timing root cause or general first-frame guarantee. PERF-01 remains independently accepted and integrated, with standalone validation pending owner disposition. PERF-02 remains gated. The next decision is whether to authorize one full standalone native dialog replay against the same archived package with the original assertions intact.

[Control archive](https://github.com/nxway/nxmd/actions/runs/48326943776/artifacts/16296268478) · [Sampled A archive](https://github.com/nxway/nxmd/actions/runs/48326943776/artifacts/16297172382) · [Sampled B archive](https://github.com/nxway/nxmd/actions/runs/48326943776/artifacts/16295053524) · [Machine-readable timing and frame observations](evidence/selection-timing/measurements.json)

## Owner-authorized full standalone replay · 2026-12-09

The complete standalone Windows dialog workflow passed in one new run, attempt 1, on integrated main `33e1bc8fd4ed5d5b91b1ddfbca8f83bbcd198cb5`. It downloaded the original release artifact `16204512557`. Both standalone receipts identify release run `48139647636`, the same source commit and executable SHA-256 `01e67eaccef2427eafcac025dcb15bf1ad71336aeefc33c2d57bc659deb8d0fd`. The workflow, input sequence and first-frame assertion came directly from that commit. [Replay](https://github.com/nxway/nxmd/actions/runs/48370471624) · [Original failure](https://github.com/nxway/nxmd/actions/runs/48143839330)

| Capture | Highlight pixels in the fixture region | First-line RGB SHA-256 |
|---|---:|---|
| Original first capture | 0 | `c4bc0e8c4c06ea87f1149bd7ccfa8a92d9c2a21f553f726e0124223374294426` |
| Original exception capture | 7,448 | `7cd777222162c7c3188d04be1d0e58fd9d309f0277b0f50ec4b8a7bfdacc6a51` |
| Replay first capture | 7,448 | `7cd777222162c7c3188d04be1d0e58fd9d309f0277b0f50ec4b8a7bfdacc6a51` |

The exact Unicode clipboard assertion and native mouse selection passed. All six dialog completion callbacks ran. Fresh-process recovery restored two draft generations across three forced terminations and preserved the original note bytes. Both downloaded receipt archives matched their GitHub SHA-256 digests. The replay satisfies the outstanding PERF-01 post-integration validation requirement. The cause and recurrence rate of the original first-frame failure remain unknown. [Original receipt archive](https://github.com/nxway/nxmd/actions/runs/48143839330/artifacts/16208562232) · [Replay receipt archive](https://github.com/nxway/nxmd/actions/runs/48370471624/artifacts/16317651266) · [Machine-readable comparison](evidence/selection-timing/standalone-replay.json)
