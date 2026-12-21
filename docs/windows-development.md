# NXMD · Windows x64 development build

This is a test snapshot. Its application version may match a public prerelease. Use the exact source commit and hashes to identify it. See [installation and verification](windows-install.md) before launching.

## Working with notes

- Open a local vault with **Ctrl+O**. Markdown stays in ordinary files. NXMD works offline. Graphite is the initial default. Use `--theme=dark` or `--theme=bright` for that launch.
- Use **Ctrl+P** for Quick Open, **Ctrl+F** for Find and **Ctrl+Shift+F** for Vault Search. Opening a Vault Search hit keeps focus on its query. Click the document to edit it.
- Follow a local link or wikilink with **Ctrl+click** or **Ctrl+Enter**. Use **Ctrl+Alt+Left** and **Ctrl+Alt+Right** for Back and Forward. History lasts only for this vault session.
- Image tabs are read-only. Closing a tab leaves its file in place. Confirming Trash moves a Markdown note into a unique folder under `.nxmd-trash` in the vault. To recover it, close NXMD and copy the retained file to a free name. Check relative attachments before resuming edits.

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

Large edits can retain whole-document Undo snapshots. Long-document end reveal and some Windows presentation and resource observations remain under investigation. Viewport closure remains blocked. This archive carries no release approval or footprint exception.
