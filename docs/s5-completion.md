# Sprint 5 · coordinated acceptance

[Guide](s5-settings.md) · [Roadmap](../ROADMAP.md) · [Issue ledger](backlog.md#settings-and-custom)

**DONE · 21 December 2026.** [Integrated package and validation](#integrated-build) · [independent post-integration verification](evidence/s5/integrated.md)

## Scope and separation

The owner authorized Settings, Custom, editor appearance and image destinations on [4843fdc](https://github.com/nxway/nxmd/commit/4843fdcc82faad25e38fe8ccd6b95d0698602a2b). The implementation ports the [reviewed Settings work](https://github.com/nxway/nxmd/tree/d60cca44554cbc0d66584c9533cdbae77d391a2e), leaving that branch's validation jobs and experiments isolated. The palette module matches that tree. It retains all 156 built-in values across three presets and exposes 61 independent roles. The application version remains the development baseline. Identify a build by its commit and digest.

The old Shell transfer controls remain rejected. See the [historical failures and 476 + 24 observations](backlog.md#settings-and-custom). The owner superseded the native dialog requirement for **theme JSON only**. Custom now accepts a path in a GPUI field. The system Open Vault, note and recovery dialogs retain their existing contract. No Windows policy, registry repair, allowance change or historical exception is involved.

Preferences have an independent commit boundary. The session still has one publisher. Opening Settings interrupts active restoration and pending Vault Search activation. The original revision, editor, caret owner, scroll and compatible view anchor guard close and Cancel. A workspace close veto keeps the draft alive. Final acceptance retires it, including in any surviving review windows. Committed style changes invalidate incompatible shape and presentation inputs in the same editor. The existing navigation geometry and the v5 default compatibility key remain authoritative.

Independent reports reference local test and log filenames. The owner evidence bundle includes those probes in its review folder, summarized footprint results and original and continuation frame comparisons. Raw machine-wide traces remain separately encrypted. Actions links are subject to repository access and retention.

## First development build

[0ceafea](https://github.com/nxway/nxmd/commit/0ceafeabd85362385217e24ba9c18bbb4c79d27f) · [Windows](https://github.com/nxway/nxmd/actions/runs/50794049654) · [desktop controls](https://github.com/nxway/nxmd/actions/runs/50795578587)

The first locked Linux run on this commit passed 418 test executions with four explicit measurement exclusions. The initial local development run exposed a test macro collision, then two new tests that bypassed Editor section initialization. Both issues were corrected before this build. The initial Windows archive is artifact 17434193592, ZIP `89ff03f643f16a284adf2f2887933653c734788748794ea36e161a4695d4e015`, EXE `d7bc95a606177b0aab7460577f4f6c42b361ccc11aaa4aba0413b639f3ee2cab`. Its default trace qualified and the retained originals verified offline. This result identifies this binary alone.

**[Independent engineering REJECT](evidence/s5/review-0ceafea.md).** Ten additional probes passed, including syntax and storage refusals, editor layout equivalence across nine transitions, and B08 decisions. The following three defects reproduced. The review also called out an offscreen caret after committing a large reflow.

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

## Corrected candidate

[Independent correction review](evidence/s5/review-25d54c3.md) · [engineering and native acceptance PASS](evidence/s5/native-25.md)

[25d54c3dd4e17912544dbc1a26c306e2701a0f7a](https://github.com/nxway/nxmd/commit/25d54c3dd4e17912544dbc1a26c306e2701a0f7a) · [Windows build](https://github.com/nxway/nxmd/actions/runs/50797699047) · [artifact 17436299052](https://github.com/nxway/nxmd/actions/runs/50797699047/artifacts/17436299052)

- ZIP SHA-256 `d6a7c057e363ac24ad0f13c133d8d25ae6da2eeaf76538eb84f006ecc5a58ab4`
- EXE SHA-256 `06c76dd2a900099aed9a2e17a0bad7a2ba192c2381aa497f29b5f7e996171036`
- **423 locked Linux executions passed** across no-default storage, app/navigation, editor, default app and projection. Four measurement exclusions remained. Discard the preliminary 427 Linux count. Its shared build directory included four review-only storage probes. The clean run gave workspace crates distinct compiler identities and checked their source paths. The reviewer reran all 13 original challenges unchanged plus four new controls, including every keyboard swatch, held Enter and Space, reflow and a veto with Find focused.
- **[Packaged desktop](https://github.com/nxway/nxmd/actions/runs/50799204445/artifacts/17436063642)** on driver `cdab30a` passed 20 scenarios with 31 clean exits and 122 frames. The accompanying transfer job failed before launch and is adjudicated separately below. Preview and reset, numeric and alpha colors, compact layout, path entry and Unicode editing, protected preferences, all four attachment destinations with decoded pixels, source bytes, Undo, Find, vetoes and actual restart were exercised.
- **[Reading position](https://github.com/nxway/nxmd/actions/runs/50801697787/artifacts/17437922150)** on `2ac5263` confirmed why copying Q alone could not verify a frame. The first driver resized a 1024 × 720 client to 998 × 671 after launch. The saved position was byte 1962, but Q60 fell below the cropped frame. Keeping native size gave zero pixel differences over x320–560 and y82–691 across restart, with 18,472 ink samples and Q60 visible. A third launch reproduced the crop by resizing without intervening input. A later shrink can hide a previously visible caret. No repeating restoration was added.

### Windows receipts and continuations

1. **[Release attempt one](https://github.com/nxway/nxmd/actions/runs/50797699047/attempts/1) failed.** The pinned 4.13 distribution request got HTTP 400. The live Microsoft ZIP had a different digest. NXMD did not launch under this observer. Keep encrypted artifact 17436997495 and identity 17435969282. Independently, [functional 17437321184](https://github.com/nxway/nxmd/actions/runs/50797699047/artifacts/17437321184) stopped after verifying deletion, Undo, Redo and a reopened table. The restoring paste left the previously verified shorter table selected. GPUI logged OpenClipboard access denied (0x80070005). The lock holder and precise cause remain unknown.
2. **[Single-paste control](https://github.com/nxway/nxmd/actions/runs/50800818647)** on `705d8b3` checked the clipboard before dispatch, sequence 115 through autosave, foreground and exact 284 bytes after 963 ms. The same signed 4.13 archive was available on the parallel transfer host. **[Failed jobs only](https://github.com/nxway/nxmd/actions/runs/50797699047/attempts/2)** completed the unchanged tests and aggregate with the original package. The table reset passed in 932 ms. Japanese input, cancellation, single commit, Undo and crash recovery passed. The closed qualification and product traces had 67,962 and 172,597 indexed rows. Both matched CSV and the original scorer. Product writes included 19 portable and 22 vault payloads with zero unclassified destinations. Keep encrypted 17437651732 and public 17437144575. [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/50802129362) authenticated the same package and completed all six callbacks, including the table control at 966 ms.
3. **[Original independent transfer job](https://github.com/nxway/nxmd/actions/runs/50799204445/job/156768709781) failed qualification.** Preserve 17437227179 and 17436787021. The 66,140 closed events contained the writer exit and drain. The index ended 75.7244 ms before the terminal request. All eight occurrences of its name lay after the last indexed record. Those bytes cannot qualify a trace. No application launch occurred.
4. **[Targeted transfer](https://github.com/nxway/nxmd/actions/runs/50800335351)** on `7315906` added a validation-only progress check after the required terminal. The observer still had to see the original terminal in the closed index. Both the synthetic and product runs required a new GUID after a 500 ms settle, with live progress for both names. The original qualification, lifetime, canary, PML/CSV, ETW and destination checks stand. Encrypted 17437337288 and public 17438246123 cover 133,531 and 712,069 rows. Across 7,140 product events, two settings publications surrounded one explicit export. Both JSON input reads covered the expected extents. The 23 ZoneMap snapshots were equal with no observed mutation. The three indexed registry sets were Windows Notifications and BAM, corroborated by ETW. This evidence concerns the exercised paths on this build. It grants no broader attribution or allowance.

### Resource context

Ten Settings cycles ended at 365 handles, 15 threads, 21 USER and 52 GDI. At 20 s idle these were 365, 13, 21 and 52 with 46.4 MiB private, compared with 363, 14, 20, 52 and 56.4 MiB initially. Keep the redacted teardown errors, including the invalid-window observation in the verbose run. Their specific causes remain uncertain. Vault Search at 1,000 files again settled +8 handles and +3 threads through 6 s. The Find 100 KiB and 4 MiB immediate counts ended +7/+2 and +7/+3 without matched long idle. Retain the [F4 triggers](backlog.md#runtime-monitoring), limited attribution and earlier records.

The standard historical process comparison uses three launches and five edit-to-copy samples per launch on each side. Median private memory was 36.35 vs 37.33 MiB short and 43.91 vs 49.32 MiB formatted. Paired process-median round-trip differences were +12.8/+3.3/+2.2 ms short and +24.7/−0.3/−5.4 ms formatted. These are native automation timings against the older Stage 2 comparator. No claim about rendering latency or indefinite resource stability follows.

## Integrated build

[Independent verification](evidence/s5/integrated.md) · [30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e](https://github.com/nxway/nxmd/commit/30d9d52cfaa1a0ce1e76f247d0f571bb4f78297e) · [Windows build and aggregate](https://github.com/nxway/nxmd/actions/runs/50803123948) · [Download artifact 17439781793](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17439781793)

- ZIP SHA-256 `d2ca798aa01fce9e006fb1fa7129596dc8018594e4296e47d76d207b5dec5bea`
- EXE SHA-256 `27fb70182cfce2046767a4042aa9cf9a5574ba2d984d7c524cf9532972f1bfe7`

The independent reviewer integrated the approved candidate over `4843fdc`. The candidate and integrated trees are identical at `9a3fcfee4f193eb229105455a55bfb15f945563c`, including tests and dependencies. No temporary driver was integrated. Both PE files are 19,318,272 bytes. Their 24 differing bytes are confined to the COFF timestamp, three debug-directory timestamps and the RSDS identifier. The merged executable received its own validation. This is a portable unsigned Windows x64 development build. It still reports 0.4.0-alpha. Its source stamp distinguishes it from the older public prerelease.

| Verification | Result on main |
| --- | --- |
| Locked Linux | 423 passing executions. Four explicit measurement exclusions. Separate artifact identities from the candidate and independent challenges. |
| [Windows build](https://github.com/nxway/nxmd/actions/runs/50803123948/job/156782029237) and [editor](https://github.com/nxway/nxmd/actions/runs/50803123948/job/156782028749) | 425 ordinary executions plus two optimized measurements passed. The counts include different test configurations. Catalog filtering and Find measurements ran separately. The PERF-01 branch-only workflow was inapplicable. |
| [General Windows](https://github.com/nxway/nxmd/actions/runs/50803123948/job/156790184340) | Portable operation, responsive tables, images, Quick Open, links and both junction fragment controls, native input, selection, clipboard, persistence, process comparison and Japanese IME passed. The Japanese profile exercised cancellation, single commit, Undo and crash recovery. |
| Find and Vault Search | Four Find artifacts (10, 100, 1,024 and 4,096 KiB) and three Search artifacts (250, 1,000 and 10,000 files). Authenticated package and successful checks in all seven. |
| [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/50807222553) | [42-file receipt](https://github.com/nxway/nxmd/actions/runs/50807222553/artifacts/17439792719) matched the successful release workflow, commit and EXE. Six callbacks, preservation, editing, failed-save and shutdown controls passed. Exact table restoration took 936 ms. |
| [Independent transfer and desktop](https://github.com/nxway/nxmd/actions/runs/50805080100) | All 20 primary scenarios passed, 31 clean exits, 122 client frames and 68 color comparisons. The transfer job passed. The run remains **failed** because the additional full-height check stopped. See the continuation below. |

### Integrated transfer and footprint

The existing encryption recipient was valid for the campaign. Local decryption verified custody. No private material was sent to CI. The recipient expires on 24 December 2026 at 09:47:27 UTC. Renew before any capture that would outlast its validity, and keep historical decryption capability.

The [unchanged default observer](https://github.com/nxway/nxmd/actions/runs/50803123948/job/156790184387) passed. Keep encrypted originals 17438739082 and identity 17439808427. Independently counted PML and CSV rows agreed at 64,473 for qualification and 389,156 for the product. The required product terminal was indexed at 367,277 after exit at 363,942. Exact note bytes, 18 portable and 22 vault payloads and no unclassified destinations passed.

The separate [transfer receipt](https://github.com/nxway/nxmd/actions/runs/50805080100/artifacts/17439322111) and encrypted 17439652380 cover the new GPUI paths. Counts were 123,443 and 282,408. All four recordings included the required indexed terminal. No target event headers were found outside the index. The supplemental live progress guard in driver `8060d81` was seen during product acquisition but was not itself indexed. It never substitutes for the mandatory terminal, independently verified at 282,136 after exit at 278,796.

Review covered 7,114 product events, 187 transfer actions, complete 1,830-byte valid and 1,354-byte invalid input reads, creation and replacement of preferences, and one explicit theme export. All 23 ZoneMap observations were equal. The only three successful registry sets per product trace were two Notifications events and one BAM, corroborated by ETW. The original picker evidence remains intact. These recordings establish the observed behavior for these controls on this build. No general registry exception, changed system policy or claim about unrelated downstream activity follows.

### Reading position and first-frame evidence

[First desktop artifact](https://github.com/nxway/nxmd/actions/runs/50805080100/artifacts/17439472304) · [matched continuation](https://github.com/nxway/nxmd/actions/runs/50806313946/artifacts/17440551487)

At unchanged size the original Dark frame and its unseeded restart differed in two of 737,280 pixels. At (524,82) and (553,82) the green channel changed from 230 to 231 on the first clipped scanline. There was no change in visible ink positions. Both the restart and exception frames exactly match the previously accepted restoration, including the first failed comparison's exception frame. Only the pre-close sample differed in the measured text band. Its cause is unknown.

Driver `80ea058` ran this one case on the same archived package. It deferred throwing any original difference until after collecting the remaining checks. The first pair scored **zero changed pixels** across the original x320–560, y82–691 range with 18,472 ink samples. No threshold, sampling or fixture change. Two pixels in Explorer changed outside that region. The two successive full-height restores matched pixel for pixel, including across runs. All seven frames matched their candidate equivalents byte for byte. The two-note session retained the expanded Archive folder, byte 1962, anchor 1203 and clip 6628. The next selection copied Q after restart and after intentional resize. The separate post-resize crop remains recorded.

### Integrated resource observations

On the disposable 1024 × 720, 96 DPI Windows desktop, ten Settings cycles plus 20 s idle went from 363 handles, 14 threads, 20 USER and 52 GDI to 363, 12, 20 and 52. Private memory went from 56.46 to 45.35 MiB. Preserve the redacted teardown observations. At 100 KiB Find reached +9 handles and +3 threads by dismissal six, unchanged at twelve, with no matched long idle. Vault Search settled at +4 handles/+2 threads for 250 files, +7/0 for 1,000 and +6/0 for 10,000 through six seconds. Keep the existing F4 investigation thresholds and unresolved attribution.

The [standard process comparison](https://github.com/nxway/nxmd/actions/runs/50803123948/artifacts/17440675809) used the historical Stage 2 comparator, three alternating-order launch pairs per fixture and five end-to-end edit/copy observations per process. Reported values below are baseline → integrated. Private memory was sampled after idle. Time to a window handle does not measure document readiness.

| Fixture | Median private MiB | Window ms | Pooled input/copy ms | Per-pair change in process median ms |
| --- | --- | --- | --- | --- |
| 4,100 bytes | 37.25 → 36.29 | 182.2 → 260.7 | 183.8 → 242.9 | −3.2, +7.2, +87.3 |
| 57,845 bytes | 49.23 → 43.77 | 180.9 → 267.1 | 267.8 → 242.1 | −96.3, −48.4, −51.8 |

The integrated host showed longer times to a window handle in both workloads. Short-note copy times varied, with the largest increase in the last pair. Keep these observations. The same product tree on the candidate host showed median handle times of 168.6 and 188.3 ms. This comparison spans many releases and samples native input, clipboard and automation together. It cannot isolate a Settings cost, establish a render-time regression or promise equal speed on other machines. No performance work or F4 disposition changed.
