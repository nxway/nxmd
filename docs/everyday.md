# Open a Markdown file and replace text

Sprint 7 development build for Windows x64. The public release remains [NXMD 0.5 Beta](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta). This unsigned build retains the 0.5 Beta version label. Identify it by the build commit in `package.json` and the hashes in its accompanying receipt.

## Try it in a minute

1. Extract the **complete ZIP** into a new writable directory. Use a disposable copy of a note. Leave any existing installation and its `data` directory intact. Follow the [runtime and security guidance](windows-install.md).
2. In Windows, choose **Open with** and select that copy of `nxmd.exe` for a local UTF-8 `.md` file. Or click **Open File…** in NXMD, paste the full path and press Enter. **Ctrl+Alt+O** opens the same field with Explorer hidden. If that key produces text on your keyboard layout, use the button.
3. Press **Ctrl+H** and type a word. Use **Enter** or **Shift+Enter** to move between hits. Press **Tab** to enter a replacement. Read the **Source** row, including punctuation hidden by Live Preview. Press **Ctrl+Enter** to change one occurrence. Leaving the replacement empty deletes that match.
4. **Esc** returns to the editor. Try **Ctrl+Z**, **Ctrl+Y** and **Ctrl+S**. Reopening the same file with the same installation activates its existing editor. If a modal dialog or input composition is in progress, finish it first.
5. For a separate copy, choose **Save a Copy…** and enter a new, unused local `.md` path in an existing folder. The original remains open and still autosaves. Do not use this command as Save As.

## Which files belong to the workspace?

| Opened item | Behavior |
|---|---|
| A file selected on a fresh launch | The remembered vault stays closed. Launch NXMD normally next time to return to it. |
| A verified file in the current vault | Uses a normal vault tab, with the usual search, image and session behavior. |
| A file outside the active vault | A temporary tab shows its full path. No catalog, directory watch, vault history entry or automatic reopen. A vault switch retires this tab after the ordinary save checks. |
| A relative link or embedded image in a temporary tab | Source stays intact. Open the containing folder as a vault with **Ctrl+O** to work with related files. **Ctrl+Shift+O** lists recent vaults. |

**Ctrl+F** still browses matches. Replace is literal and limited to the active editor. It uses committed source, including unsaved edits. A stale hit, composition, unsafe boundary or clipped source preview cannot authorize an edit. Shorten the search or widen the window if the exact match does not fit. After the last hit, press Enter to wrap. A real replacement makes one Undo step. Replacing with identical text advances without changing the note.

## When a save is refused

Keep the tab open. For an edit made in place, **Inspect disk** lets you compare the saved version. Use **Save a Copy…** to preserve your edited text under a new name. If the file itself was replaced, inspection and reload may also be refused. Preserve the draft or copy and reopen the replacement explicitly. Do not delete the original, a transaction folder or your recovery data while resolving a conflict. After a crash, **Ctrl+Shift+R** opens recovery review. Review a published draft and save a separate copy before deciding what to keep. Input after the last completed checkpoint can be lost. See [save and recovery](reliability.md).

There is no installer, file association change, recent-files database or workspace upgrade for these features. A second installation has its own profile and editor ownership. Avoid editing the same note from multiple installations.
