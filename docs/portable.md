# Portable storage

Extract the Windows x64 ZIP into a writable directory and run `nxmd.exe`. To move it, close NXMD and move the whole installation, including `data`. Launching from a shortcut or another working directory uses the same data. The vault is a separate directory of ordinary files. The session remembers absolute vault paths. Select the vault again if its path or drive letter changes. Pending drafts preserve the original vault and note paths for review.

| State | Through F1 | Portable installation |
| --- | --- | --- |
| Session, tabs, active note and sidebar | Windows local application data, under `nxmd/session.json` (XDG/HOME fallback) | `data/profile/session.json`, with atomic staging in its parent |
| Recovery generations and file leases | `nxmd/recovery-v1/doc-*/` in the old profile | `data/profile/recovery-v1/doc-*/`, including checkpoint staging |
| Bounded diagnostics and crash log | `nxmd/logs/` in the old profile | `data/logs/` |
| Installation ownership and migration | Per-draft leases only | `data/instance.lock` and temporary `data/.import-*/` |
| Images and derived editor state | Memory | Memory |

The directory containing the running executable determines the root. Future application-owned settings and persistent caches belong under this root. Before opening the editor, startup tests session-file writes and creates a uniquely named recovery slot under the portable recovery root. It locks the lease, publishes two successive checkpoints, retires the second generation and checks that the lease and directory were removed. Failure stops startup with the operation and location. A process killed during this check can leave a `.preflight-*` directory. Draft discovery and legacy import ignore that namespace. Later changes to permissions, available space or media can still interrupt recovery. The normal checkpoint, save and close protections continue to apply. Startup errors appear in a native Windows dialog. An existing malformed session is retained for inspection. Keep vault and application data directories disjoint. A vault can sit beside `data` in the installation. Back up or move such a vault separately before removing the installation.

One editor or migration owns an installation at a time. The OS releases its file lock on process exit or death. The empty lock file can survive a clean shutdown. Leave it in place. A second editor using a separate installation has its own profile. Ordinary vault conflict checks still apply if both edit the same notes. The diagnostic panic probe only owns a log and cannot open an editor. Use a local filesystem with working file locks and same-volume rename. Close NXMD before moving files, disconnecting media or changing directory permissions.

## Upgrading a portable installation

Use the portable copy procedure below for an existing portable installation. The legacy migration command is only for versions that used the Windows profile. Navigation history is session-only. If NXMD reports a session write error, recheck the vault and tabs on restart because the last successful session may be older.

Close NXMD and back up the entire installation, including pending recovery records in `data`. Back up your vault separately. Extract the new ZIP into a **new writable folder**. Before launching it, copy the old portable `data` directory into that folder. Keep the old extraction intact for rollback. Launch the new executable, verify the expected vault, tabs and recent history, and review pending drafts with Ctrl+Shift+R. Use one installation at a time with the same vault. A rollback to a backup restores that session snapshot. Preserve newer drafts and note edits before rolling back.

## Remembering Explorer folders

These instructions apply to [viewport-enabled builds](document-viewport.md), after the public v0.4.0-alpha. New installations use workspace v5. Existing profiles keep their current format and behavior, including v4 carets. To upgrade, choose **Remember positions…** at the bottom of Explorer and confirm **Upgrade workspace**. This also enables folders on six-field profiles and carets on pre-v4 profiles. With NXMD closed, you can instead run `Start-Process .\nxmd.exe -ArgumentList --upgrade-session -Wait -PassThru` in the installation directory. The command needs an existing older session and exits after the upgrade. Check for exit code zero.

Make a copy of the entire installation before upgrading. The upgrade also preserves the original session bytes in the matching file under `data/profile`, named `session.v1.backup.json` for six-field sessions, `session.v2.backup.json` for Explorer sessions, `session.v3.backup.json` for placement profiles or `session.v4.backup.json` for caret profiles. Window data is preserved without applying it. NXMD refuses to replace a different backup. If interrupted, keep the files together and check which session is present. If the older session and backup still match, repeat the explicit command. A completed upgrade opens normally. The backup cannot recover later edits or drafts.

NXMD remembers a collapsed caret in a saved Markdown file. The active note uses it on startup. Other notes use it when first activated. When the caret was visible, NXMD can also remember the first visible text row and how much of it was clipped. A compatible view gets one adjustment to show that text at about the same height. A change of window size, wrapping, display scale or image geometry can leave just the caret restored. The caret takes priority if you scrolled away from it, or if the top row was a table or image. Typing, clicking, scrolling or navigating takes control immediately. A changed or replaced file, a missing filesystem identity, an invalid boundary or an explicit navigation target can prevent restoration. Selection, Undo, exact scroll position and unsaved draft locations are excluded. [Workspace details](document-caret.md) include retention and privacy limits.

