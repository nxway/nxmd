# Settings in the Windows development build

Open **Settings** with **Ctrl+,** or the gear next to the history arrows. The gear remains available when Explorer is hidden. Select a section on the left. Use **Tab** and **Shift+Tab** to move between controls, then Enter or Space to activate a focused button. Use **Ctrl+Tab** and **Ctrl+Shift+Tab** to change sections. **Ctrl+S** saves preferences while Settings owns focus. **Cancel** or **Escape** discards the preview. If a font list or transfer field is open, Escape dismisses it first. Commit or cancel a composition before leaving its field.

## Appearance

Graphite is the default. Dark and Bright are neutral alternatives. Select **Custom** for all 61 color roles. Start from any built-in palette, open a swatch, then drag or edit the HEX or numeric channels. Translucent roles include alpha. Reset a role, a group or the entire palette against the chosen base. Selecting a built-in preserves the separate Custom palette. Preview includes existing editors and review windows. Warnings flag low contrast. If a palette would make Settings hard to read, its controls can use Graphite without changing the saved colors.

Colors authored inside notes, image content, the red NX mark and Windows-owned controls such as the title bar and system dialogs remain independent. A launch option such as `--theme=bright` takes precedence for one process. Changing only typography or attachment preferences leaves the saved theme untouched.

### Share colors

In Custom, select **Export JSON** and type or paste a full path such as `D:\Themes\River.json` in an existing local folder. Press **Enter** to create a **new** file. The export writes the current draft palette immediately. Cancelling Settings later will not remove that file. Existing names are refused.

Choose **Import JSON**, paste the path to an existing theme and press **Enter**. Save to keep the preview. Escape from the path field cancels the transfer. Import and export use an in-app field, with no Windows Shell file chooser. Other file dialogs retain their own contracts.

Theme files use version 1 with `base` and a complete `colors` map. A theme contains no paths, note data or editor preferences. Inputs are limited to 64 KiB. Use a normal drive path, outside portable `data`, protected configuration folders and `.nxmd-trash`. Avoid aliases, redirected directories, device and share paths. The field accepts a pair of enclosing quotes from Copy as path.

## Editor

Select a locally installed font or the default. If a font is unavailable on another machine NXMD keeps the preference and falls back. No downloads are required. Preview changes in the same open documents. Use the controls or reset the section to restore the original appearance.

| Control | Range | Default |
| --- | --- | --- |
| Font size | 12–32 px | 18 |
| Line height | 120–220% | 145% |
| Paragraph spacing | 0–32 px | 0 |
| Heading spacing | 0–48 px | 0 |
| Content width | 480–1400 px | 760 |
| Horizontal padding | 0–96 px | 40 |

These are logical display units. Available width still depends on window and sidebar size. In narrow windows custom padding shrinks to leave typing room. Widening the document restores the requested margin. A change can rewrap text. It invalidates incompatible layout and viewport geometry. Saved-note caret restoration keeps its existing priority. Selection and Undo are live editor state and do not persist across restart.

## Files & attachments

New bitmap pastes and image imports go beside the note by default. Choose the vault root or a folder relative to either the vault or the note. For example, enter `Media/写真` with forward slashes. The preview describes the destination. Saving preferences moves nothing. NXMD creates needed folders on import and chooses an unused image name. A link inserted into the note is relative to that note. Existing links remain as written.

Use at most 32 visible folder names, each up to 255 UTF-16 units. Avoid drive prefixes, absolute paths, empty components, dot segments, hidden directories, junctions and links. Unavailable locations fail without redirecting the import elsewhere. A failed operation may leave a newly created empty folder. If publication succeeded but final verification or insertion failed, inspect the reported destination before retrying.

## Storage and safety

`data/settings.json` version 2 contains `theme`, `base`, `custom`, `editor` and `attachments`. Missing preferences load the defaults. Earlier v1 settings retain their colors and use default editor and attachment options. Only saving a change or an explicit palette choice writes v2. Back up the portable directory before switching builds. The earlier reader may refuse v2.

The reader checks the version, exact objects, member names, choices, complete palette and bounds on the original JSON stream. A malformed, unsupported, oversized or inaccessible file remains protected. Close NXMD and inspect and back up the file before correcting it. A conflict at Save leaves the draft visible. Resolve the file externally and reopen before saving again. Publication stages and syncs a sibling file, checks the expected contents and uses no-clobber creation or replacement. Another application can race the final filesystem checks. Power-loss durability is unverified.

Preferences never own workspace data. The [v5 session publisher](portable.md) retains its own upgrades, backups, denial and conflict controls. A workspace close veto keeps the preview alive. Final close discards an unsaved preview. Only pre-preview geometry from the same committed editor may supply a position during preview. No document edits, Undo entries or recovery records are needed to change preferences.

See the [earlier Settings review and transfer evidence](backlog.md#settings-and-custom). The replacement is specific to theme sharing and grants no exception to portable footprint checks.
