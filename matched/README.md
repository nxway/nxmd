# Packaged S5 controls

Use a fresh hosted Windows interactive runner at 96 DPI, with no other automation on its desktop. The workflow authenticates the extracted x64 package and supplies its independently verified executable SHA-256. From the checkout root, run

```powershell
pwsh -NoLogo -NoProfile -STA -File native/run.ps1 -Exe artifacts/nxmd.exe -ExpectedHash $env:EXE_SHA256
```

Upload `results/` even when the process exits unsuccessfully. Keep the first evidence. A bounded rerun can use a separate `-Results results/native-followup` and a single `-Controls transfer` or another scenario name.

The driver checks the manifest, original executable, every isolated copy and running image. Each case seeds its own disposable vault and protected v5 workspace beside an empty preferences location. Child processes use an unrelated working directory. Inputs use Windows keyboard, mouse and clipboard APIs. Each gesture targets a foreground window owned by the measured process. The driver requires a desktop large enough for an 864 × 604 client, except during intentional compact captures. Each application closes normally unless the case fails. Failed cases preserve their evidence before other isolated cases proceed. Any failure makes the job fail.

| Scenarios | Checks |
| --- | --- |
| appearance, palette, contrast | Gear with hidden Explorer, keyboard section navigation, all pages, compact widths, preview, fallback contrast, HEX and RGB synchronization, invalid edits, selection, seeding, resets, save and restart |
| transfer | GPUI fields, Escape, premature Save, malformed import, denied destinations, no overwrite, quoted and unquoted CJK paths with typed edits and clipboard verification, all 61 colors including alpha, source and preference hashes |
| protected, legacy, conflict | Malformed, unsupported and array-shaped files, v1 compatibility, override isolation, explicit upgrade, denied publication and concurrent external edit |
| editor, workspace | Installed font and six metrics, cancel and reset, Undo and Redo, Find focus, committed v5 caret and view, Explorer expansion and restart clipboard witness |
| note, vault, vault_folder, note_folder, invalid_folder | Real CF_DIB clipboard paste, rendered pixels and decoded PNG, folder creation, Unicode path encoding, collision, exact BOM and CRLF bytes, Undo and Redo, rejected traversal and reserved names |
| veto, keep_retry, discard | Dirty close, Disk version and recovery windows, accepted preview retirement, denied v5 publication, Keep open, Retry and discard |

Review `summary.json` against its planned list, each `events.jsonl`, source and data snapshots and unedited client PNGs. Check that the warning remains legible, every control is reachable at the captured width, and changes apply to the live note. Frame counters are observations only. This protocol does not decide independent acceptance, IME, footprint, performance or physical display gates.

The window controls adapt the S5.2 IA and rejected-close scripts and the v5 decision driver. They reuse `scripts/windows-snapshot.ps1` for live reads. The Graphite reference is from `d60cca4:docs/evidence/s52/graphite.theme.json`. The landscape fixture is a Base64 copy of `validation/s52-settings-visual:scripts/s52-ridge.png`.

The additional lifecycle control measures a warm closed panel after each of ten identical Settings preview and Cancel cycles, then after six and twenty seconds idle. Retain all frame counts. Apply the standard F4 investigation thresholds to matched states.
The two veto_cancel and veto_save controls exercise S5-IA-03 across two real tabs, require the next typed character in the conflicting document, preserve external bytes and require the complete recovery draft.

## Follow-up to run 50795578587

Preserve the five initial failed cases. In `appearance/shortcuts.png` the selected tab retained its hover fill and tooltip after the pointer jumped outside the window. Park the pointer inside the status bar and require the original selected fill. In `workspace/failure.png` the first row remained visible and the final v5 session recorded Archive expanded with no caret. Click the document and copy `Line 000` before the original 60-row navigation and restart checks.

In `editor/font-selected.png`, Enter committed Calibri but the list stayed open above the six controls. Keep the original keyboard sequence, clicks and six exact values. Also inspect the captured frame for the exposed font-size stepper immediately after Enter. CJK path checks use clipboard input and keyboard edits. They do not measure IME composition.

## Supplemental workspace control

The original 50799204445 driver resizes every launched window. This isolated comparison first leaves the native size unchanged. Move the window only to center its text band and panel. Save the actual visible rectangle. Require identical session bytes of the associated note and the original caret, Explorer and paste assertions. Require an exact pixel match across client x320..560 for the full text height on restart in Dark, excluding the blinking insertion caret at x299. Record the positions and compare a separate launch before and after the driver's explicit resize, with no keyboard input between frames. Inspect visible text independently. No change to the original check or product.
