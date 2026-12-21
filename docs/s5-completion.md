# Sprint 5 · coordinated acceptance

[Guide](s5-settings.md) · [Roadmap](../ROADMAP.md) · [Issue ledger](backlog.md#settings-and-custom)

## Scope and separation

The owner authorized Settings, Custom, editor appearance and image destinations on [4843fdc](https://github.com/nxway/nxmd/commit/4843fdcc82faad25e38fe8ccd6b95d0698602a2b). The implementation ports the [reviewed Settings work](https://github.com/nxway/nxmd/tree/d60cca44554cbc0d66584c9533cdbae77d391a2e), leaving that branch's validation jobs and experiments isolated. The palette module matches that tree. It retains all 156 built-in values across three presets and exposes 61 independent roles. The application version remains the development baseline. Identify a build by its commit and digest.

The old Shell transfer controls remain rejected. See the [historical failures and 476 + 24 observations](backlog.md#settings-and-custom). The owner superseded the native dialog requirement for **theme JSON only**. Custom now accepts a path in a GPUI field. The system Open Vault, note and recovery dialogs retain their existing contract. No Windows policy, registry repair, allowance change or historical exception is involved.

Preferences have an independent commit boundary. The session still has one publisher. Opening Settings interrupts active restoration and pending Vault Search activation. The original revision, editor, caret owner, scroll and compatible view anchor guard close and Cancel. A workspace close veto keeps the draft alive. Final acceptance retires it, including in any surviving review windows. Committed style changes invalidate incompatible shape and presentation inputs in the same editor. The existing navigation geometry and the v5 default compatibility key remain authoritative.

## First development build

[0ceafea](https://github.com/nxway/nxmd/commit/0ceafeabd85362385217e24ba9c18bbb4c79d27f) · [Windows](https://github.com/nxway/nxmd/actions/runs/50794049654) · [desktop controls](https://github.com/nxway/nxmd/actions/runs/50795578587)

The first locked Linux run on this commit passed 418 test executions with four explicit measurement exclusions. The initial local development run exposed a test macro collision, then two new tests that bypassed Editor section initialization. Both issues were corrected before this build. The initial Windows archive is artifact 17434193592, ZIP `89ff03f643f16a284adf2f2887933653c734788748794ea36e161a4695d4e015`, EXE `d7bc95a606177b0aab7460577f4f6c42b361ccc11aaa4aba0413b639f3ee2cab`. Its default trace qualified and the retained originals verified offline. This result identifies this binary alone.

**Independent engineering REJECT.** Ten additional probes passed, including syntax and storage refusals, editor layout equivalence across nine transitions, and B08 decisions. The following three defects reproduced. The review also called out an offscreen caret after committing a large reflow.

| Finding | Original behavior | Correction and regression |
| --- | --- | --- |
| S5-IA-03 | A close veto selected a conflicting background note. Dismissing Settings gave focus to a dormant editor. The next keystroke was lost. | Revalidate focus against active fields. Check both Escape and Save, the next edit, external bytes and the other note. |
| S5-IA-04 | With 380 px Explorer and a 488 px client, 96 px padding pushed the caret beyond the right edge. | Let custom margins yield to the available width while preserving the stored preference. Verify the first glyph and caret after typing. |
| S5-IA-05 | At document end, previewing 12 px and returning to 18 px before Save shifted the view by 915 px. | Restore the owned offset when leaving preview. On committed reflow, only a previously visible, still-owned, focused endpoint may request bounded following. Check both visible and deliberately scrolled-away cases. |

Keyboard controls additionally cover the named swatches, reset actions, picker channels and scrolled focus. An early reverse-Tab test found a double registration of one text field's focus handle. Only the editor participates in traversal. Preserve the field's accessible label and focus indication.

### First Windows controls and corrections

[Driver 48f6d90](https://github.com/nxway/nxmd/commit/48f6d90f7c80cfe228b3118c38104b80c546d69e) · [original 20-case receipt](https://github.com/nxway/nxmd/actions/runs/50795578587/artifacts/17434923090) · SHA-256 `fbd4972bb0a0feae5c495be90f6bcc92811adac533594bc5ec6c371765771457`

Fifteen cases passed. Two conflict-veto cases missed the next keystroke (IA-03). Enter committed Calibri but the font menu opened again, displacing all six controls. A focused GPUI reproduction caught keyboard activation on both keydown and the synthetic click on keyup. The control now owns Enter and Space on keydown and ignores that second activation. Keep the stepper values and check that the menu actually closes.

Two driver setups also failed. The Shortcuts rail showed the selected accent alongside a hover fill. Move the pointer to neutral in-client chrome before scoring. The workspace case did not establish editor focus after Explorer interaction. Focus the document and prove the first line by copying it before the original navigation and restart checks. Keep the failed frames and require both revised controls to pass.

## Workspace boundaries

- [VIEWPORT-VAL-02](viewport-gdi.md) remains **BLOCKED**. An ordinary Windows editor job reported image 20261213.340.1. The build jobs provide neither a pinned matching desktop nor reliable create/release tracing or reconciled class counts. No allocation lottery or speculative fix. The historical progression, unrelated holds and [F4 triggers](backlog.md#runtime-monitoring) stand. This slice does not change folder dialogs, the catalog lifecycle or ownership of retained viewport work. Its editor preferences also work without opting into v5.
- [Main window](backlog.md#main-window) remains **isolated**. The parked implementation targeted protected v3. Current `config::Placement` already carries display, work-area relative normal bounds and a separate maximize flag through v5. Future reconciliation can port the main-window placement adapter and coalesced latest-value feed to the v5 publisher, retaining its current upgrades, backups, caret and folder metadata. Do not copy the older reader or its publication logic over v5. Require the physical mixed-DPI, Restore Down, missing-display and drift checks before adoption. No placement is applied or captured here.
- H01/H02, IA-01/02, B08, B13 and Explorer remain closed. PERF-03 remains deferred. No release approval follows from the campaign.
