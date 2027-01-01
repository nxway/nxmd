# NXMD · Product and engineering roadmap

Maintenance revision 196 · 1 January 2027 · [Engineering index](docs/README.md) · [Backlog and risk ledger](docs/backlog.md)

**SEC-01 · ACTIVE.** Owner authorized a focused dependency correction on the reviewed exFAT and icon build, a fresh Windows x64 package and independent verification. Start from [the failed audit](docs/external-drive-checks.md) at `d683db7`. Keep application behavior, packaging and validation policy intact. Require a clean vulnerability and unsoundness audit, locked tests, authenticated Windows controls including footprint and dialogs, and resource checks. Retain all other holds. No integration or publication authority.

**External drives and Windows icons · scoped review passed, dependency audit failed.** The owner requested [additional resource and security checks](docs/external-drive-checks.md). All ten Windows jobs passed. Keep the candidate in development pending dependency review and retest. No change to main, release status or integration authority.

r193 authorized the focused corrections and adjacent tests from `a2bd9d3`. [Independent review](docs/external-drive-independent.md) passed `8ebdf63` on `fix/exfat-vault-and-icons`. [Windows x64 development ZIP](https://github.com/nxway/nxmd/actions/runs/52765037651/artifacts/18246189149) · [Evidence and limitations](docs/external-drive.md). Main and the published beta are unchanged.

**Sprint 7 · DONE · [Everyday Markdown editing](docs/s7-plan.md).** r190 authorized direct Markdown file opening, single-owner routing, in-note Replace, certificate renewal and gated integration from `487c957`. r191 recorded [independent PASS](docs/s7-independent.md) on `7d031b2`. r192 closes the [integrated build](docs/s7-validation.md#integrated-build) after fresh validation and independent verification. [Guide](docs/everyday.md) · [Windows x64 development ZIP](https://github.com/nxway/nxmd/actions/runs/52653458239/artifacts/18200631896). The public release and all unrelated holds are unchanged.

**[NXMD 0.5 Beta](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta) · PUBLISHED · Windows x64 prerelease.** r184–187 cover [preparation](docs/beta/validation.md), [native presentation](docs/beta/gallery.md) and [independent acceptance](docs/beta/independent.md). r188 approved integration of `4b12955` and publication of the original ZIP. r189 records [independent public verification](docs/beta/publication.md) and the [release record](docs/windows-release.md#publication). The repository About edit still requires administrative access. No new milestone, risk exception or change to existing holds.

**Sprint 5 · DONE within the authorized scope.** [Settings guide](docs/s5-settings.md) · [Independent verification](docs/evidence/s5/integrated.md).

**[Sprint 6](docs/s6.md) · DONE.** [Windows development ZIP](https://github.com/nxway/nxmd/actions/runs/50862510121/artifacts/17464774573) · [Engineering record](docs/s6-acceptance.md#integrated-build) · [Independent verification](docs/evidence/s6/integrated.md). The workspace holds below are independent.

**[Document viewport](docs/viewport-gdi.md) · INTEGRATED, closure BLOCKED.** The archived Windows package completed its functional gates. The [independent GDI review](docs/evidence/viewport/gdi-review.md#final-host-and-verdict) could not attribute the original growth. Hold closure and dependent integration.

**[Committed caret restoration](docs/document-caret.md) · DONE. [CARET-IA-01](docs/windows-move-safety.md#integrated-main) · CLOSED.** Independent candidate and integrated checks passed. The viewport hold survives independent maintenance. This is the single planning authority.
The [administrative and CI phase](docs/repository.md#r156-verification) is complete. New feature scope still requires owner authorization.
The [complete revision 152](ROADMAP-152.md) preserves the decision history, failed runs, review links and original requirements.
Branch-local revision numbers can overlap. Use the commit and the branch to identify a decision.

**r182–183 · [Performance and efficiency](docs/efficiency.md#results) · DONE.** Independent PASS, fast-forward and integrated validation on [3085097](https://github.com/nxway/nxmd/commit/308509763f63e8e81b9b9ce21e89a10ef72b608f). Compound-input CPU, local Undo storage, long-line selection, animation, background watches, search and document padding focus. EFF-IA-01 closed. Keep [monitoring and limits](docs/backlog.md). Further work requires owner direction.

## Direction

Your notes. Your files. Your machine. Build a fast native Rust/GPUI editor for local Markdown vaults, primarily on Windows 10/11 x64.
Prioritize predictable editing, navigation and recovery ahead of feature breadth.
No browser UI, required account, cloud, background service or network loader.

- Keep Markdown authoritative. Preserve exact source, committed edits, selection, Undo and IME boundaries. Never serialize a preview back into a note.
- Reuse the live editor, revision-bound locations and compatible layout geometry. Reject stale work across tab, document and vault lifetimes.
- Keep writes within the [portable ownership boundary](docs/portable.md). No application-owned profile or registry writes in normal operation.
  Account for OS activity explicitly. Preserve containment, no-clobber checks, conflicts, leases, checkpoints and close vetoes.
- Use one session publisher. Require safe rejection, explicit consent and exact backup protection for incompatible upgrades.
- Preserve the [visual system](docs/s5-visual-foundation.md), responsive tables and [F4 monitoring conditions](docs/backlog.md#runtime-monitoring).
  Do not lower a safety, functional, memory or attribution gate to get a green result.

## Accepted baseline

| Scope | Last accepted state |
| --- | --- |
| Main entering consolidation | [748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18](https://github.com/nxway/nxmd/commit/748928160f6d6c7f4bf2d5b7c6f491b39cdd5b18), Explorer closure |
| Validated caret and Move baseline | [0239c2301da831cd9a5a9533caf7d5610f9ae757](docs/windows-move-safety.md#integrated-main), Windows x64 [test artifact 16880470113](https://github.com/nxway/nxmd/actions/runs/49539334830/artifacts/16880470113) |
| Validated S5 integration | [30d9d52](docs/s5-completion.md#integrated-build) · [Windows x64 development artifact 17439781793](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17439781793) |
| Validated S6 integration | [c11f895](https://github.com/nxway/nxmd/commit/c11f89509a0046f52f94603afe9956ed5de67843) · [Windows x64 development artifact 17464774573](https://github.com/nxway/nxmd/actions/runs/50862510121/artifacts/17464774573) · [SHA-256](docs/s6-acceptance.md#integrated-build) |
| Efficiency integration | [3085097](docs/efficiency.md#results) · [Windows x64 development artifact 17603374031](https://github.com/nxway/nxmd/actions/runs/51190120602/artifacts/17603374031) · [Independent review](docs/evidence/efficiency/acceptance.md) |
| Sprint 7 integration | [93639a2](https://github.com/nxway/nxmd/commit/93639a2ea93529956c9f9c23b691bc33bef548bf) · [Checksums and post-integration results](docs/s7-validation.md#integrated-build) |
| Public download | [NXMD 0.5 Beta](https://github.com/nxway/nxmd/releases/download/v0.5.0-beta/nxmd-0.5-beta-windows-x64.zip) from [442a9de](https://github.com/nxway/nxmd/commit/442a9de2110228f7edb67f953f91d04af7d1cb40) · [SHA-256](https://github.com/nxway/nxmd/releases/download/v0.5.0-beta/SHA256SUMS.txt) |
| Previous prerelease | [v0.4.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) from [e510d16](docs/release04-validation.md), CONDITIONAL PASS |

The 0.4 alpha predates S5.1, B08, protected Explorer restoration, B13, persistent carets and the Windows Move correction.
The [two executable-specific footprint decisions](docs/backlog.md#footprint-exceptions) leave those recordings UNVERIFIED. Neither transfers to another build.

## Milestones

DONE means accepted, integrated and validated within scope. A CONDITIONAL PASS retains its exact owner-approved limits.
BLOCKED requires evidence or a decision. DEFERRED means deliberately set aside. PLANNED conveys no implementation authority.
ACTIVE, ACCEPTANCE and MERGED distinguish work in progress, independent review and integration awaiting verification.

| Milestone | State and evidence |
| --- | --- |
| S1–S3 | DONE · [Images and Explorer](docs/images.md), [Live Preview and selection](docs/live-preview.md), [reliability](docs/reliability.md) |
| F1–F3 | DONE · [Committed edits, layout and navigation](docs/architecture.md), [portable storage](docs/portable.md), responsive tables |
| F4 | DONE · owner CONDITIONAL PASS on the measured package, including [both uninterrupted four-hour runs](docs/f4-hosted-completion.md) |
| F5 | DONE · [v0.3.0-alpha Foundation](docs/foundation-alpha.md) published |
| S4.1–S4.5 | DONE · [Quick Open, Find, Vault Search, local links and history](docs/README.md#search-and-navigation) |
| PERF-01 / PERF-02 | DONE · compact decorations / exact row capacity, the latter with [conditional integrated clearance](docs/perf02-integration.md) |
| S5.1 | DONE · [approved branding, three palettes and status alignment](docs/s5-visual-independent.md) |
| B08 | CLOSED · [independent main PASS](docs/b08-integration.md), latest workspace publication and explicit close decisions |
| Per-vault Explorer | CLOSED · [validated migration, tree state, downgrade refusal and independent main PASS](docs/explorer-integration-review.md) |
| B13 | CLOSED · [responsive catalog retirement](docs/b13-catalog-retirement.md), independent PASS and verified integration |
| Document caret | DONE · [protected session v4](docs/document-caret.md), [Windows Move correction and integrated PASS](docs/windows-move-safety.md#integrated-main) |
| Document viewport | BLOCKED after integration · [candidate PASS](docs/document-viewport.md#independent-acceptance) · [original failure](docs/document-viewport.md#post-integration-hold) · [continuation PASS](docs/document-viewport.md#bounded-continuation) · [GDI hold](docs/viewport-gdi.md#disposition) |
| H01 and H02 | CLOSED · [Trash image activation and Windows development guides](docs/h01-h02.md) |
| Main window | BLOCKED · physical display evidence outstanding |
| Sprint 5 completion | DONE · [Settings, Custom, editor appearance and image destinations](docs/s5-completion.md). IA-01 through IA-05 CLOSED |
| PERF-03 | DEFERRED · native acceptance incomplete, no automatic resumption |
| Sprint 6 | DONE · [Everyday editing, animated media, tabs and Explorer](docs/s6.md) · [Evidence](docs/s6-acceptance.md) |

## Decisions and work order

**r178 · [S5 completion](docs/s5-completion.md).** r176 authorized a single campaign on `4843fdc` using [reviewed Settings](https://github.com/nxway/nxmd/tree/d60cca44554cbc0d66584c9533cdbae77d391a2e). r177 preserved the first rejection and submitted corrections. Independent review passed `25d54c3` and integrated the same tree. Locked suites, authenticated Windows packages, default footprint, separate transfer checks, native controls and dialogs passed. No exception or public release.

**[H01 and H02](docs/h01-h02.md#integrated-package) · CLOSED.** Integrated product `c002deb` retains its functional acceptance. [Original failure, continued aggregate and exact-package dialogs](docs/evidence/maintenance/footprint.md#historical-results-and-their-limits) remain separate from the [corrected acquisition](docs/evidence/maintenance/footprint.md#one-corrected-acquisition).

r174 authorized a validation-only correction against `1e7dffa`. r175 records [independent PASS](docs/evidence/maintenance/footprint-review.md) on observer `752b6d5` and the original integrated [package](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17368107514). Both recordings now require indexed readiness, lifecycle, progress and terminal evidence under the unchanged destination policy. No rebuild or waiver. The viewport and dependent integration holds remain in force. That authorization ended with closure.

**1. Main window.** Arrange the [physical mixed-DPI review](docs/backlog.md#main-window) or leave this candidate parked.
Explorer and committed caret restoration are closed. Before any window integration reconcile the parked v3 candidate with main’s protected v5 session.
Require real display crossings, topology and work-area changes, unseeded restart and independent clearance.
Simulated displays and single-monitor hosted results cannot close this gate.

**2. Settings and Custom · DONE.** Owner approval superseded native path selection for theme transfers alone. Keep [in-app JSON exchange](docs/s5-settings.md), protected preferences, all 61 roles and preview retirement after final close approval. Preserve [prior Shell failures and 476 + 24 observations](docs/backlog.md#settings-and-custom). No wider picker change or policy exception.

**3. Viewport restoration · BLOCKED after integration.** Committed caret restoration is complete. Preserve the [original Move failure](docs/evidence/caret/verdict.md), interim failures and [independent acceptance](docs/windows-move-safety.md#independent-correction-review).
r165 authorizes the [viewport package](docs/document-viewport.md) on 93c19da. Require independent pre-implementation design review, strict v5 consent and downgrade proof, compatible row placement with caret priority, native frame comparisons, locked suites, exact-package default footprint, dialogs and independent acceptance. Only the reviewer may integrate on unconditional PASS. Validate the integrated package before closure.
r166 submits [ba7e6f6](docs/document-viewport.md#candidate-and-scope) with [validation receipts](docs/document-viewport.md#validation-receipts). r167 records [independent candidate PASS](docs/document-viewport.md#independent-acceptance) and integration. Keep closure on hold until the new main package passes its own locked tests, Windows controls, default footprint, dialogs and independent verification.
r168 holds [770f35a](docs/document-viewport.md#integrated-main) after [VIEWPORT-VAL-01](docs/document-viewport.md#post-integration-hold). The 13 dedicated controls and default footprint passed. The first 850 px table frame lacked required borders. The owner authorized the bounded continuation recorded below. Preserve the first failure and require independent verification before closure.
r169 records the owner-authorized [bounded continuation](docs/document-viewport.md#bounded-continuation). The first white frame remains unexplained. All outstanding Windows gates passed. [Independent verdict BLOCKED](docs/evidence/viewport/val01-review.md) on +10 GDI per matched pair. The owner subsequently authorized bounded attribution only.
r170 records [VIEWPORT-VAL-02](docs/viewport-gdi.md). Both builds plateaued at 78 on 26100.33828. No complete comparison on the original image, no reliable class census and no justified product correction. [Owner decision](docs/viewport-gdi.md#disposition) · the S5 mandate permitted targeted comparison on a verified matching host. Comparable object attribution remains unavailable, so further work stays deferred. No waiver.
Use [workspace research](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md#caret-and-viewport-restoration) as input. Validate document identity and revision before applying offsets. Wait for compatible geometry and let explicit input win.
Preserve existing tabs, recents, sidebar and folder state, handle stale paths and old sessions, and measure startup impact.
Require clean restart and vault isolation without changing note bytes, Undo or recovery. Reserve the parked v3 contract. Carry window metadata without applying it.
Selection and Undo persistence are outside this proposal.

**4. r179 · Sprint 6 authorization.** Owner authorized one coordinated campaign on [f7b1013](https://github.com/nxway/nxmd/commit/f7b101302759e737161c6bdf64acbd5122de1015) on `feature/s6-completion`. Improve source-preserving writing, lists, caret visibility on resize, contextual table and block actions, animated GIF/WebP and selection paste, tab management, Explorer folder operations and recents, explicit web links, keyboard access and visual feedback across all presets and Custom.
Require independent folder safety review, exact source and workspace checks, bounded resource ownership and comparison against S5. Retain the original gates, locked suites, authenticated Windows controls, permanent footprint observer, standalone dialogs, actual visual comparisons, end-to-end workflows and independent acceptance. Only the independent reviewer may integrate an unconditional PASS. Verify the resulting main package before closure. Keep unrelated holds, no publication or search-and-replace.

r180 · [S6 candidate](docs/s6-acceptance.md) `57ab400` received [independent acceptance](docs/evidence/s6/independent.md). r181 · The reviewer integrated [`c11f895`](https://github.com/nxway/nxmd/commit/c11f89509a0046f52f94603afe9956ed5de67843). Locked suites, [Windows, footprint, native workflows and dialogs](docs/s6-acceptance.md#integrated-build) passed on main. [Independent verification](docs/evidence/s6/integrated.md) covers closure. Keep earlier failures and holds separate. No public release.

**5. NXMD 0.5 Beta.** Prepare the unsigned candidate. Only the owner may authorize integration, tagging and public distribution.
Check the locked build, functional and storage coverage, native runtime, footprint, redistribution notices, upgrade and rollback.
Authenticate the tested ZIP, EXE, stamp, annotated source tag and published downloads. Preserve prior releases.

[Windows CI](docs/repository.md#windows-ci) is DONE. Independent review and post-integration validation passed. Native and footprint checks use the same authenticated package and run separately. Standalone dialogs remain mandatory.
Historical observations enter scheduling through the ledger. They do not automatically block unrelated work.

## Reactivation conditions

The earlier [performance program](docs/performance-program.md) has no automatic progression. The bounded r182 work is complete.
Keep all [measured limits, experiments and failures](docs/performance-program-report.md). Only renewed owner direction can restart production.
For PERF-03 retain the frozen gates and all 13 resource flags.

1. Qualify Windows launch and persisted disposable-vault identity on both packages.
2. Match viewport, pointer, DPI, focus and decoded images. Verify all nine coordinates exactly in ordinary and hovered states.
3. Complete counterbalanced clipboard pairs with exact source and end-to-end timings, separately observing dispatch, publication and readback.
4. Resolve deviations under the original scorer. Have a separate engineer reproduce critical measurements and review the flags.
5. Require independent PASS, default footprint and post-integration validation. No broader representation work is implied.

## Acceptance and change control

- Follow [AGENTS.md](AGENTS.md). Verify refs, prerequisites, scope and non-goals before work. Normally keep one active production milestone.
- Stage 1 submits an exact candidate, evidence, limitations and applicable locked, packaged Windows and focused regression results.
- Stage 2 requires a different reviewer, substantive engineering and native functional acceptance, and an explicit verdict.
  Physical owner testing is optional unless specifically required. Critical architecture, storage, recovery and runtime work keep stricter gates.
- An independent PASS permits integration only with explicit owner authority, which may be granted in advance.
  Verify ancestry and accepted content, revalidate integrated main and authenticate its own executable before DONE.
- Return blocking defects, FAIL, unresolved material deviations and conditional risk decisions to the owner.
  Preserve first failures and distinguish continuations, skipped controls and historical receipts from fresh evidence.
- Use [severity and interruption rules](docs/backlog.md#change-control). Change scope or order only by owner decision.
  Reopen a closed finding only on demonstrated regression. Each new feature and publication requires explicit authorization.

## Revision record

r156 records [Windows CI verification](docs/repository.md#r156-verification). r155 [closed housekeeping](docs/repository.md#final-housekeeping--closed) after the 29 r154 and 11 final retirements. The 56-tip archive remains available.
Main r153 replaced the operational log with current decisions. [Revision history through r152](ROADMAP-152.md#revision-log) remains intact.
Record each subsequent decision in its affected row or section with an evidence link and revision. Keep detailed receipts with the work.
