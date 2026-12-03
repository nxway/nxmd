# nxmd v0.3.0-alpha · Foundation release candidate

**Your Markdown stays in your vault.** Open a local folder, edit plain Markdown in a native Live Preview window and use the same files in other tools.

- **Portable on Windows.** Extract the whole ZIP to a writable folder and run nxmd.exe. Your session, recent vaults, recovery records and logs travel in the adjacent data folder. Close nxmd before moving the installation. Keep your vault backed up separately.
- **More reliable editing.** Mixed line endings, Unicode text, multiline selections and committed Japanese IME input retain their source representation. Undo and Redo work with the editor's saved changes.
- **Tables fit the available space.** Cells wrap and spanning cells share column space. Very wide tables still scroll. Drag a grip to save a manual width, including on right-to-left tables. Resizing the window leaves the Markdown alone.
- **Local images and safer saves.** Insert a clipboard bitmap into a note or open a vault image in a read-only tab. Autosave detects external conflicts. Pending drafts can be reviewed and saved to a separate copy.

This unsigned alpha targets Windows x64 desktops. The hosted test environment is Windows Server 2025 x64. Physical display timing, GPU residency and compatibility across Windows 10/11 versions and drivers remain open. Very large edit histories can consume substantial memory. If saving the session fails, the next launch may restore an older tab or vault. Review the error before closing. GIF/WebP previews display the first frame. Search, wikilink navigation and a settings UI are deferred.

## Manual acceptance · disposable vault only

Record the package commit and SHA-256 from package.json, Windows edition/build, GPU and driver, display resolution, scaling and refresh rate. Keep a copy of the original fixture for comparison. Record the observed result for each check.

1. Extract the ZIP into a fresh writable folder with a space in its name. Run nxmd.exe from Explorer, then close it and launch from a different working directory. Check that the session and logs appear under data beside nxmd.exe.
2. Open a disposable vault, create a note, type a heading and a paragraph containing Cyrillic, Japanese and emoji. Drag a selection across multiple lines, copy into another text editor and compare it with the selected source. Undo and redo an edit.
3. Open a five-column exercise table. Narrow and widen the window, wrap a long cell, reach the last column of an oversized table and drag a column grip. Compare the source before and after automatic reflow. Save and reopen to check the manual width.
4. Paste a local bitmap into a note. Verify the new image file beside the receiving note and inline preview. Open the image tab and switch back to the note.
5. Press Ctrl+S, close and reopen the note, and compare the file in another editor. Also let an ordinary edit autosave. For an external conflict, use a second disposable note and confirm the external version survives.
6. Switch to a second disposable vault with Ctrl+O. Reopen notes, toggle the sidebar and restart without a vault argument. Check the restored vault, tab order and sidebar. Close nxmd, move the installation together with data and repeat.
7. On your real display, type, select, scroll, resize and switch tabs at your normal DPI. Record stalls, clipping, focus problems or visible lag. Report the exact gesture and fixture for any failure. A clean desktop without Rust or Visual Studio provides the strongest runtime check.

### Desktop stabilization retest

- Hold Enter until the text scrolls, paste a wrapped paragraph, then use Up, Down, Backspace, Undo and Redo. Scroll away while idle and check that the viewport stays there.
- Right-click ordinary text and choose **Insert Table**. Type in the header, tab to another cell, undo, save and reopen. Repeat the three-column Russian price table at your normal display scale. Check the right edge, last-column hit target and active outline with the sidebar both open and hidden.
- Select across an empty line in both directions. Check the visible break marker and copy the selection. Apply a text color, click elsewhere, and undo. A selected range can reveal its Markdown delimiters. After leaving the range, each colored line should show styled text. Compare the original Unicode content and line breaks.
- Hide the sidebar and check the active line in a wrapped paragraph, then select text and enter a table. Try opening a folder containing the portable data directory. Verify the explanation and dismiss it.
- Paste and drop images into a nested note. Confirm sibling files, unique names, portable Markdown and unchanged older references. Rename the note, then try moving it to another folder with a conflicting image name.

Send the owner verdict, environment and observations with the tested package hash. Manual approval is pending.
