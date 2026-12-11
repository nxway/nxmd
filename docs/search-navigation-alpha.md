# nxmd v0.4.0-alpha — Search, Navigation & Performance Update

Find a note, jump to a passage and return to where you were. Your vault stays a folder of local Markdown files. Search runs offline, with no account, cloud service or persistent content index.

## Try it

- **Ctrl+P** opens Quick Open. Type part of a filename or folder path, choose a note or image with the arrow keys and press Enter. Paths distinguish notes with the same name.
- **Ctrl+F** finds literal text in the current note, including unsaved edits. Enter and Shift+Enter cycle through matches. Escape returns to the editor. A “source only” match is present in Markdown but hidden in the current preview.
- **Ctrl+Shift+F** searches the vault. Use Up, Down and Enter to visit results without leaving the search field. Click the document to edit it. Use Refresh after external content changes. Search ignores case, including Unicode folds such as Straße and STRASSE. Accents remain significant.
- **Ctrl+click** a local Markdown link or wikilink, or press **Ctrl+Enter** with the caret inside it. Try `[Plan](../Plan.md#Today)` or `[[Projects/Plan#Today|Plan]]`. Specify the vault-relative wiki path if two notes share a name.
- **Ctrl+Alt+Left** and **Ctrl+Alt+Right** go Back and Forward. The tab-bar arrows do the same. History holds up to 128 locations for the current vault in this session. An edited destination may reopen without restoring its old caret.

## Memory use on large notes

On controlled 4 MiB Windows fixtures, compact text decoration storage reduced median peak process private memory from 697.4 to 216.7 MiB for plain text and from 445.2 to 219.1 MiB for table-heavy Markdown. In a separate paired test, reserving layout rows to the document's line count saved a further median 41.36 and 47.72 MiB respectively against the first optimization. These are separate comparisons. Do not add the numbers or assume the same savings for other documents, hardware or workloads. [Measurement details](https://github.com/nxway/nxmd/blob/v0.4.0-alpha/docs/performance-program-report.md)

## Install or upgrade

1. Back up your vault and test this alpha on a copy. Target platform is Windows 10/11 x64 with Direct3D and the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). Hosted Windows testing cannot certify every desktop, GPU or clean installation.
2. Compare the ZIP's SHA-256 with SHA256SUMS.txt using PowerShell `Get-FileHash .\nxmd-v0.4.0-alpha-windows-x64.zip`. The app is unsigned and SmartScreen may warn. Verify the source and follow your security policy.
3. Extract the **whole ZIP** to a new writable directory outside your vault. If upgrading from v0.3.0-alpha, close nxmd, back up the old installation and copy its entire `data` folder beside the new executable **before first launch**. Keep the original for rollback. Never merge recovery folders or run both copies on the same vault.
4. Run nxmd.exe, check the restored tabs or use Ctrl+O to choose your vault. Review pending drafts with Ctrl+Shift+R. The package includes PORTABLE.md, README-WINDOWS.md, the license and third-party notices.

## Known alpha limitations

Vault Search retains up to 500 result snippets, limits queries to 4 KiB and skips notes over 8 MiB. Check the skipped and incomplete indicators. Opening a cold link may wait on disk. Large documents still use full-document layout and full-text Undo snapshots. Repeated external-change checks can add I/O. Very large notes have shown end-of-document reveal issues. Scrolling can briefly lag rapid typing.

If session publication fails, nxmd reports an error and may restore older tabs or a previous vault on restart. There is no automatic retry for that failed publication. Check your saved files and recovery drafts separately. Keep the application data directory outside your vault. Windows may retain its own execution traces.

Long-term native resource bounds, physical display behavior and broader IME coverage remain under observation. Historical selection-paint and image-readiness observations have unresolved causes.