**Older NXMD builds cannot open this upgraded workspace.** For rollback, close the current app, preserve the current installation and its recovery data, and use your separate pre-upgrade installation. The vault files are shared. Check for pending drafts before switching versions.

Each verified local vault remembers its own folders. Collapse a parent to hide its children. Expanding it again restores any expanded children. A moved or replaced vault starts with the default tree. Folder preferences do not locate a moved vault or change a note. See the [storage limits and compatibility checks](explorer-restoration.md).

## Importing an existing Windows profile

1. Close **all** old NXMD processes and keep the original vault and profile. Use a fresh extraction of the new binary, before its first ordinary launch. A populated portable profile can be preserved by choosing another extraction.
2. In PowerShell, run `$p = Start-Process .\nxmd.exe -ArgumentList --migrate-legacy -Wait -PassThru` and check `$p.ExitCode`. Zero means the import was published. An error dialog describes a refusal.
3. Launch the new executable normally. Check the reopened vault and tabs. Review pending drafts with Ctrl+Shift+R before removing any installation or backup.

Only this explicit command reads `%LOCALAPPDATA%\nxmd`. It copies the validated session, supported checksummed draft records and newly created empty lease files. Legacy logs and unrelated files stay behind. It locks the source draft leases through publication, rechecks the slot list and session, syncs copied files and publishes the profile with a single no-overwrite directory rename. A busy lease, malformed record, inaccessible source or destination collision aborts the import. The old format has no installation-wide lock. Closing legacy processes prevents new drafts or session edits after the snapshot. The procedure provides process-interruption recovery. Filesystem and hardware behavior govern power-loss durability.

An interrupted import may leave a hidden `.import-*` directory. While an incomplete stage is present and no published profile exists, ordinary startup stops. Retry the import after closing the old editor. The abandoned stage is ignored during retry and can be inspected and removed after checking the new profile. A completed import refuses to run again in the same extraction. To roll back, close the portable editor, retain its entire directory (including any newer drafts), and reopen the legacy installation with its original profile. Notes saved to the vault are shared user files. Rolling back a profile does not rewind those files.

## Recent vaults on Windows

Open Vault records the selected directory in NXMD's portable session history. Reopening a vault moves it to the front of the list, which holds up to ten entries. In the pinned gpui-pre-windows 0.3.12 backend, the single directory-only request adds `FOS_DONTADDTORECENT` so the shell skips Recent Documents registration. Keep this option scoped to Open Vault when rebasing the fork or adding picker callers. File-open and Save As retain their native history policies. Existing Windows history entries are preserved.

## Write boundaries and validation

The vault owns notes, attachments, recoverable `.nxmd-trash` entries and same-directory save, import and displaced-file transaction evidence. Preserve such evidence when resolving conflicts. NXMD uses explicit same-directory temporary files for these operations. The image cache and vendored editor operate in memory. The Windows GPUI backend uses COM shell dialogs, Windows text services, Direct3D and system fonts. NXMD does not configure a registry settings store, install services or request persistent jump-list updates. Windows shell history, Prefetch, WER and driver-managed caches have independent lifecycles.

Each development executable requires its own qualified footprint capture and separate native dialogs. A trace only covers the tested workload and observed interval. Workspace publication uses bounded automatic retries for transient failures. If publication remains blocked, protect your notes and drafts and inspect the warning before closing.

### Historical validation example · earlier builds only

The Windows workflow described here predates the mandatory footprint gate. The original procedure copies the production executable into disposable installations and runs it against disposable vaults. It exercises relocation, an unrelated working directory, access-denied startup, independent profile import, repeated restore and crash recovery. A bounded kernel file/registry ETW capture accompanies one startup, edit, autosave and close. On an idle hosted runner, a supplemental Microsoft-signed Process Monitor capture records resolved write paths where available. Its download, driver and trace files belong to the test harness. Trace status and PID-filtered events are in the validation artifact under `portable/`. The trace covers the recorded process and interval. It cannot certify every dependency path, kernel-completed write, shell helper, crash, driver or Windows version. Setup and test harness outputs are separate from application data.

A hosted Windows sample at `62f4aaf` recorded 139 write-related operations during an edit of a disposable note. Process Monitor resolved the file writes to the portable profile, bounded log, vault save transaction, and NTFS volume metadata (`$LogFile` and `$Mft`). The two registry value writes went to Windows Notifications and Background Activity Moderator keys. Three registry operations set handle tags. This evidence describes that interval. Its IME probe passed its content checks and exposed a separate test teardown race while removing the disposable executable. [Trace and native test artifacts](https://github.com/nxway/nxmd/actions/runs/46503910611)
