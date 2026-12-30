# NXMD Sprint 7 · Everyday Markdown editing

**Approved development scope** · 0.6 Beta target · 30 December 2026
[Main 487c957](https://github.com/nxway/nxmd/commit/487c95790f8ea3c72ed75345b2684c715e2dc2d8) · [Roadmap r189](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/ROADMAP.md) · [Published 0.5 Beta](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta)

## 01 / What should get easier?

> Open a Markdown file from Windows, make a precise edit, save it and return to your notes without disturbing your workspace.

Someone handed a README or a meeting note should be able to use NXMD immediately. Existing users should get the same editing tools in that file and in a vault. The Windows ZIP stays portable, local and lightweight.

### Proposed order and effort

| Share | Work | Evidence to move on |
|---|---|---|
| 10% | Prove file ownership | Trace a cold launch, a running instance, a save and a crash with a disposable file. Agree on the permitted writes. |
| 40% | Open individual files | Windows Open With and an in-app command reach the correct editor. Duplicate launches preserve dirty text. |
| 20% | Edit with confidence | Replace one match in the active document. Validate selection, keyboard focus and Undo in a real writing session. |
| 30% | Validate and refine | Compare with 0.5, complete Windows gates, correct defects and obtain independent acceptance. |

These estimates guide the order of work. Use one branch, `feature/s7-everyday-editing`, and one consolidated candidate. If the file path needs more time, cut optional work first, then defer Replace. Preserve the validation allocation.

### Get feedback while building

Owner-led feedback, outside automated acceptance. Invite 5–10 Windows users to try 0.5 on disposable copies for one week. Include people who open individual files and people who keep folders of notes. Ask when they switched back to another editor and why. Repeat the same tasks on the candidate. Record completion, wrong turns and lost work with consent. Collect no personal notes or telemetry.

### End-of-sprint demonstration

Start with a dirty vault tab. Open a file outside the vault from Explorer, replace a word, undo it, redo it and save. Open the same file again. Show one editor, the exact saved bytes and the original vault tab with its selection and Undo history intact. Repeat after a crash using a published recovery checkpoint.

---

## 02 / Open one file safely

> Opening a file in Downloads should open that file alone. The folder stays private unless the user explicitly opens it as a vault.

### Entry points

- **From Windows.** Accept an existing local UTF-8 `.md` file through `nxmd.exe "C:\Notes\Draft.md"` and Open With. Test spaces, Unicode and uppercase extensions. Leave Windows file associations under user control.
- **Inside NXMD.** Offer a clearly labelled Open File action, including with Explorer hidden. Try Ctrl+Alt+O after a keyboard and international-layout check. Preserve Ctrl+O for Open Vault and Ctrl+Shift+O for Recent Vaults.
- **Already running.** Route only a validated file-open request to the same user's owning instance of this installation. Revalidate at the receiver. Never forward arbitrary commands. If ownership is uncertain, give a clear error and preserve both sessions.

### Expected behavior

| Situation | Required result |
|---|---|
| No vault, explicit file launch | Open the file directly. Skip unrelated vault startup and leave the last workspace available on the next ordinary launch. |
| Active vault or open editor | Reuse an existing editor by verified identity. Route a verified in-vault file through normal tabs. An outside file gets a distinct tab with its location visible. |
| Same name or changed path | Distinguish different files. Reject ambiguous aliases, redirected paths, protected locations and changed identities before writing. |
| Standalone tab | No parent scan, directory watcher, vault history entry or automatic reopen. Exclude it from vault search, folder operations and the v5 session. Preserve the last active vault tab. |
| Links and attachments | Keep source intact. No implicit sibling reads or image writes. Explain unavailable vault features and offer an explicit Open Vault action. Normal vault behavior stays intact. |

### Saving and recovery

Reuse the existing editor, checked save, autosave, checkpoint, conflict and close protections. Allow verified file replacement and necessary adjacent save staging only. Keep leases and drafts in the portable profile. Offer Save a Copy to an explicitly chosen unused path. Preserve the original binding. Block unsafe saves and never retire a draft on failure.

**Design checkpoint.** Prove the existing recovery representation can identify the file without granting authority over its directory. If this requires a new persistent format, broader access or weaker conflict checks, pause that part for a design decision. Continue independent editing work.

---

## 03 / Make common edits predictable

> Find remains safe to browse. Only an explicit Replace action changes the source.

### In-note Replace

- **Ctrl+H** expands the existing Find panel with a replacement field. Preserve Ctrl+F, Enter and Shift+Enter navigation. Escape returns focus to the editor. Show which note is affected.
- **Replace once** uses the exact current source range in the live editor. An empty replacement deletes that range. Disable replacement while the scan is stale, the query is empty or IME composition owns input. Revalidate again at commit.
- **Hidden Markdown** needs a visible source preview before replacement. If the exact range cannot be shown safely, leave the hit searchable and explain why replacement is unavailable.
- **One action, one Undo.** Match against the committed buffer, including unsaved edits. Preserve unaffected UTF-8 bytes, BOM and line endings. Undo restores text and selection. Repeat with a replacement containing the query and with differently sized Unicode case folds.

### Everyday writing checks

| Task | Success looks like |
|---|---|
| Edit a meeting note | Select across a task, nested list and quote. Clipboard contents match selected source. Enter, Shift+Enter and Undo stay predictable. |
| Correct a project README | Use the keyboard to open a file, find a formatted term, replace it and save. Switching tabs while results arrive cannot redirect an edit. |
| Work on a small display | Resize a wrapped note containing a table. Keyboard focus stays visible, pointer hits match painted text and Escape dismisses only the active control. |
| Type multilingual text | Check combining marks, emoji, RTL and Japanese IME commit and cancellation. Replace never consumes a pending composition. |

### If there is capacity

**1. Replace All in one note.** Preview count and affected source, confirm scope, apply one revision-checked transaction and undo it in one step. No partial edits on failure. Measure large-document cost before including it.

**2. Jump to a heading.** Use a compact list of current-document headings and existing navigation. Verify duplicate headings, fenced code, Back and deliberate interruption. Defer a permanent outline pane.

### Keep out of this sprint

Untitled documents and Save As rebinding, persistent recent files, file-drop integration, vault-wide replacement, regex, backlinks, plugins and cloud features. Preserve existing Save a Copy and image workflows. Defer broad editing changes until feedback identifies a repeatable problem.

---

## 04 / What earns a build?

> Deliver one independently reviewed Windows x64 development ZIP with exact hashes and a short demonstration. Public release remains a separate decision.

### Start with the two dependencies

1. **File ownership.** Startup currently opens a vault and acquires one installation lock. Review file identity, routing, recovery and permitted writes before implementation. Check the new entry point against the retained Windows picker findings. Keep one B08 publisher and preserve the v5 format. Avoid adding another editor or persistence service.
2. **Windows evidence.** The pinned public footprint recipient expired 24 December 2026 at 09:47:27 UTC. Arrange authorized renewal and verify private custody before fresh protected captures. Preserve historical decryption, keep private keys outside CI and retain the corrected observer. This does not invalidate the 0.5 release.

### Acceptance matrix

| Area | Evidence required |
|---|---|
| File and workspace safety | Cold and warm Open With, duplicates, concurrent requests, independent installations, same names, external replacement, sharing denial, reparse points, vault switches and real restart. Compare files, drafts, leases and session contents. |
| Failure boundaries | Kill before and after checkpoint publication. Recover the last acknowledged draft. Verify refused writes, interrupted replacement, conflict choices and dirty close vetoes. Preserve failed receipts. |
| Resource cost | Match 0.5 hardware, viewport, document and warmup on shared workflows. Compare startup, typing, Find and idle. Compare standalone opens with 10 and 10,000 siblings. Verify zero sibling indexing. Trace access and measure 50 open/close cycles at matched idle. |
| Windows package | Locked suites, authenticated release build, native interactions, Japanese IME, both footprint and general functional jobs, aggregate and standalone dialogs. Trace file launch, save and recovery as well as the existing workload. |
| Independent challenge | A separate reviewer checks the full diff, exact ZIP, original failures, ownership boundaries and paired results. Integration requires explicit authority and PASS. Recheck the integrated build and its own package before closure. |

### Decision rules

Retain every frozen F4 condition. Investigate +8 handles, +2 threads, +4 USER or +4 GDI at equivalent settled states. Stop affected work immediately on data loss, corruption or containment failure. Do not waive missing evidence. Keep VIEWPORT-VAL-02, physical mixed-DPI window restoration and PERF-03 in their recorded states.

### References

[Startup](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/src/main.rs#L34-L87) · [Portable ownership](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/docs/portable.md) · [Recovery](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/docs/reliability.md) · [Find](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/src/ui/find.rs) · [Release measurements](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/docs/beta/checks.md) · [Risk ledger](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/docs/backlog.md) · [Windows CI](https://github.com/nxway/nxmd/blob/487c95790f8ea3c72ed75345b2684c715e2dc2d8/docs/repository.md#windows-ci)
