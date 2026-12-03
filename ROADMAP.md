# nxmd — Product & Engineering Roadmap

Updated: 2026-12-03 · Revision 48

**Your notes. Your files. Your machine.**

## Product direction

Build a fast, minimal, native Rust/GPUI Markdown editor for local vaults, with a source-preserving Live Preview workflow. Windows 10/11 x64 is the primary target. No Electron, embedded browser UI, mandatory account, cloud service or background service. Prefer reliable core workflows over feature breadth. Preserve ordinary Markdown files and user ownership of data. Adopt portable-by-design distribution with no application-owned writes to system profile directories or registry in normal use (OS-managed traces are outside this guarantee).

## Current checkpoint

Repository: https://github.com/nxway/nxmd

Verified remote state on 2026-11-30:

| Item | Status | Reference |
| --- | --- | --- |
| Latest published release | Published pre-release | [v0.2.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.2.0-alpha) |
| Sprint 1 — Images & Explorer | Delivered foundation | `sprint-1-images` |
| Sprint 2 — Live Preview & Selection | Delivered foundation | `sprint-2-live-preview` |
| Sprint 3 — Reliability | Delivered foundation; residual risks tracked | `sprint-3-reliability`, `remediation/p0-p1-editor-storage` |
| Architecture Stage 1 — Committed edits | Merged | `bcd0f69d26e012397eec470b13f3cd96945eda59` |
| Architecture Stage 2 — Layout contract | Merged | `3f19790e9ef4425ebaa156039fc37daebd5b3229` (accepted implementation baseline) |
| Roadmap and working rules | MERGED; main Windows validation passed | `1a07d6f65649a53e8525e7d688ec943599ad4757` |
| Architecture Stage 3 — Navigation contract | MERGED — independent PASS and main Windows validation passed | `architecture/stage-3-navigation-contract` at `0b1cdc31cb8f6e6373e4fba27f07985b6c9b4193` |
| F2 — Portable by Design | DONE | Accepted candidate `b4ba0b5` and acceptance record `7f4d1ad` integrated on main. [Main Windows release](https://github.com/nxway/nxmd/actions/runs/46528900987) · [Main native dialogs](https://github.com/nxway/nxmd/actions/runs/46531272835) |
| Historical responsive table branch | Reference for the selective F3 port | `fix/responsive-markdown-tables` at `d9c90b0d59b368fece1165f8c1615f47d3c22305` |
| Old release-preparation branch | Historical candidate | `release/prepare-v0.3.0-alpha` at `714230b53fbe84cf37e70dc6e439b7b60cc1f26c` |

Evidence: [Stage 1 main CI #76](https://github.com/nxway/nxmd/actions/runs/46003654765), [Stage 2 main CI #83](https://github.com/nxway/nxmd/actions/runs/46207959691), [Stage 3 CI #88](https://github.com/nxway/nxmd/actions/runs/46368280644), [Stage 3 dialogs #21](https://github.com/nxway/nxmd/actions/runs/46370194588). These are verified remote workflow outcomes, not fresh independent test executions. Green CI does not by itself establish acceptance. Reverify branch heads before any action.

The independent review rejected Stage 3 candidate `f2c22ca6ecfbefb9b28790d1764c24148e37ba68` after reproducing a file result that followed a redirected alias, a repeating scroll request for an oversized caret, and a reachable caret reported unavailable at a fractional viewport edge. The corrected candidate passed final independent acceptance against main at `1a07d6f`. The clean integration preview differed from the candidate only in AGENTS.md, ROADMAP.md and README.md. All 236 workspace tests passed on the preview. Eight additional GPUI probes passed in each of three runs, including all three original blocker scenarios. The oversized caret stopped after one check, and the fractional-edge jump completed after two. F1 is DONE. The authorized merge at `b907631de28b35d3b908491d148b4ae2df8ca2d4` preserves the accepted Stage 3 commit and roadmap acceptance record `d5cab643b3772ceb8cc6f56268eb114f42901ae7`. Its production files, tests and workflows match the accepted candidate. Both Windows workflows passed on that merge. [Main Windows validation](https://github.com/nxway/nxmd/actions/runs/46484391514) · [Main native dialog validation](https://github.com/nxway/nxmd/actions/runs/46486860436). [Governance post-merge Windows validation](https://github.com/nxway/nxmd/actions/runs/46415270933)

The deferred responsive-table branch contains the historical release-preparation commits. F3 ports the intended table behavior onto the accepted base. F5 builds its release candidate from accepted main.

## Execution order

| ID | Milestone | State | Depends on |
| --- | --- | --- | --- |
| F1 | Finish architecture consolidation | DONE | Stage 1 and 2 merged |
| F2 | Portable by Design | DONE | F1 |
| F3 | Responsive tables integration | DONE | F2 |
| F4 | Runtime Safety & Resource Lifecycle Audit | BLOCKED · conditional W2 P2 disposition approved / W6 1 of 2 complete / B08 observer qualification failed | F3 |
| F5 | Foundation release v0.3.0-alpha (proposed version) | PLANNED | F4 |
| S4 | Sprint 4 — Search & Navigation | PLANNED | F5 |
| S5 | Sprint 5 — Settings & Customization | PLANNED | S4 |
| S6 | UX & Visual Polish (working milestone name) | PLANNED | S5 |

Only one active implementation milestone by default. Later milestones describe intent, not authorization to begin. No calendar commitments until the work is scoped. A merge or release always needs explicit owner authorization. An urgent confirmed blocker can interrupt this order under the change-control rules below.

### F1 — Finish architecture consolidation

Architecture Stages 1–3 are closed within their accepted scopes.

- Independently accept the current Stage 3 candidate (not an older report or SHA). Inspect source/document/vault identity, stale result rejection, dirty committed text, preedit policy, canonical paths, moves, closed tabs and deferred reveal termination.
- Verify common open/focus entry points, navigation requests and bounded reveal behavior with production-path regression tests. Stage 3 is infrastructure, not a requirement to ship all Sprint 4 features now.
- Resolve demonstrated blocking defects only; document residual nonblocking risks.
- Merge only the accepted candidate after authorization; verify main and its Windows release workflow. Keep separate branches separate.

Exit: acceptance decision with exact SHA, regression evidence, successful main validation and no unresolved blocker in this scope.

### F2 — Portable by Design

F2 implementation uses `data/profile/` for the atomically importable session and recovery set, `data/logs/` for diagnostics, and one editor lock per installation. Final independent retest returned PASS on `b4ba0b577860ec3a50e460189bc98c94715ea27c`. F2 is DONE. The owner-authorized fast-forward integrated the acceptance record at `7f4d1ad085b2d62c0897ca9e3c726ef3454c6bc0`. The only change relative to the accepted candidate was this roadmap. Both main workflows passed on the integrated SHA. The release package and native dialog receipt identify the same Windows x64 executable. The owner subsequently authorized F3 on its dedicated branch. [Main Windows release](https://github.com/nxway/nxmd/actions/runs/46528900987) · [Main native dialogs](https://github.com/nxway/nxmd/actions/runs/46531272835)

See F2-IA-01 below. [Portable storage, migration and rollback](docs/portable.md)

The F1 baseline resolves the session path from `LOCALAPPDATA` when available. F2 establishes one application-owned writable data root, resolved from the executable directory (not the current working directory), e.g. `nxmd/data/`. Route session/config, logs, recovery and future caches/settings through this root. Keep the image cache in RAM unless a later measured need justifies persistent storage. Do not automatically fall back to AppData, Temp or other profile directories when the root is unwritable. Define a visible, safe failure path before editing; preserve recovery guarantees.

- Inventory filesystem and registry writes in nxmd and dependencies. No installer, services, auto-start, mandatory account, or app-owned system-profile state in normal use.
- Preserve old profile data. Offer an explicit, non-destructive migration for existing sessions/recovery; do not silently delete, overwrite or orphan pending drafts. Document migration and rollback.
- Define concurrent launches/data-root locking, crash handling, read-only media, relative paths and relocation behavior. Vault paths may require re-selection after moving machines.
- Keep same-directory transactional writes and displaced-file evidence inside the selected vault when required for safe replacement. Existing `.nxmd-trash` is a vault-local user-data safety exception; moving it across volumes is not authorized by this milestone. No new unrelated vault metadata.
- Adapt test harnesses that currently isolate state via `LOCALAPPDATA`: use isolated portable executable directories or explicit test-only configuration. Never touch the real user's profile or vault in automated tests.
- Test clean launch, session persistence, image handling, normal shutdown, crashes/recovery, multi-instance policy, directory relocation, permissions and rollback on Windows. Inspect writes using Process Monitor or equivalent tracing when available. OS-owned Prefetch, shell history, crash reports, driver caches and registry activity must be distinguished from application-owned writes; do not claim a trace-free OS.

Exit: documented storage contract, isolated portable ZIP, no unexpected application-owned writes in exercised scenarios, exact-byte persistence/recovery regressions pass. Record tracing limits and unresolved exceptions; full trace audit repeats at F4.

### F3 — Responsive tables integration

Independent acceptance returned **FAIL** on `daf5b20c02be9413dafb6d0b6d7218f52e100508` on `foundation/f3-responsive-tables`, based on accepted main `e43335ef9890634cadc294b3a9814a16ba3c9b22`. The historical reference is `d9c90b0d59b368fece1165f8c1615f47d3c22305`. That review blocked F3 on the two cases below. Both also reproduce on accepted main.

| ID | Severity | Reproduction, impact and retest gate |
| --- | --- | --- |
| F3-IA-01 | P1 | In a four-column grid, put the same 24-letter word in column three of a full row and in the trailing cell of a two-cell row. The latter spans columns two through four. With 343 px available, all cell text and padding fit in a verified 341 px allocation. F3 publishes 514 px and forces horizontal scrolling. Honor the full span during intrinsic sizing. Verify the grid fits, genuine overflow still scrolls, and hit testing and source bytes survive resize. |
| F3-IA-02 | P1 | In a Hebrew-first table with `cols=160,140`, drag the first column’s left edge 40 px left. The packaged executable saves `cols=120,140`; the intended width is 200 px. Use the captured column direction when applying pointer displacement. Retest both drag directions, the final release position, saved bytes, Undo/Redo and the existing LTR control. |

The exact Windows package reproduced both failures using disposable vaults. The independent paired short-note timing difference was −0.76 ms (95% paired bootstrap interval −4.57 to +7.24 ms, 16 process pairs across two Windows runners). The reported 17.4% slowdown did not meet the prespecified reproduction criterion. [Native and GPUI defect probes](https://github.com/nxway/nxmd/actions/runs/46585490195) · [Paired Windows comparison and positive controls](https://github.com/nxway/nxmd/actions/runs/46584950187)

**Correction submitted for independent retest.** The implementation branch now carries acceptance record `9935ceaa062f2f3c223144d66363aa466bf40f12`. Intrinsic measurement accounts for the combined width of a trailing cell’s covered columns. The captured divider applies displacement in its painted writing direction. The locked tests retain the original independent assertions, and the Windows package checks cover the four-column control, its spanning variant and an RTL drag through save, Undo/Redo and reopen. At submission, F3 remained **BLOCKED** pending fresh independent acceptance of both findings.

**Final independent retest · PASS · 2026-12-01.** Accepted candidate `adfb3235ca12e340c92dba5471771e49f051c9d3` on `foundation/f3-responsive-tables`. Both P1 findings are closed. At acceptance, integration required explicit merge authorization and validation on main. The verified main baseline is `e43335ef9890634cadc294b3a9814a16ba3c9b22`.

| Finding | Fresh independent evidence |
| --- | --- |
| F3-IA-01 · CLOSED | The original GPUI probe reproduced 514 px and a scrollbar on the rejected build. The candidate published 341 px at 343 px available, with 10 px insets and no scrollbar. At a 960 px native window width the span and control fixtures painted the same five grid borders. The true-overflow control reached its scrollbar endpoint. A separate bounded allocation test checked 4,080 cases against explicitly enumerated feasible widths. |
| F3-IA-02 · CLOSED | The original outward drag reproduced the wrong 120 px width on the rejected build. The packaged candidate saved the exact CRLF and Unicode fixture with `cols=200,140`. A separate inward drag produced `cols=120,140`. Both survived Undo, Redo, save and reopen with the divider at the final pointer coordinate. The LTR control reopened at its 40 px outward displacement. |

All 256 locked Linux tests passed in this retest. All three original GPUI probes passed on both Linux and Windows. The mixed-ending Unicode control preserved exact source bytes, empty Undo history and zero durable events across six viewport widths. Its caret, hit, navigation and clipboard checks passed. The native runner downloaded artifact `15459867788` from the exact candidate release run and verified the commit and executable hash before testing. The artifact digest was `d8a711823854efee9d44609b5d3dafb3a916e1522972063fed5612ee583e314e`, and the x64 executable SHA-256 was `88a6a9f951b26d9f5c7e031825fd00dfb04dc0aef148f0d15645e992139b443e`. Coverage was limited to the supported trailing-cell spans, the exercised fixtures and the hosted Windows display configuration. [Fresh independent Windows probes and package controls](https://github.com/nxway/nxmd/actions/runs/46619097970) · [Native screenshots and receipts](https://github.com/nxway/nxmd/actions/runs/46619097970/artifacts/15471068598) · [Candidate release](https://github.com/nxway/nxmd/actions/runs/46592382166) · [Candidate native dialogs](https://github.com/nxway/nxmd/actions/runs/46594452656)

**Integration verified · F3 DONE · 2026-12-01.** The authorized fast-forward advanced main from `e43335ef9890634cadc294b3a9814a16ba3c9b22` to acceptance record `13906bcc8c4acc752b912b3dd92c73f7b2686137`, the direct child of accepted implementation `adfb3235ca12e340c92dba5471771e49f051c9d3`. Only this roadmap differed from the candidate. The integrated Windows x64 package passed the native span, RTL resize, genuine-overflow and source-preservation checks. Both workflows used the same executable and commit. At F3 closure, F4 was still planned. [Integrated Windows release](https://github.com/nxway/nxmd/actions/runs/46637610262) · [Integrated native dialogs](https://github.com/nxway/nxmd/actions/runs/46640149528)

Use the accepted main as the base. Inspect the existing table branch and port only its intended behavior; do not blindly merge the old release-preparation branch, stale packaging changes or duplicate geometry logic.

- Separate intrinsic cell measurement from allocation; fit tables to available width where possible, preserve horizontal scrolling for true overflow.
- Preserve source-only automatic reflow and explicit persistent `cols=` changes for manual resizing.
- Test narrow and wide windows, wrapped cells, horizontal scroll, Unicode, keyboard/mouse navigation, rapid drag/release, selection/clipboard, Undo/Redo and save/reopen with current committed-edit and layout contracts.
- Compare behavior and performance to accepted main. Document any conflict resolution and retained legacy behavior.

Exit: independent scoped acceptance, native Windows validation and authorized merge; no unrelated UI overhaul.

### Owner decision on W2 and W6 · 2026-12-03

The owner accepts the Open Vault Section correction and the W2 gross-handle deviation as P2 solely for production `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e` and the measured workloads in [the independent record](docs/f4-vault-independent.md). The frozen +8 investigation threshold still applies. Retain all gross series and failed attempts, including the first-use step and incomplete attribution of individual ETW providers, semaphores and events. Reassess upon progressive growth, a nonretiring owner, a new per-operation pattern or a changed Windows backend. This is a conditional disposition.

The completed standard-account run counts as one mandatory four-hour W6 launch on that executable. Keep its eight-block ledger, private slope, gross counts, conflict and byte controls and unseeded restart. Track the USER +14 and GDI +26 first-use deviations separately; only one complete soak establishes their subsequent plateaus.

The owner authorizes bounded B08 diagnosis and a demonstrated observer correction. Production changes require separate approval. F4 remains BLOCKED. Release the outstanding hosted soak only after independent acceptance of the cause and relevant correction or disposition. A different production executable requires an owner-approved retest scope.

**B08 diagnostic result · P2 · 2026-12-03.** On the accepted shipping binary, the session temp file was created, written and flushed. Windows denied the replacement rename while an external read handle remained open, including one using the actual observer’s Read/Write/Delete sharing. After release the stale session survived 16 idle seconds and reopened without reseeding. Persistent denial through normal close also reopened the earlier tab. The controlled notes and recovery generation retained their original bytes. The two historical interruptions lack the trace needed to identify their individual denying handles.

A diagnostic Open Vault observer now waits for the directory rename before reading and validating the published session, with the original 15-second deadline. It retained the denied-write negative controls. Standard-account W6 restoration qualification completed all eight short cycles and restart. Hosted qualification completed seven before the native picker field acquired an extra leading letter. Keep this failure and the separate row-click observations. Independent review of the observer and the B08 disposition is pending. No new four-hour run was started. [B08 decision, exact byte evidence and remaining gates](docs/f4-b08-diagnosis.md) · [Windows restoration comparison](https://github.com/nxway/nxmd/actions/runs/47057825719)

**Owner authorization · independent B08 observer qualification.** Independently test the submitted observer on the unchanged shipping package with full persisted session checks, writable and denied controls, original deadlines and unseeded restart on hosted and standard NTFS installations. Assess the proposed scoped disposition of the confirmed P2. Retain the old failure receipts and the proposed pending-session and explicit-close follow-up. If both gates pass, run only the outstanding hosted four-hour W6 under the frozen plan. Keep the existing standard-account soak. Final F4 acceptance remains with the owner.

**B08 independent decision · 2026-12-03.** Accepted the scoped product limitation as an open P2 for the current audit on `9c473f5`. Independent observer qualification **FAIL**. Both native restoration controls completed eight cycles and unseeded restart with exact session payloads. Both denied controls retained the deadline, stale restart and exact note/draft bytes. The submitted receipt also accepted the correct vault with stale tabs or stale recents in two controlled Windows publications. Require a full expected-session comparison at the receipt and fresh qualification. Keep the completed standard-account W6. The outstanding hosted four-hour run remains withheld. [Independent evidence and minimum retest](docs/f4-b08-independent.md)

**Owner authorization · full session receipt.** Correct only the audit observer, deriving all six expected fields before the gesture and verifying a complete published snapshot after a target rename under the existing deadline. Run fresh independent predicate, writable, denial and restart controls. On independent PASS, execute only the outstanding uninterrupted hosted W6 on the accepted shipping executable. Preserve the standard-account soak, the open B08 disposition, frozen budgets and prior failures. Final F4 acceptance remains with the owner.

### F4 — Runtime Safety & Resource Lifecycle Audit

**Independent disposition · Open Vault PASS · W6 1 of 2 complete · F4 BLOCKED.** Exact shipping candidate `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e` eliminated the confirmed Section staircase and retained portable history. The standard-account four-hour PID completed eight matched blocks and a verified restart. Gross handles stayed within 743–752 after first use and ended +401.5 versus the prescribed warm baseline. Private slope was −0.11 MiB/hour. The hosted soak stopped at 51.01 minutes on B08: the visible vault was correct, session persistence reported access denied, and the saved vault was stale. The +8 trigger, all gross counts, P2 B08 and the second four-hour requirement remain in force. Owner decisions requested on the bounded W2 handle proposal and on B08 diagnosis before a fresh hosted retest. [Independent measurements and proposal](docs/f4-vault-independent.md) · [Both original W6 receipts](https://github.com/nxway/nxmd/actions/runs/46961398966)

**Diagnostic W6 authorized on 9c473f5 under the owner's execution-order exception.** Open Vault independently passed. In both 100-cycle controls, gross medians plateaued. A standard-account control completed nine matched blocks, with no progressive growth and +17 ETW registrations that persisted from block one. It stopped at block ten on a B08 session write denial, with the correct visible vault and retained draft. No tenth matched endpoint or new P0/P1 was established. Run two independent four-hour PIDs with the original eight blocks, thresholds and stop rules. W2 remains unresolved and F4 incomplete. [Independent evidence and gate assessment](docs/f4-vault-independent.md)

**Independent Open Vault correction PASS on 9c473f5.** Fresh standard-account confirmations reproduced +40 matching anonymous Sections on the prior package and zero on the candidate. Fresh logged-in desktop controls verified Windows shell history, portable recency, cancellation and actual restart. W2 remains unresolved. The owner conditionally permits two diagnostic W6 soaks after review of the remaining extended controls for progressive growth and blocking defects. The original budgets remain frozen. [Independent evidence](docs/f4-vault-independent.md)

**Open Vault correction submitted · W2 FAIL · F4 BLOCKED.** Packaged candidate `9c473f5f63c2b1ca4a824c40fbd91e57a16d188e` held zero measurable anonymous 4 KiB Sections through forty standard-account confirmations in two completed controls. The prior package gained forty. Windows Recent shortcuts were suppressed while portable Unicode vault history and unseeded restarts passed. The 5 completed primary W2 launches ended +11 to +47 total handles above warmup. Standard-account controls ended +44 and +51. Partial ownership attribution leaves the +8 gate open. Submit for independent review and keep both soaks withheld pending subsequent owner authorization. [Full measurements and limitations](docs/f4-open-vault-recents.md) · [Windows package](https://github.com/nxway/nxmd/actions/runs/46942505461/artifacts/15638193453) · [Handle ownership and mixed W2 receipts](https://github.com/nxway/nxmd/actions/runs/46947473686)

**Owner authorization · Open Vault Recent Documents correction.** On accepted picker candidate `00c1a07` and decision record `6c842bf`, apply FOS_DONTADDTORECENT only to the single, directory-only Windows Open Vault request. Retain portable recent vaults and all other native dialog policies. Test the prior and shipping candidate on disposable profiles and rerun the three frozen mixed W2 launches and standard-account NTFS control. The +8 handle threshold and independent acceptance gate remain in force. Both soaks remain withheld.

**F4-LC-02 named Common Controls directory accumulation · independent PASS · CLOSED on `00c1a07bf666a1c7a60f827564259a11ec1e6a36`.** Across 80 measured standard-account selections on the exact shipping executables, the prior package rose from 10 to 91 matching directory handles. The corrected package held ten at all eleven checkpoints. The two-owner diagnostic verified bounded admission, independent modal owners, cancellation and balanced STA shutdown. [Independent report](docs/f4-lc02-independent.md) · [Paired shipping receipts](https://github.com/nxway/nxmd/actions/runs/46935816092) · [Fixed-vault and multi-owner controls](https://github.com/nxway/nxmd/actions/runs/46936028399)

**Previous W2 residual assessment · prior package · P2.** Both shipping packages retained 80 additional measurable anonymous 4 KiB Section handles. The standalone default picker retained 256 additional matching handles after 256 confirmed paths, release of all dialog interfaces, COM teardown and two minutes idle. Adding the documented `FOS_DONTADDTORECENT` option in the standalone control returned all 256 expected paths with zero additional matching handles. The exact Windows internal owner and per-object kernel cost remain unknown. Owner decision requested on a folder-only Windows option change, its shell-recents effect and a same-package frozen W2 retest. All gross handle counts and the +8 investigation threshold remain in force. Both four-hour soaks are withheld. [Native phase and retention measurements](https://github.com/nxway/nxmd/actions/runs/46935625066)

**Independent corrective acceptance · 2026-12-02.** Reviewed `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250` from evidence record `5ec128d` against the frozen plan. Windows x64 artifact `15576221234` from run `46821829163` contained the reviewed commit and executable SHA-256 `272c48ae5dbd72e87e018a9fb294a1cf533fda94c922caefa126297867ad30c2`. [Shipping package](https://github.com/nxway/nxmd/actions/runs/46821829163/artifacts/15576221234)

- **F4-IN-01 · PASS · CLOSED.** Fresh prior-backend alignment replaced the final period. With the corrected backend, the same native sequence appended exactly one q, selected and copied it, saved generation 1 and restored the exact original on Undo at generation 2. Rapid, acknowledged, rollover, dead-key, Unicode, focus, Japanese IME and finite posted-backlog controls passed. [Negative control](https://github.com/nxway/nxmd/actions/runs/46832021136/artifacts/15579979448) · [Corrected trace](https://github.com/nxway/nxmd/actions/runs/46832021136/artifacts/15580213556) · [Posted-input progress](https://github.com/nxway/nxmd/actions/runs/46833256290) · [Native regressions](https://github.com/nxway/nxmd/actions/runs/46832021136/artifacts/15581420247)
- **F4-RS-01 · PASS · CLOSED.** Both original packaged Windows probes passed. Independent reduction verified the submitted 80 launches and a fresh 80 launches (8,000 measured operations each). Every launch met the frozen p95 gates. Fresh 4 MiB distinct-table p95 was 339–426 ms. Two individual repeated-table operations exceeded one second. Eager comparisons, source-offset shifts, resize, RTL, reset and real-tab retirement passed. Fresh peak private memory was 661–780 MiB for distinct 4 MiB documents. Short post-close samples do not settle the W2/W6 budgets. [Independent matrix jobs](https://github.com/nxway/nxmd/actions/runs/46832021136) · [Settled starvation reproduction](https://github.com/nxway/nxmd/actions/runs/46832021136/artifacts/15581146067)
- **Retained anomalies.** The historical recovery clipboard sentinel and vault-picker timeout remain unexplained. Fresh restart controls verified the recovery bytes, actual selected directory, persisted session and reopened note. Neither observation establishes a recurring P1 on the candidate. The first independent picker driver failed before launching the application. Its corrected UTF-8 driver passed on both the exact package and the separately instrumented callback build. [Recovery control](https://github.com/nxway/nxmd/actions/runs/46832021136/artifacts/15580942077) · [Picker and restart controls](https://github.com/nxway/nxmd/actions/runs/46832466351)

**Resumption authorized · 2026-12-02.** The owner approved W0/W1 applicability checks and the remaining W2–W6 workloads on the independently accepted production executable from release run `46821829163`, artifact `15576221234`. Use the original methodology, budgets, watchdogs, matched-state controls and two uninterrupted four-hour processes. Preserve failed attempts and stop affected work for confirmed P0/P1 findings. F4-IN-01 and F4-RS-01 are closed. B08 remains P2. Final F4 acceptance belongs to the owner.

**F4-LC-01 · P1 · OPEN.** Three independent W2 launches of the accepted `ad24c14` package returned to the same vault, one note, one reviewable draft, exact source and draft hashes, and one visible HWND. Each ten-cycle block added about 83 MiB of private commit. After 50 cycles and a two-minute settle the increases were 417.2, 415.4 and 415.7 MiB, with 253, 213 and 252 extra process handles. The frozen limits are 16 MiB at these warm baselines and an investigation threshold of eight handles. All 30 separate restarts restored the expected session. Withhold the four-hour soaks at the failed lifecycle gate. Isolate the edit, review and vault-picker operations with read-only resource instrumentation. [Three W2 receipts](https://github.com/nxway/nxmd/actions/runs/46839612019)

**Resumed audit recommendation · FAIL.** F4-LC-01 remains open on `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250`. Twenty recovery-review window open/close operations alone added 416.2 / 417.0 MiB of settled private commit in two Windows controls. Each process added 60 graphics-kernel shared-resource handles and 60 section handles. Two independent nonadministrator NTFS controls reproduced +416.2 / +414.4 MiB with the same four native HWND identities at each checkpoint. The retaining graphics owner requires diagnosis. Vault-only controls also exceeded the handle investigation threshold with much smaller private growth. W0/W1, the three frozen W2–W5 replicates and focused controls are recorded in the [consolidated audit report](docs/f4-resumed-audit-results.md). The failed W2 gate withheld both four-hour soaks. B08 stays P2. F4-IN-01 and F4-RS-01 stay closed. The owner retains final audit acceptance and any corrective scope decision. [Review controls](https://github.com/nxway/nxmd/actions/runs/46848966873) · [Standard-account NTFS controls](https://github.com/nxway/nxmd/actions/runs/46859446794) · [Native W4/W5 evidence](https://github.com/nxway/nxmd/actions/runs/46856769085)

**Owner authorization · F4-LC-01.** Diagnose retirement of native secondary-window graphics resources and correct the demonstrated owner within the Windows teardown path. Retest the original review and mixed W2 workloads, disk inspection, a minimal GPUI secondary window, nonadministrator NTFS, recovery safety and actual restart. Attribute vault-only handle changes separately. Keep the finding open and F4 blocked pending independent acceptance. Both soaks remain withheld.

**F4-LC-01 correction submitted · OPEN, P1.** On candidate `22d43805821640fa73dd2015eeb482e515ba37a2`, revoke the OLE drop target during WM_DESTROY. Earlier deferred revocation failed after destruction and the registered COM target held the entire window renderer. Corrected review, disk-inspection and plain GPUI controls retired their drop targets and renderers. In three mixed W2 launches all five plateaus and 30 total unseeded restarts completed. Final private growth was +0.88 / −0.14 / −0.24 MiB against the frozen 16 MiB limit. Mixed handle deltas were +57 / +96 / +54. The targeted correction is ready for fresh independent retest. F4 remains BLOCKED and both soaks remain withheld. [Correction, failed attempts and scope decision](docs/f4-lc01-correction.md) · [Windows package](https://github.com/nxway/nxmd/actions/runs/46876626119/artifacts/15602231344) · [Matched W2 evidence](https://github.com/nxway/nxmd/actions/runs/46876626430)

**F4-LC-02 · OPEN, P2 product impact, W2 owner decision.** On `ad24c14` and `22d4380`, 40 accepted native folder selections retained 40 additional File handles to the same WinSxS Common Controls directory. Catalog-only ownership stayed at 77 handles throughout 40 round trips. Two final isolated picker runs each went from 11 to 91 matching directory handles after 80 confirmations with the original vault and catalog held constant. Keep the handle gate open. Seek separate approval for attribution inside the native dialog/apartment and any resulting production change. Preserve standard-account picker/focus timeouts and the earlier dialog observations. [Picker controls](https://github.com/nxway/nxmd/actions/runs/46879289227) · [Follow-up receipts](https://github.com/nxway/nxmd/actions/runs/46881934545)

**Owner authorization · F4 independent retest and picker diagnosis.** Independently retest F4-LC-01 on the exact packaged candidate `22d4380` and its negative controls. Separately attribute F4-LC-02 through disposable native picker, COM apartment and handle-lifetime probes. Production changes require further approval. Keep the W2 handle decision and both four-hour soaks on hold.

**Independent F4-LC-01 acceptance · PASS · CLOSED on `22d43805821640fa73dd2015eeb482e515ba37a2`.** The two prior shipping review controls added 414.16 and 418.95 MiB of settled private commit and 60 graphics handles apiece. Three corrective controls added 1.02–4.18 MiB and zero graphics handles. Standard-account NTFS, disk inspection, denied-checkpoint veto, generation-8 restart and Japanese IME controls corroborated the correction. Diagnostic native-close traces showed one successful OLE revocation and renderer drop per HWND. Application removal also retired children with active, verified owned dialogs. The independent report records failed attempts and exceptional-path limitations. [Independent report](docs/f4-lifecycle-independent.md) · [Shipping retest](https://github.com/nxway/nxmd/actions/runs/46889254474) · [Deferred ownership and IME](https://github.com/nxway/nxmd/actions/runs/46891754142)

**F4-LC-02 attribution · OPEN · P2. F4 remains BLOCKED.** Shipping stacks traced the directory opens to ExplorerFrame/Common Controls and the Windows side-by-side loader during native shell dialog creation. Across 16 selections or cancellations, recreating the STA increased matching handles from nine after warmup to 24, even on one worker thread. Keeping the STA initialized held nine throughout. Catalog-only controls remained at 77 total handles. Three completed corrective mixed W2 launches added 52, 54 and 59 total handles, above the frozen +8 investigation threshold. Production picker changes require a separate decision. Both four-hour soaks remain withheld. [Apartment comparisons](https://github.com/nxway/nxmd/actions/runs/46890319607) · [Shipping stack captures](https://github.com/nxway/nxmd/actions/runs/46893696593)

**Owner authorization · F4-LC-02 correction.** On accepted backend `22d4380` and evidence record `a3e9ec3`, implement bounded persistent STA ownership for native pickers. Preserve independent modal windows, cancellation, per-owner serialization and explicit shutdown. Repeat the original picker controls, native regression assertions and frozen W2 matched-state measurements. F4-LC-02 remains open at P2 pending independent acceptance. Both soaks remain withheld.

**F4-LC-02 corrective submission · P2 OPEN. W2 FAIL; F4 BLOCKED.** Candidate `00c1a07bf666a1c7a60f827564259a11ec1e6a36` reuses initialized Windows picker STAs across independent modal owners. Two 80-confirmation controls held ten named Common Controls directory handles throughout. Two retained prior-backend controls each rose from 11 to 91. Active and queued cancellation, Unicode paths, focus, active-dialog owner teardown and balanced worker exit passed in native controls. The exact x64 package passed Windows release and separate dialog validation. [Correction and W2 ledger](docs/f4-lc02-correction.md) · [Package](https://github.com/nxway/nxmd/actions/runs/46921412835/artifacts/15631120811) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/46923471478)

**Owner authorization · independent persistent-STA retest and one Section diagnostic cycle.** Verify the named-directory control on the prior and corrected backends and the two shipping packages. On disposable standard accounts compare the standalone default folder picker, cancellation, and the documented DONTADDTORECENT option. Observe exact paths, resource counts before result extraction and after teardown, and a fixed 256-confirmation horizon with a two-minute final idle. Preserve all attempts. W2 remains FAIL against its frozen budget. Both soaks await owner decision.


**Separate P2 residual · successful folder selections under a standard NTFS account.** Forty native confirmations retained forty additional unnamed 4,096-byte Section objects on both the prior `22d4380` and corrected `00c1a07` packages. Both also acquired one identifiable Windows cache mapping. Corrected mixed W2 censuses independently reproduced 39 → 80 Sections in two PIDs. Native cancellation controls and a standalone shell comparison isolate the difference to the accepted-folder path. Three completed primary W2 launches ended at +11, +11 and +13 median process handles with private changes of +1.44, +0.48 and −0.43 MiB. All five plateaus and ten unseeded restarts per completed PID matched. The frozen +8 investigation threshold remains breached without a demonstrated bound. Preserve the separate stale-session and administrator-Desktop warning receipts. Keep B08 at P2, and both four-hour soaks withheld. Independent review of the submitted picker correction and an owner decision on the residual are pending. [Paired Section controls](https://github.com/nxway/nxmd/actions/runs/46929487068) · [Standard-token W2](https://github.com/nxway/nxmd/actions/runs/46926883113)


#### Prior F4 findings, authorizations and submissions

**BLOCKED · F4-RS-01 · P1 · reproducible Windows UI starvation.** On accepted main `08a4182de24df0bf46e21bf09e2decec8b00b8a2`, use the plan generator's 4 MiB formatted note (28,532 short tables). In a disposable vault, open it from a neutral note, allow two minutes to settle, press Ctrl+Home, wait two seconds and type one character. Two independent packaged Windows runs missed the 15 s content-acknowledgement watchdog. Main-window message probes timed out consecutively across 17.45 s and 17.10 s. The stalled interval started at Ctrl+Home. An earlier open/select/copy also timed out. The 4 MiB, 32-table formatting controls completed the edit/select/copy check. Affected W1 work stopped. The approved correctness gate withheld the full W2–W5 sequence and both four-hour soaks. Preserve evidence and keep F5 planned. Retest both original paths, equal-byte controls, durable bytes and main-window progress against the frozen budgets before resuming the interrupted audit. The measured failure establishes UI starvation. Its underlying function and eventual save outcome remain unverified. [Original](https://github.com/nxway/nxmd/actions/runs/46660918076) · [Paired independent confirmation](https://github.com/nxway/nxmd/actions/runs/46662785896) · [Table-density controls](https://github.com/nxway/nxmd/actions/runs/46663125792)

**Correction tested · FAIL · owner scope decision pending.** Branch code `e7e37df4c736d3034f68d9fceba2255bd0516f2f` removed the repeated table-region searches. The exact packaged executable passed both original probes, including byte-exact clipboard, autosave and Undo. Two separate 4 MiB dense launches still missed the 15 s edit/select/copy watchdog. One returned 98 measured acknowledgements, with 92 over the frozen one-second budget. Collector errors also prevented the full three-replicate p95 comparison. F4-RS-01 remains P1 and open. A scoped change to how immutable glyph layouts are carried through measurement, prepaint and publication requires owner approval before implementation on the branch. Independent acceptance and authorization to resume W2–W6 remain pending. [Diagnosis and scope request](docs/f4-rs01-correction.md) · [Windows probes](https://github.com/nxway/nxmd/actions/runs/46707710063)

**Owner authorization following the rejected partial correction.** On 2026-12-01 the owner approved pass-local immutable glyph sharing through measurement, prepaint and publication, retirement checks and repair of the corrective evidence collector. Verify the original probes and the frozen timing matrix, including distinct-content controls, on an identified Windows package. F4 remains BLOCKED pending fresh independent acceptance. A remaining measured failure returns to the owner before expanding scope.

**Bounded glyph correction tested · FAIL.** Candidate `a19029a12aee6ec1cb555490b50f0fb41e3868fe` passed both original packaged probes. All five original dense 4 MiB launches met the one-second budget. With distinct bodies in the same number of tables, two launch p95s were 1,230 and 2,021 ms. A third launch missed the 15 s input watchdog with a period on the clipboard instead of `q`. Another completed the timed inputs and missed the tab-close session assertion. All 80 scheduled process launches produced evidence, with 7,999 of 8,000 measured acknowledgements. The same packaged binary passed Windows release and dialog validation. F4-RS-01 remains open at P1, F4 remains BLOCKED, and the remaining audit sequence awaits the owner's decision. [Correction report](docs/f4-rs01-glyph-correction.md) · [Windows matrix](https://github.com/nxway/nxmd/actions/runs/46739236881)

**Diagnostic decision gate · F4-RS-01 remains P1 and BLOCKED.** The owner authorized diagnosis and architectural assessment on `a19029a12aee6ec1cb555490b50f0fb41e3868fe`. Warm native publication rebuilt 171,195 rows with 19 visible. A tail edit reused all intrinsic measurements but reallocated widths for 28,532 tables. Proposed correction for approval is reuse of unchanged immutable layout blocks with exact document extents. [Decision report, measurements and acceptance criteria](docs/f4-rs01-decision.md)

**F4-IN-01 · P1 · Windows rapid input can replace the wrong byte.** On the same SHA, run End, type `q`, Shift+Left, Copy under the approved distinct 4 MiB workload. A production-path trace recorded Shift+Left selecting the previous period before printable text delivery. The host then autosaved the replacement. Sixteen state-acknowledged controls passed. This blocks F4 independently of latency. Require the original rapid oracle, correct event order under backlog, exact saved bytes and Undo on a corrective package. [Rapid evidence and control](https://github.com/nxway/nxmd/actions/runs/46777554943)

**Owner authorization · 2026-12-02 · bounded layout-block correction.** On decision record `eece5868a44688d14213533992ca07f9944f72b8`, the owner authorized implementation of unchanged immutable layout-block reuse across frames with exact global row/byte/height extents, within [the engineering decision boundary](docs/f4-rs01-decision.md). The production baseline for the correction is `a19029a12aee6ec1cb555490b50f0fb41e3868fe`. Maintain one source model, revision-bound publication, context-sensitive invalidation, old/new reveal invalidation, coherent table geometry, safe suffix recomputation and full-rebuild fallback; verify eager-reference equivalence and retirement. No approximate extents, full viewport virtualization, unbounded global cache or unrelated architecture change is authorized. The owner separately authorized focused F4-IN-01 diagnosis and disposable experiments only; a concrete production Windows backend patch requires subsequent explicit approval after a failing two-loop trace or deterministic dispatcher reproduction. B08 remains P2 backlog; session redesign is not authorized. Keep the original rapid oracle, all frozen budgets and watchdogs. Use focused native checks before the integrated corrective matrix. Both P1s remain open, F4 remains BLOCKED, W2–W6 remain withheld, and F5 remains PLANNED. This record establishes scope only; no implementation, tests, or acceptance are asserted.

**Immutable layout blocks submitted · F4 remains BLOCKED.** Candidate `73b253e23d4b5ae27e467c5811a28d710ef6ab4d` passed both original F4-RS-01 reproductions and all 80 corrective Windows timing launches. The 4 MiB distinct-case p95 was 314–394 ms across five launches. F4-RS-01 remains open for independent retest. A bounded two-loop trace established that the Windows filtered input drain can select the previous character ahead of an earlier translated character. F4-IN-01 remains P1 and requires owner authorization for a production dispatch correction. B08 stays in the backlog. W2–W6 remain withheld. [Correction, evidence and decision gate](docs/f4-rs01-layout-blocks.md) · [Measured Windows package and probes](https://github.com/nxway/nxmd/actions/runs/46786422426) · [Failing dispatch trace](https://github.com/nxway/nxmd/actions/runs/46785129607)

**F4-IN-01 dispatch correction authorized.** The owner approved a bounded change to the pinned Windows GPUI message pump on evidence record `902bf7f`. Preserve the layout candidate `73b253e`, native translation and accelerator semantics. Require the original aligned failure and corrected trace, rapid and acknowledged controls, dead-key/Unicode/IME coverage, the frozen corrective matrix, native validation and package provenance. F4-RS-01 and F4-IN-01 remain open for independent acceptance. W2–W6 remain withheld and B08 remains in the backlog.

**Integrated input and layout candidate submitted for independent retest.** On `ad24c14e5d4cad080c8ae57bc89b947b3d6c3250`, the corrected native input order selected and copied the appended `q`, autosaved the exact expected document and restored the original bytes on Undo. The pinned control reproduced the prior replacement. All 80 Windows launches met the frozen latency gates (8,000 measured operations). Native Japanese IME and the release regression suites passed on the measured package. The separate dialog workflow had a vault-picker timeout and a successful same-package replay. Both receipts remain part of the submission. F4 remains **BLOCKED**. F4-IN-01 and F4-RS-01 remain open for independent acceptance. B08 remains P2 and the outstanding W2–W6 work is withheld. [Correction and residual risks](docs/f4-in01-dispatch.md) · [Integrated matrix and traces](https://github.com/nxway/nxmd/actions/runs/46821829068) · [Windows release](https://github.com/nxway/nxmd/actions/runs/46821829163) · [Failed dialog run](https://github.com/nxway/nxmd/actions/runs/46823977289) · [Dialog replay](https://github.com/nxway/nxmd/actions/runs/46828495033)






[Full F4 audit report and gate ledger](docs/f4-runtime-audit-results.md). Three idle cohorts, 1,200 ordinary input acknowledgements and both three-run path-attribution controls completed. B01 exact 256 KiB snapshot payload is established in diagnostic builds; native saturation remains open. B02 stable logical reads stayed within the approved band at 100 small notes and at four 1 MiB notes. Six W1 idle cells completed. Both four-hour soaks were withheld at the correctness gate. Independent acceptance and any production correction remain pending. [Ordinary input](https://github.com/nxway/nxmd/actions/runs/46660238595) · [Polling traces](https://github.com/nxway/nxmd/actions/runs/46663212765)

**Execution authorization.** The owner approved W0–W6 and the budgets in plan `7294c4b9a26c724764819fb044babde851d9dc84` before measurements, against accepted main `08a4182de24df0bf46e21bf09e2decec8b00b8a2`. Record time-weighted mean, median and peak CPU; pair B01 plain and Markdown at equal byte counts; add a bounded B02 multi-large-note cell; match retained state at lifecycle/soak checkpoints; qualify clocks, counters and observer overhead. Execute three short-suite replicates and two uninterrupted four-hour soaks subject to the approved stop rules. Production corrections, independent acceptance, merge and F5 require separate decisions. [Frozen audit plan](https://github.com/nxway/nxmd/blob/7294c4b9a26c724764819fb044babde851d9dc84/docs/f4-runtime-audit.md)

Audit the integrated release candidate for correctness of resource ownership and long-running behavior, not merely startup RAM. Begin with a read-only inventory and measurable hypotheses; fix confirmed defects in bounded follow-up work. Record exact SHA, environment, methods, baseline, thresholds and known coverage gaps. Agree budgets before interpreting results; do not select limits to make failures pass.

| Area | Required examination |
| --- | --- |
| Memory and history | Repeated open/edit/close; full-string Undo snapshots; dirty tabs; cache retention; large notes; private/committed bytes after warmup and quiescence |
| Tasks and subscriptions | Timer/task/watcher lifetime; callback/subscription cleanup; vault switches; cancelled jobs; repeated errors; bounded queues, stale completions and duplicate work |
| CPU and layout | Idle CPU over longer samples; repaint loops; scaling across note sizes; repeated resize/scroll/edit; expensive work on the UI thread |
| File I/O | External-change polling cost; idle read/write volume; recovery scheduling; temp/backup/trash/log growth; avoid weakening conflict or recovery safety |
| Native resources | Process handles, threads, files, GDI/USER objects where relevant; GPU memory/resources where measurable; cleanup after window and tab closure |
| Footprint | Trace file/registry writes during launch, editing, import, shutdown and crash/recovery; distinguish application and OS ownership |

Suggested workloads (initial proposals, adjust to actual hardware and realistic product scope): repeated tab/vault/window cycles, 1/10/50/100 open tabs, 250/1,000/10,000 catalog notes, ordinary and large Markdown fixtures, image load/evict cycles, Undo saturation, simulated external conflicts, multi-hour soak with periodic sampling. Use disposable fixtures. Record time series and post-close plateaus, not just peak values. Allocator caches need not return to zero; demonstrate bounded steady-state growth or a credible retained ownership explanation. Measure native Windows; label hosted runner limitations and separately record real Windows 10/11 results if available. Reproduce anomalies with focused instrumentation; don't claim GPU/OS coverage if tools are unavailable.

Audit outcome: PASS / CONDITIONAL PASS / FAIL. Confirmed data loss, crashes, infinite task/repaint loops, runaway resource growth, serious UI starvation or unexpected persistent system writes block release. Fix measured causes, preserve regression coverage, retest the corrected integrated candidate. Do not start a rewrite for speculative optimization. Known nonblocking technical debt (including full snapshots, polling and remaining legacy editing paths if not proven blocking) stays in backlog with triggers for revisiting.

Exit: evidence-based audit accepted; blockers resolved; documented limits and remaining debt. No endless audit loop: reopen only for demonstrated new risk or changed relevant code.

### F5 — Foundation release (proposed v0.3.0-alpha)

Build from accepted main, not the historical release branch. Verify exact SHA, locked build, Windows release + dialogs, package executable hash, license and transitive redistribution notices, runtime requirements, unsigned status, fresh portable directory and clean-machine smoke where available. Owner manual acceptance uses a disposable copy of a vault. Publish only after explicit approval. Update README, architecture, reliability, release and validation docs to match actual behavior (including recovery, move, portable profile and supported limitations). Record release tag, exact SHA, artifact and evidence.

Exit: published release and recorded limitations, or explicitly authorized alternative release decision. This closes the foundation phase; further broad refactoring is not a default prerequisite for new features.

### S4 — Search & Navigation

Deliver in small independently accepted slices, with shared Stage 3 open/focus/navigation contract rather than a second document model or position mapper:

1. Quick Open (`Ctrl+P`): filter existing catalog snapshot, duplicate basenames show paths, open/focus safely.
2. In-note Find (`Ctrl+F`): Unicode matching, revision-bound ranges, next/previous, visible active match, preedit and stale-result handling.
3. Vault-wide content search: bounded/cancellable background scans, committed dirty open tabs override disk, discard previous-vault results, measure before adding an index. No vault-body crawl on UI tick.
4. Local Markdown links and wikilinks: relative paths, duplicate names, anchors, containment and failed targets; no unrequested network loader.
5. Back/forward history: successful navigation only, explicit path/anchor policy for edited, moved, closed or missing documents.

Each slice has scoped tests, UI/manual acceptance and merge approval. A later slice is not authorized merely because the previous implementation has compiled. Search-and-replace is not included unless separately scoped.

### S5 — Settings & Customization

Plan schema and defaults for portable settings; editor typography, spacing, theme colors, attachment location, and other actually needed controls. Default dark, minimal interface; preserve layout invalidation and source bytes. Include validation for malformed configs and settings changes. Avoid feature/plugin sprawl. Final sub-scope to be approved after S4.

### S6 — UX & Visual Polish

Refine typography, spacing, file tree, tabs, table affordances, icons and branding (nxmd). Review keyboard workflows, accessibility and existing manual feedback. Keep native responsiveness and avoid unnecessary decoration. Scope/next release version to be agreed after S5; do not treat these as already approved features.

## Backlog and change control

The roadmap is the single planning authority; it is not an exhaustive bug tracker. Use [GitHub issues](https://github.com/nxway/nxmd/issues) or a maintained issue log linked from this file. Initial known candidates below are not independently revalidated findings on today's HEAD:

| Ref | Item | Disposition |
| --- | --- | --- |
| B01 | Undo history retains up to 256 full-text snapshots on main without a total byte budget | F4 measured the 256-snapshot cap and up to 294.1 MiB incremental private on the 1 MiB cell. Keep as size-dependent debt. [Results](docs/f4-resumed-audit-results.md) |
| B02 | External-byte verification on the workspace tick at two-second intervals | F4 confirmed full-byte reads scaled with eligible data and preserved conflict safety in the measured workloads. Retain the current protection. [Results](docs/f4-resumed-audit-results.md) |
| B03 | Remaining legacy edit paths / optional vendor overlays | Fix only demonstrated contract defects; otherwise backlog |
| B04 | First-frame-only GIF/WebP rendering, image paste selection, external file drop | UX / images backlog; reverify |
| B05 | Folder rename/move/delete, tab reordering, recent-vault picker | Product backlog; schedule after core workflow |
| B06 | Prior manual visual feedback (heading spacing, bullets, table controls, paragraph drag, dropdowns) | Reproduce on current build; prioritize later UX unless blocking |
| B07 | Clean-machine requirements, third-party notices, broader DPI/IME/OS coverage | F5 release gate and documented limits |
| B08 | P2 on `a19029a`. Denying replacement of portable session.json lets a tab close in memory while its old session survives restart. Applies to F4 lifecycle checkpoints. [Close and restart evidence](https://github.com/nxway/nxmd/actions/runs/46777441547/artifacts/15554194191) | Confirmed on `9c473f5` under transient and persistent reader denial, including unseeded restart and orderly exit. Open P2 limitation accepted for this F4 audit. Keep the latest unpublished session, safely retry where justified and provide an explicit orderly-close decision as follow-up. Observer qualification failed separately. [Diagnosis](docs/f4-b08-diagnosis.md). |

For each new issue, record ID, observed behavior, severity, reproduction/evidence, affected SHA, impacted milestone, decision and acceptance test. Do not mark an old finding fixed merely because code changed. Reverify current code before scheduling.

- **P0:** data loss/corruption, serious security or containment failure — stop affected work immediately, notify owner, fix/retest before resuming.
- **P1:** reproducible crash, broken essential workflow, serious unbounded resource growth or milestone-contract violation — block the affected milestone/release; prioritize minimal fix and regression.
- **P2:** localized defect, measurable noncritical degradation or maintainability issue — fix in current scope only if it blocks its acceptance; otherwise schedule.
- **P3:** cosmetic / optional improvement — backlog by default.

If a fix changes milestone scope/order, update this roadmap with the reason and owner decision before proceeding (or document an emergency interruption promptly). No silent scope creep. No unrelated branch merges. Resume the interrupted milestone once its blocker passes acceptance. Avoid indefinite broad audits after the foundation is accepted.

## Definition of done and working agreements

For each implementation milestone:

1. Read ROADMAP.md, AGENTS.md and applicable narrower instructions. Identify the active milestone, verify its prerequisites, acceptance criteria and branch heads, and choose one authorized task with an exact baseline and non-goals.
2. Reproduce issues on production paths when possible; make the smallest coherent change and keep independent storage and editor contracts intact.
3. Run relevant locked Rust tests, native Windows workflow(s), and targeted regressions. Use exact commit-linked results; distinguish actual test executions from old evidence and skipped/unavailable checks.
4. Report diff, SHA, tests/CI/artifacts, residual risk and PASS/CONDITIONAL PASS/FAIL. Independent acceptance is required for foundation milestones; later features get proportionate scoped review. Green CI alone is not acceptance.
5. Obtain explicit owner authorization for merge and for release publication. Verify resulting main and required post-merge checks. Update status, docs and evidence in the same milestone closure. Do not start the next milestone on your own.

Status vocabulary: PLANNED / ACTIVE / BLOCKED / ACCEPTANCE / MERGED / DONE. A candidate with passing CI is not MERGED; a merged branch with validation still pending is not DONE. Historical accepted stages remain closed unless a confirmed regression reopens them.

### F2 implementation findings

| Severity | Affected commit and reproduction | Impact and correction |
| --- | --- | --- |
| P1 | At `a5ce8b4`, the Windows ownership test opened its own portable root as a vault. [Failing Windows run](https://github.com/nxway/nxmd/actions/runs/46498491852) | The vault used a canonical path while the stored data root retained the caller’s spelling. Canonicalize both before the boundary check. Retain the original assertion and add Windows alternate-case and junction coverage. |

**F2-IA-01 · P1 · Original rejection** — On candidate `03f59ee0a78d3245c212a57b18225b1c4cdf3140`, allow file creation in `data/profile/recovery-v1` and deny child-directory creation before launch. The production executable opened the editor. It accepted an edit from `before` to `beforex`, then failed to checkpoint or save it. Close was vetoed. After forced termination, the original note reopened with zero drafts. Restoring directory creation let the same binary save `beforey`. This violates F2’s pre-edit recovery gate. Require a preflight that exercises the actual per-document recovery slot and checkpoint operations, then repeat the split-permission and writable controls. [Independent native Windows reproduction and receipt](https://github.com/nxway/nxmd/actions/runs/46512469954)

The correction creates an isolated slot directly in the recovery root, takes its production lease, checkpoints two generations, retires the record and verifies cleanup before opening the editor. Its reserved directory prefix keeps synthetic checkpoints outside draft discovery after process death. The Windows release workflow retains the split-permission reproduction and checks pending-draft preservation, restored editing and crash recovery. [Independent failure record](https://github.com/nxway/nxmd/blob/45f6c392bc497d34c731c4a84bbcb670e2fbbbc2/ROADMAP.md)

**F2-IA-01 · Closed by independent retest on 2026-12-01.** The fresh Windows job downloaded the original release artifact for `b4ba0b577860ec3a50e460189bc98c94715ea27c`. Its executable SHA-256 was `e105eedba475f24d79d57476f17d668e715cf038ad1a52bdd038df6ddd3bcd19`. The original rejection probe, with only its two provenance pins updated, saw startup refuse editing under the split NTFS permissions. After restoring directory creation it reopened `before` and saved `beforey`. In a second disposable installation the same binary preserved the original note and pending draft, left no extra slot or lease after two clean restarts, and recovered `beforeyz` after forced termination while the external version remained intact. [Fresh independent Windows runs and both receipts](https://github.com/nxway/nxmd/actions/runs/46527964271)

The startup path uses the production lease, checkpoint, replacement and retirement operations. The candidate’s Process Monitor capture shows two flushes and two publications to the same probe record. In a fresh Linux test, startup was killed after the first publication. Production discovery returned only the real user draft. A separate disposable control showed that the identical interrupted record was readable in an ordinary document slot. All 20 locked storage-library tests passed. The previous F2 containment, migration, ownership and footprint evidence remains applicable. A stopped preflight can leave an ignored directory. Startup verifies current storage capability, and later failures still require the runtime save and close protections. [Candidate Windows release and traces](https://github.com/nxway/nxmd/actions/runs/46522285750) · [Candidate native dialogs](https://github.com/nxway/nxmd/actions/runs/46524582664)

## Revision log

| Date | Revision | Change |
| --- | --- | --- |
| 2026-11-30 | 1 | Owner approved the milestone order, acceptance gates and change-control rules. Verified remote heads, release and CI evidence. F1 remains active pending final Stage 3 acceptance, authorized merge and main validation. |
| 2026-11-30 | 2 | Recorded governance adoption on main and the independent Stage 3 PASS at `0b1cdc3`. Stage 3 merge approval and post-merge CI remain open. |
| 2026-11-30 | 3 | Closed F1 after the authorized Stage 3 merge at `b907631` passed [Windows validation](https://github.com/nxway/nxmd/actions/runs/46484391514) and [native dialog validation](https://github.com/nxway/nxmd/actions/runs/46486860436). F2 remains planned. |
| 2026-11-30 | 4 | Owner authorized F2 on its dedicated branch from `7d4f6b5bad05eb145c727f89445bbcdee2457a95`. Independent acceptance and merge approval remain required. |
| 2026-12-01 | 5 | Recorded independent F2 FAIL on the review branch. F2 is blocked by F2-IA-01 pending correction and retest. F1 is closed and F3 remains planned. |
| 2026-12-01 | 6 | Submitted the F2-IA-01 startup correction and retained its original Windows reproduction. Independent retest and merge authorization remain open. |
| 2026-12-01 | 7 | Recorded final independent F2 PASS on `b4ba0b5` and closed F2-IA-01. Merge authorization and post-merge Windows validation remain pending. F3 remains planned. |
| 2026-12-01 | 8 | Closed F2 after the authorized fast-forward from `7d4f6b5` to `7f4d1ad`. Verified package provenance, the recovery startup regression and native dialogs on main. [Main Windows release](https://github.com/nxway/nxmd/actions/runs/46528900987) · [Main native dialogs](https://github.com/nxway/nxmd/actions/runs/46531272835) |
| 2026-12-01 | 9 | Owner authorized F3 from the verified F2 closure. Port responsive table sizing within the accepted editor contracts. |
| 2026-12-01 | 10 | Recorded independent F3 FAIL on `daf5b20`. F3-IA-01 and F3-IA-02 block integration pending correction and independent retest. |
| 2026-12-01 | 11 | Submitted the scoped F3-IA-01 and F3-IA-02 corrections for independent retest. Both findings remain open. |
| 2026-12-01 | 12 | Independent corrective retest passed on `adfb323`. Closed F3-IA-01 and F3-IA-02. F3 awaits merge authorization and post-merge validation. |
| 2026-12-01 | 13 | Closed F3 after the authorized fast-forward and successful validation of `13906bc` on main. [Integrated Windows release](https://github.com/nxway/nxmd/actions/runs/46637610262) · [Integrated native dialogs](https://github.com/nxway/nxmd/actions/runs/46640149528) |
| 2026-12-01 | 14 | Activated F4 preparation on the verified F3 closure baseline. Submitted the inventory, workload and budget proposals for owner approval before measurement. |
| 2026-12-01 | 15 | Recorded owner authorization and the five supplementary measurement requirements before starting the Windows pilot. |
| 2026-12-01 | 16 | Blocked F4 on F4-RS-01 after two independent native reproductions. Stopped the affected workload at the approved gate. |
| 2026-12-01 | 17 | Recorded the stopped-audit report, completed unaffected controls and open budgets. F4 remains BLOCKED on F4-RS-01. |
| 2026-12-01 | 18 | Owner authorized F4-RS-01 correction and targeted verification. F4 remains BLOCKED pending results and independent acceptance. |
| 2026-12-01 | 19 | Recorded partial correction e7e37df, two successful original replays, repeated stress failure and the layout ownership approval gate. F4 remains BLOCKED. |
| 2026-12-01 | 20 | Approved bounded glyph ownership and collector correction against e691f82 before implementation. |
| 2026-12-01 | 21 | Recorded measured glyph sharing, successful owner retirement and the remaining distinct-content failures on a19029a. F4 stays BLOCKED. |
| 2026-12-02 | 22 | Recorded scoped F4-RS-01 diagnosis, native rapid input finding F4-IN-01 and session backlog item B08. Proposed layout scope awaits owner approval. |
| 2026-12-02 | 23 | Owner authorized exact immutable layout-block reuse and bounded input-order diagnosis. Production input correction and B08 changes require separate authorization. Both P1 findings remain open. |
| 2026-12-02 | 24 | Submitted immutable grid layouts at `73b253e` with the frozen matrix verified. Captured the F4-IN-01 failing dispatch sequence. Independent retest and backend scope approval remain open. |
| 2026-12-02 | 25 | Owner authorized bounded Windows dispatch correction for F4-IN-01 and integrated validation before independent retest. |
| 2026-12-02 | 26 | Submitted the integrated dispatch and layout correction on `ad24c14` with original and corrected native traces, the complete frozen matrix and both dialog outcomes. Both P1 findings await independent acceptance. |
| 2026-12-02 | 27 | Independent PASS for F4-IN-01 and F4-RS-01 at `ad24c14`. Closed both findings and paused F4 for the owner’s decision on the outstanding W2–W6 audit. |
| 2026-12-02 | 28 | Recorded owner authorization before resuming the outstanding audit on the accepted `ad24c14` package under the frozen plan. |
| 2026-12-02 | 29 | Reproduced F4-LC-01 on all three accepted-package W2 launches. Withheld dependent soaks and opened focused resource attribution. |
| 2026-12-02 | 30 | Recorded the resumed audit recommendation, isolated F4-LC-01 to recovery-window use, and withheld both continuous soaks at the failed W2 gate. F4 awaits owner review. |
| 2026-12-02 | 31 | Owner authorized focused F4-LC-01 diagnosis, a demonstrated teardown correction and lifecycle retest. |
| 2026-12-02 | 32 | Submitted F4-LC-01 for independent retest and separated the native folder-picker handle finding F4-LC-02. F4 remains BLOCKED. |
| 2026-12-02 | 33 | Owner authorized independent corrective acceptance of F4-LC-01 and diagnostic attribution of F4-LC-02. |
| 2026-12-02 | 34 | Closed F4-LC-01 after independent corrective acceptance. Recorded F4-LC-02 shell/STA attribution and proposed picker correction for owner decision. W2 remains blocked. |
| 2026-12-02 | 35 | Owner authorized bounded persistent STA picker correction and frozen W2 retest. |
| 2026-12-02 | 36 | Submitted bounded picker ownership on `00c1a07`; recorded corrected named-directory behavior and reproducible standard-token Section growth on both backends. F4-LC-02 remains open and W2 remains blocked. |
| 2026-12-02 | 37 | Authorized independent named-directory acceptance and one bounded standard-account Section investigation. F4 remains BLOCKED. |
| 2026-12-02 | 38 | Closed the original F4-LC-02 directory finding after independent acceptance. Documented a supported folder-picker option for the separate W2 Section failure and requested owner approval. |
| 2026-12-02 | 39 | Owner authorized the bounded Open Vault correction and frozen W2 retest. |
| 2026-12-02 | 40 | Submitted the folder-only shell history correction, verified portable recents and recorded the frozen mixed W2 handle failure. F4 remains BLOCKED for independent review. |
| 2026-12-02 | 41 | Independently accepted the Open Vault Section correction and recorded the conditional W6 execution-order authorization. W2 remains under investigation. |
| 2026-12-02 | 42 | Recorded the satisfied prerequisites and owner-authorized execution-order exception before starting diagnostic W6. Preserved the incomplete standard-account control and B08 observation. |
| 2026-12-03 | 43 | Recorded independent Open Vault PASS, the bounded W2 proposal, one complete four-hour standard-account soak and the hosted B08 interruption. F4 remains BLOCKED for owner decision. |
| 2026-12-03 | 44 | Recorded the scoped W2 decision, retained the completed standard-account W6 run and authorized B08 diagnosis before execution. |
| 2026-12-03 | 45 | Recorded B08 rename attribution, actual stale restart, observer qualification and its hosted limitation. Held the remaining hosted W6 pending independent disposition. |
| 2026-12-03 | 46 | Recorded independent observer qualification, bounded B08 assessment and conditional hosted W6 authorization before execution. |
| 2026-12-03 | 47 | Accepted the bounded open B08 product disposition. Recorded independent observer false positives, complete native controls and withheld hosted W6. |
| 2026-12-03 | 48 | Authorized the full-session audit predicate, independent retest and conditional hosted soak before execution. |
