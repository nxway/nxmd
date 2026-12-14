# NXMD architecture

The [current contracts](README.md#contracts-on-main) include protected Explorer restoration and the B08 publisher. Window placement and Settings are separate candidates. See [held decisions](backlog.md#held-decisions).

## Initial technology decision · 2026-11-11

Inspected current upstream sources before implementing the editor integration:

* [Markion](https://github.com/willmove/markion), HEAD ea54556dcfc11cc1a6a86cca84d2807cf2086ea6, MIT. Its current Cargo manifest is version 0.5.2. Windows release pipeline and visual projection/editing code exist, including a vendored Windows international-input fix. It is a substantial application, with AI, Git sync, publishing, import/export and updater dependencies. Adapting the whole application would import considerable unwanted scope; extracting its tightly coupled editor would require extensive maintenance.
* [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), Apache-2.0. Native Windows backend exists. Selected the published `gpui-pre` 0.3 family used by Zorite, unified through Cargo.lock. This is a changing API, not a promise of stable framework compatibility. We do not depend on Zed's GPL application/editor crates.
* [gpui-component](https://github.com/longbridge/gpui-component), HEAD b7fe6ab3657069b2fc58e6093974aeaf0274e7f0, Apache-2.0 code. Active native cross-platform controls and sophisticated input/display-map code, but a larger toolkit and no reason to implement Markdown reveal ourselves when a focused component provides it.
* [zorite-editor](https://github.com/packetThrower/zorite), MIT, published 0.11.3 on 2026-10-29 (registry index). Inspected README, API and source. Reusable EntityInputHandler-based editor with source mapping, grapheme navigation, undo coalescing, IME, Markdown reveal, tables and host image hooks. This is the selected engine. A documented vendor patch disables source normalization on load, preserving math fences. Its upstream tests and claims do not substitute for our Windows acceptance testing.

## Boundaries

`vault`: filesystem containment, UTF-8 document baseline and atomic replacement.
`config` validates legacy and protected session JSON under the executable-relative portable data root. The [Explorer restoration contract](explorer-restoration.md) binds relative paths to the current catalog and vault identity. The B08 publisher remains the sole session writer.
`attachments`: collision-safe imports and vault-local path resolution.
`images`: bounded first-frame decoding and bitmap clipboard conversion.
`catalog`: background directory snapshots, basename index and native notifications.
`image_store`: bounded shared CPU/GPU image lifetime management.
`ui`: GPUI shell, editor entities per tab, subscriptions and save scheduling.
`theme`: editor palette. `design`: shared native color tokens, SVG icons and small controls.
`natural`: deterministic Unicode lowercase/numeric filename ordering.
`tabs`: pure selection adjustment when any tab closes. `main`: native application lifecycle.

Markdown remains the editor's source text. We do not parse and serialize it through an AST on save. Each tab retains its own editor and undo history. The host does not reparse Markdown on edits; parsing/projection belongs to the reused engine. This engine uses a String, not a rope, and its auto-growing layout is not yet a verified large-document solution. Do not claim incremental or bounded-cost editing without profiling it.

No HTTP client is initialized and no remote image loader is installed by NXMD. Framework dependencies may contain networking support; NXMD does not use it.

## Accepted editor and Windows contracts

The editor owns committed replacements, history, caret restoration and durable change notification. Provisional IME display stays outside the host save pipeline. Visual interaction consumes compatible published geometry. Document navigation binds source locations to their vault, document and source snapshot. Tables separate intrinsic span measurement from width allocation. Immutable layout blocks can share shaped data for compatible inputs while keeping row and source mapping exact. The pinned Windows backend preserves translated keyboard ordering, revokes registered OLE drop targets on native teardown and uses persistent picker apartments.

The F4 runtime audit received a candidate-specific **CONDITIONAL PASS**. Reinvestigate progressive growth at matched live state, per-operation accumulation, nonretiring owners, correctness regressions or relevant Windows backend changes. The frozen handle, USER and GDI investigation thresholds still apply. Physical display timing, GPU residency and bounds beyond four hours remain unverified. [Consolidated audit](f4-hosted-completion.md) · [Owner acceptance and monitoring](backlog.md#runtime-monitoring)

## Safety limits

On Windows a changed save uses a flushed same-directory temporary file and ReplaceFileW. It verifies the displaced and installed bytes. An ambiguous result retains the transaction for inspection and blocks another save over it. A note move validates the expected file identity and saved bytes on the rename handle, excludes competing writers and requests a same-volume rename without replacement. The application retains trashed notes under `.nxmd-trash`. Containment checks cannot defend against adversarial concurrent directory replacement.

Dirty tabs checkpoint committed UTF-8 bytes by generation under the executable-relative portable profile. Save and conflict-close flush outstanding generations. A completed save retires its matching checkpoint. Recovery opens a separate review window. A crash can lose edits made since the last completed checkpoint. External changes to open notes are polled. Explorer updates use filesystem notifications and background catalog snapshots. [Windows storage and recovery](reliability.md)

## Document navigation

`Workspace::document(path)` binds a vault-relative path to the current vault lifetime. Every successful vault installation creates a new lifetime, even for the same folder. Explorer, tab clicks, session restore, create, copy and move share `Workspace::navigate`. Interactive requests reuse the live tab or load one supported document, then activate its image context, focus and session selection. Restoration loads surviving tabs in session order and focuses once. Close still owns its save/conflict policy. Recovery review owns its separate editor and viewport.

The identity is the contained canonical pathname. The exact live tab remains authoritative even if its disk version disappears or changes. Other spellings are resolved through the vault boundary before lookup. Distinct directory entries with the same basename remain distinct notes. Hard-linked names are separate save destinations because saves replace pathnames. Images open as read-only tabs. Failed targets leave the active document in place.

A request from `live_document(index, cx)` carries the path, vault lifetime, editor entity ID and displayed source revision. A worker can return `.at(utf8_offset)` without retaining the entity. The host advances its dirty generation on durable editor changes. Saves and checkpoints read committed text. Preedit can change the display revision and has no live token. Editing, Undo, reset and even a cancelled preedit invalidate older live revisions. Session restore and close/reopen create new editor identities. A move keeps the live editor and Undo history, changes its path and rebinds relative images. Requests to the old path fail.

For disk results, capture `Workspace::snapshot_reader()` before dispatch. On the worker call `reader.read(relative_path)`, search `FileSnapshot::text()` and return `snapshot.at(byte_offset)`. The reader resolves a contained canonical pathname, reads through an open file handle and checks the pathname and file identity against that live handle after reading. The snapshot hashes exactly those UTF-8 bytes with SHA-256, including any BOM and every line-ending byte. Count offsets from byte zero. Identity is the captured vault lifetime and canonical pathname. Ordinary same-path saves may replace the underlying file. The handle check applies during capture; it does not lock the namespace against concurrent writers.

A later alias redirect cannot redirect the result. A closed target must still open at its captured pathname and match the fingerprint. An open editor at that pathname remains authoritative even if its disk file disappeared. Its committed bytes must match and preedit must be inactive. Use a live document token for unsaved Find results.


The editor rejects out-of-range positions, UTF-8 interiors, split graphemes and the interior of CRLF. It places the source caret without a durable change. A jump returns a read-only completion handle, initially awaiting layout. After the host render, the editor checks the current Stage 2 projection, scrolls the tracked parent or table if needed and verifies the next painted position. If an offscreen row has only a cached height, the editor scrolls to that row and waits for its shaped caret before reporting success. A caret that cannot fit vertically reports unavailable. Edge checks use half a physical pixel at the current scale. Parent and table scroll requests round outward to a physical pixel and require measurable progress on the next compatible publication. An unchanged layout demand that still has no compatible publication after its requested repaint reports unavailable. Replacing the request, switching away, closing, moving, editing or replacing the vault cancels pending work. Only one request and one frame callback can be pending per workspace. A location in an unpainted or suspended window waits for rendering.

Quick Open scans the active catalog snapshot on opening, committed query edits and catalog publication. A bounded heap returns the first 64 paths by match class and native relative-path order. Render builds visible rows with a GPUI uniform list. Exact basename, basename prefix, basename substring and relative-path substring are the four match classes in order. Search uses full Unicode default case folding (including multi-character folds) and accepts either path separator. It has no normalization, accent removal or linguistic collation. An empty query uses path order.

The overlay owns a temporary plain single-line input entity, its subscription and scroll state. It reuses Zorite's native clipboard, selection, Undo and IME handling. Its key context gives Up/Down, Enter and Escape to the picker. Only committed query text filters results. The query entity has no tab or save subscription. Each row callback checks the picker instance and vault lifetime before handing a path to the established navigation operation. Refresh preserves the selected path when it survives. Dismissal drops picker state and restores document or workspace focus. Vault installation drops the picker before replacing the catalog.

### In-note Find

Ctrl+F opens a nonmodal field in the active note’s viewport header. Search reads committed in-memory Markdown, including dirty notes. Matches use literal default Unicode case folding without normalization. A match covering part of a fold or grapheme covers that whole source grapheme once. Results are ordered, nonoverlapping UTF-8 byte ranges. CRLF is indivisible. Hidden syntax counts toward the total. If active bytes have no revealable painted ink, the panel labels the result “source only”. Enter and Shift+Enter cycle through every result. The first result is active after a query change.

The panel holds the vault, path and editor identity. Only changes to the query or source revision start a scan. Both IME preedits suspend publication. Edits, history restoration and resets invalidate decorations in the editor itself. When the note or query exceeds 64 KiB, scans use cancellable background work and share a single immutable source snapshot across queries of the same revision. Results use sparse 64-byte endpoint masks. The editor paints visible matches through the selection projection and publishes the active highlight anchor with the layout. Stage 3 validates and scrolls that anchor without moving the editor selection or focusing the note. Committed note edits refresh matches without following the first hit. Dismissal drops the panel, cancels pending work, clears the decorations and restores focus. Changing the active note, moving it, installing a vault or opening Quick Open retires Find.

Document links can submit plain path requests. Find can retain a live revision while examining source. Vault search can return a request constructed from a worker snapshot. History can retain the same bounded-lifetime request and handle rejection explicitly. S4.4 handles deliberate source-link activation through this contract. The editor uses its existing inline link parser and hit testing. The workspace resolves the target against the current vault, uses the live revision or a contained file snapshot for heading offsets, and submits the validated request. [Local link rules](s4-local-links.md)

## Workspace presentation

The shell uses GPUI primitives from the pinned `gpui-pre` 0.3.12, with tiny embedded SVGs. A uniform list only constructs visible explorer rows; expansion flattens cached directory snapshots outside rendering. Sorting caches lowercase/numeric keys and uses original filenames to break ties deterministically. It is locale independent, not a linguistic collation or Unicode normalization service.

Tabs retain their original editor entities and undo histories. All mouse/keyboard close paths save the selected target before removal, refusing a failed save. Context actions capture the clicked path and verify it loaded before invoking an operation. Secondary file actions reuse the existing asynchronous prompts. The reading container and editor theme change presentation without replacing source/projection machinery. Sidebar size and visibility use backward-compatible session fields.

The scheduling tick runs every 100 ms with a 900 ms save debounce; external byte comparisons run every two seconds and before every save. The shell no longer requests a render on every idle tick. There is no filesystem scan in rendering. Leaving a vault joins the old catalog worker synchronously. See [B13](large-vault-switch.md) for the measured input delay. The open editor's own caret and text-layout costs remain.

### Vault-wide Search

The sidebar owns a transient query editor and at most 500 result rows. One serial coordinator per workspace reads the existing catalog in background batches. Dirty tabs supply a committed source snapshot and a live revision token. Disk results use the vault snapshot reader, and activation verifies the target and bytes again before handing that snapshot to document navigation. Result activation keeps keyboard focus in the search field. It selects the document tab, positions its source caret and reveals the full range using the same published editor geometry as In-note Find. A verification that completes after focus moves outside Search cannot select a tab or reclaim focus. See [Vault-wide Search](s4-vault-search.md).

### Navigation history

Each workspace keeps a bounded Back/Forward history for its current vault. Explorer, tab, Quick Open, vault-search result and local-link activations pass through Stage 3. An ordinary document switch commits its departure immediately. For anchored visits and Back/Forward, the Stage 3 pending jump owns the proposed history step. Only its Visible receipt updates the stacks. A superseding jump inherits the previous completed departure while the tentative selection still owns the caret. Every selection assignment advances an editor-local generation, including mouse placement or returning to the same byte before paint. This token is independent of the source revision. Cancelled and Unavailable receipts discard the step and preserve both stacks. The editor keeps its existing selection and reveal behavior. Session restore, ordinary caret motion, typing, failed opens and presentation-only Find reveals do not create visits. Back/Forward take the current location as the return point. Ctrl+Alt+Left/Right and the two tab-bar arrows invoke the same actions. Alt+Left/Right retain editor word movement.

The two stacks together hold at most 128 entries. An entry owns a vault-relative path and an optional source offset and revision. History retains no editor entity handles, text snapshots, layout, tasks or disk index. A compatible live editor restores its collapsed source caret through the normal deferred reveal. An edited note keeps its current caret. Images are path-only. On tab close, matching live anchors share one fingerprint calculation for the closing source. Reopening restores an offset only for identical committed bytes. Changed closed notes open normally. In-app moves retarget entries, trash removes them, and installing a vault clears both directions. An inaccessible, missing or redirected closed target consumes that entry and reports the failure while leaving the active document alone. History lasts for the window session.
