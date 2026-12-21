# NXMD · Product and engineering roadmap

Maintenance revision 177 · 21 December 2026 · [Engineering index](docs/README.md) · [Backlog and risk ledger](docs/backlog.md)

**[Document viewport](docs/viewport-gdi.md) · INTEGRATED, closure BLOCKED.** The archived Windows package completed its functional gates. The [independent GDI review](docs/evidence/viewport/gdi-review.md#final-host-and-verdict) could not attribute the original growth. Hold closure and dependent integration.

**[Committed caret restoration](docs/document-caret.md) · DONE. [CARET-IA-01](docs/windows-move-safety.md#integrated-main) · CLOSED.** Independent candidate and integrated checks passed. The viewport hold survives independent maintenance. This is the single planning authority.
The [administrative and CI phase](docs/repository.md#r156-verification) is complete. New feature scope still requires owner authorization.
The [complete revision 152](ROADMAP-152.md) preserves the decision history, failed runs, review links and original requirements.
Branch-local revision numbers can overlap. Use the commit and the branch to identify a decision.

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
| Validated product | [0239c2301da831cd9a5a9533caf7d5610f9ae757](docs/windows-move-safety.md#integrated-main), Windows x64 [test artifact 16880470113](https://github.com/nxway/nxmd/actions/runs/49539334830/artifacts/16880470113) |
| Public download | [v0.4.0-alpha](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha) from [e510d16](docs/release04-validation.md), CONDITIONAL PASS |

The public prerelease predates S5.1, B08, protected Explorer restoration, B13, persistent carets and the Windows Move correction.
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
| Sprint 5 completion | ACCEPTANCE · Settings, Custom, editor appearance and attachment destinations. IA-01 and IA-02 CLOSED |
| PERF-03 | DEFERRED · native acceptance incomplete, all performance production suspended |
| Remaining workspace / S5 / S6 | PLANNED · sequence below, with no release date or version commitment |

## Decisions and work order

**r177 · [S5 review](docs/s5-completion.md).** First build rejected. Check corrected focus, keyboard selection, narrow layout and scroll ownership on the new package. Preserve the original receipts and both independent workspace holds.

**r176 · Owner-authorized S5 completion campaign.** Start on `4843fdc` and reconcile [reviewed Settings](https://github.com/nxway/nxmd/tree/d60cca44554cbc0d66584c9533cdbae77d391a2e). Replace only theme transfer dialogs with local GPUI paths. Require 61 roles, protected preferences, live typography and spacing, four safe attachment destinations and coexistence with protected v5 workspace, preview and close decisions. Preserve existing behavior and bytes by default.

Require locked suites, authenticated Windows x64, actual visual and interaction checks, portable footprint including the corrected observer, standalone dialogs, independent acceptance and integrated-package verification. Only the reviewer may integrate after unconditional PASS where existing holds permit. No exception, S6, performance development or release. Matching-host viewport attribution only where verifiable. Keep window placement isolated pending physical evidence.

**[H01 and H02](docs/h01-h02.md#integrated-package) · CLOSED.** Integrated product `c002deb` retains its functional acceptance. [Original failure, continued aggregate and exact-package dialogs](docs/evidence/maintenance/footprint.md#historical-results-and-their-limits) remain separate from the [corrected acquisition](docs/evidence/maintenance/footprint.md#one-corrected-acquisition).

r174 authorized a validation-only correction against `1e7dffa`. r175 records [independent PASS](docs/evidence/maintenance/footprint-review.md) on observer `752b6d5` and the original integrated [package](https://github.com/nxway/nxmd/actions/runs/50630096172/artifacts/17368107514). Both recordings now require indexed readiness, lifecycle, progress and terminal evidence under the unchanged destination policy. No rebuild or waiver. The viewport and dependent integration holds remain in force. That authorization ended with closure.

**1. Main window.** Arrange the [physical mixed-DPI review](docs/backlog.md#main-window) or leave this candidate parked.
Explorer and committed caret restoration are closed. Before any window integration reconcile the parked v3 candidate with main’s protected v5 session.
Require real display crossings, topology and work-area changes, unseeded restart and independent clearance.
Simulated displays and single-monitor hosted results cannot close this gate.

**2. S5.2.** The active campaign supersedes the [theme dialog constraint](docs/backlog.md#settings-and-custom) only for theme transfers.
Preserve the other native dialogs and all 476 primary and 24 supplemental observations. Validate [GPUI path entry](docs/s5-settings.md) independently. No waiver or new Shell experiment.
Reconcile with the accepted publisher and retire previews only after final close acceptance.

**3. Viewport restoration · BLOCKED after integration.** Committed caret restoration is complete. Preserve the [original Move failure](docs/evidence/caret/verdict.md), interim failures and [independent acceptance](docs/windows-move-safety.md#independent-correction-review).
r165 authorizes the [viewport package](docs/document-viewport.md) on 93c19da. Require independent pre-implementation design review, strict v5 consent and downgrade proof, compatible row placement with caret priority, native frame comparisons, locked suites, exact-package default footprint, dialogs and independent acceptance. Only the reviewer may integrate on unconditional PASS. Validate the integrated package before closure.
r166 submits [ba7e6f6](docs/document-viewport.md#candidate-and-scope) with [validation receipts](docs/document-viewport.md#validation-receipts). r167 records [independent candidate PASS](docs/document-viewport.md#independent-acceptance) and integration. Keep closure on hold until the new main package passes its own locked tests, Windows controls, default footprint, dialogs and independent verification.
r168 holds [770f35a](docs/document-viewport.md#integrated-main) after [VIEWPORT-VAL-01](docs/document-viewport.md#post-integration-hold). The 13 dedicated controls and default footprint passed. The first 850 px table frame lacked required borders. Request owner disposition on bounded same-package diagnosis, outstanding checks and standalone dialogs. Preserve the first failure and require independent verification before closure.
r169 records the owner-authorized [bounded continuation](docs/document-viewport.md#bounded-continuation). The first white frame remains unexplained. All outstanding Windows gates passed. [Independent verdict BLOCKED](docs/evidence/viewport/val01-review.md) on +10 GDI per matched pair. The owner subsequently authorized bounded attribution only.
r170 records [VIEWPORT-VAL-02](docs/viewport-gdi.md). Both builds plateaued at 78 on 26100.33828. No complete comparison on the original image, no reliable class census and no justified product correction. [Owner decision](docs/viewport-gdi.md#disposition) · further attribution deferred pending a matching environment and separate authorization. No waiver.
Use [workspace research](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md#caret-and-viewport-restoration) as input. Validate document identity and revision before applying offsets. Wait for compatible geometry and let explicit input win.
Preserve existing tabs, recents, sidebar and folder state, handle stale paths and old sessions, and measure startup impact.
Require clean restart and vault isolation without changing note bytes, Undo or recovery. Reserve the parked v3 contract. Carry window metadata without applying it.
Selection and Undo persistence are outside this proposal.

**4. Settings and UX.** Validate typography, spacing and attachment preferences together with the reconciled Settings base.
Keep malformed configuration protected and live edits intact. Scope S6 after S5, covering keyboard access, accessibility,
file tree, tabs, table affordances, icons and visual feedback within the approved design. Search-and-replace needs separate scope.

**5. Next alpha.** Agree scope, holds, version and release authority separately. Ship only accepted work.
Check the locked build, functional and storage coverage, native runtime, footprint, redistribution notices, upgrade and rollback.
Authenticate the tested ZIP, EXE, stamp, annotated source tag and published downloads. Preserve prior releases.

[Windows CI](docs/repository.md#windows-ci) is DONE. Independent review and post-integration validation passed. Native and footprint checks use the same authenticated package and run separately. Standalone dialogs remain mandatory.
Historical observations enter scheduling through the ledger. They do not automatically block unrelated work.

## Reactivation conditions

The [performance program](docs/performance-program.md) remains suspended, including earlier automatic progression.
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
