# NXMD 0.5 Beta

Your notes. Your files. Your machine.

The first beta brings portable themes, typography and attachment settings, animated images, tab reordering and block editing to Windows x64. Local Undo uses less memory during repeated small edits. New folder monitoring reduces the number of open handles in large directory trees.

This is an unsigned prerelease. Verify the source and checksums before use. See [installation and upgrading from 0.4](windows-install.md).

## What's new

- Open Settings with **Ctrl+,**. Try Graphite, Dark, Bright or Custom. Preview changes to type, spacing and colors, then Save or Cancel. Exchange complete palettes with theme JSON files.
- Select across a quote to see the Markdown `>` prefix. Selecting just the body leaves the quote bar in place. Press **Home** twice from the body to edit the marker directly.
- Drag tabs to reorder them. With protected workspace v5, NXMD remembers which folders you expanded in each vault. Reopen an unchanged saved note to return to your caret and approximate reading position. See the upgrade steps below.
- The red NX monogram now sits on a graphite tile at all Windows icon sizes. Windows may temporarily display a cached icon.

## Working with notes

- Open a local vault with **Ctrl+O**. Markdown stays in ordinary files. NXMD works offline. Graphite is the initial default. Use `--theme=dark` or `--theme=bright` for that launch.
- Use **Ctrl+P** for Quick Open, **Ctrl+F** for Find and **Ctrl+Shift+F** for Vault Search. Opening a Vault Search hit keeps focus on its query. Click the document to edit it.
- Follow a local link or wikilink with **Ctrl+click** or **Ctrl+Enter**. Use **Ctrl+Alt+Left** and **Ctrl+Alt+Right** for Back and Forward. History lasts only for this vault session.
- Image tabs are read-only. Closing a tab leaves its file in place. Confirming Trash moves a Markdown note into a unique folder under `.nxmd-trash` in the vault. To recover it, close NXMD and copy the retained file to a free name. Check relative attachments before resuming edits.

## Editing shortcuts

- In a list, **Home** goes to the text, then to the marker. Double-click a marker to select it or drag from a checkbox to select instead of toggling it. **Tab / Shift+Tab** indent or outdent. **Enter** continues an item, reduces an empty nested item or exits at the top level. **Shift+Enter** adds a continuation line.
- Drag the small handle to the left of a block. Release at the insertion line, or press **Escape** to cancel. **Alt+Up / Down** moves a block or selected lines. **Ctrl+Z** reverses a move.
- Right-click or use **Shift+F10** for editor and cell actions. Navigate with arrows, Enter and Escape. Use **Ctrl+Alt+L** inside a fenced code block to change the language label. This edits the Markdown fence.
- In tables, hover near a cell and use the small row or column menu. Drag column dividers or double-click to fit. Table widths stay with the Markdown.
- Use **Ctrl+click** or **Ctrl+Enter** on HTTP or HTTPS links to open the system browser. **Ctrl+Shift+C** copies the address. Merely reading the note makes no web requests.
- Local GIF and WebP animations play in visible embeds and image tabs within the image limits. Pasting an image over a selection replaces it. Undo restores text. The imported file remains in the vault.

If the open vault is replaced or NXMD can no longer verify its identity, saving to the old paths stops. Keep the affected notes as drafts, check which directory holds your files and reopen the correct vault explicitly. Review each draft before restoring it.

## Organizing a vault

Drag a tab to reorder. **Ctrl+Tab / Ctrl+Shift+Tab** switch tabs. **Ctrl+Shift+Page Up / Page Down** move the active tab. Right-click a tab or press **Alt+Shift+T** for bulk close and other actions. **Ctrl+Shift+T** reopens a recently closed file in this vault. Check the current file on disk before editing.

Open recent vaults with **Ctrl+Shift+O**. Focus Explorer with **Ctrl+Shift+E**. Use the arrows, **Insert** for a note, **Shift+Insert** for a folder, **F2** to rename, **Ctrl+M** to move, or **Delete** for recoverable trash. For folders enter the complete vault-relative destination including the folder name. You can also drag a folder onto another folder or the Explorer heading, then confirm.

Close affected files first. NXMD may refuse a folder change when it cannot verify references, recovery or the entire operation within its limits. It never rewrites links to compensate. For recovery, close NXMD and move the retained folder from `.nxmd-trash/deleted-…` to a free location. Check all references before editing. See the [Sprint 6 guide](s6.md).

## Customize NXMD

Open the gear or press **Ctrl+,**. In Appearance, select Custom to edit colors. To share a palette, choose Import or Export and paste a full local JSON path. Export requires an unused name and creates the file immediately.

Editor previews local fonts, spacing, width and padding. Files & attachments controls **new** image imports and pastes. Choose the note folder, vault root or a folder relative to either. Existing attachments stay in place.

While Settings is open **Ctrl+S** saves preferences. Cancel discards the preview. [Settings guide](s5-settings.md) covers keyboard navigation, defaults and protected files.

## What survives restart

New profiles use protected workspace v5. NXMD remembers folders by vault and eligible committed carets in saved notes. With compatible geometry it can also restore a reading position. The caret takes priority. Changed files, reflow or delayed images can prevent placement. Undo, selection and window placement do not restore.

Existing profiles require explicit consent to upgrade. Read [portable storage and rollback](portable.md) first. Back up the entire installation and your vault separately. An older reader may refuse an upgraded workspace.

## If saving is interrupted

- Use **Ctrl+S** to save the note. Review pending recovery drafts with **Ctrl+Shift+R**. After a conflict or uncertain Move, preserve all versions and save a separate copy before resolving the paths. A checkpoint cannot guarantee the last keystroke.
- A workspace warning concerns the remembered session. NXMD makes bounded automatic retries for transient publication failures. If the warning persists, check access, free space and external changes. Use **Retry** after addressing the problem.
- At shutdown, **Keep open** cancels closing. **Retry** closes only after successful publication. **Close without saving workspace** may restore older tabs or a previous vault next time. It cannot bypass note or recovery protections.

## Limits

Large edits can retain whole-document Undo snapshots. Long-document end reveal and some Windows presentation and resource observations remain under investigation. Repeated Windows folder dialogs showed unexplained graphics resource growth on one system. Back up important work. No prior footprint exception applies to this executable.
