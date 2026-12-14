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

For v0.3.0-alpha → v0.4.0-alpha, use the portable copy procedure below. The legacy migration command is only for versions that used the Windows profile. Navigation history is session-only. If NXMD reports a session write error, recheck the vault and tabs on restart because the last successful session may be older.

Close NXMD and back up the entire installation, including pending recovery records in `data`. Back up your vault separately. Extract the new ZIP into a **new writable folder**. Before launching it, copy the old portable `data` directory into that folder. Keep the old extraction intact for rollback. Launch the new executable, verify the expected vault, tabs and recent history, and review pending drafts with Ctrl+Shift+R. Use one installation at a time with the same vault. A rollback to a backup restores that session snapshot. Preserve newer drafts and note edits before rolling back.

## Remembering Explorer folders

This applies to builds with per-vault Explorer restoration, after the v0.4.0-alpha release. A new installation uses the protected workspace format. An existing six-field workspace stays in legacy mode until you choose **Remember folders…** at the bottom of Explorer, then **Upgrade workspace**. Cancel keeps folder changes temporary. With NXMD closed, you can instead run `Start-Process .\nxmd.exe -ArgumentList --upgrade-session -Wait -PassThru` in the installation directory. The command needs an existing legacy session and exits after the upgrade. Check for exit code zero.

Make a copy of the entire installation before upgrading. The upgrade also preserves the original session bytes in `data/profile/session.v1.backup.json`. NXMD will refuse to replace a different backup. If the upgrade is interrupted, keep the files together and check which session is present. When the legacy file and backup still match, repeat the explicit command. A completed upgrade opens normally. The backup is evidence of the prior workspace and cannot recover later edits or drafts.

**Older NXMD builds cannot open this upgraded workspace.** For rollback, close the current app, preserve the current installation and its recovery data, and use your separate pre-upgrade installation. The vault files are shared. Check for pending drafts before switching versions.

Each verified local vault remembers its own folders. Collapse a parent to hide its children. Expanding it again restores any expanded children. A moved or replaced vault starts with the default tree. Folder preferences do not locate a moved vault or change a note. See the [storage limits and compatibility checks](explorer-restoration.md).

## Remembering the main window on Windows

In the [window restoration build](window-restoration.md), new installations use protected session version 3. NXMD remembers one normal window position and size for the portable application across all vaults. Closing while maximized reopens maximized and keeps the normal size for Restore Down. Closing while minimized reuses the last non-minimized state. Other windows and dialogs have no saved placement.

If you already use Explorer restoration (version 2), you can keep using that format until you want window restoration. Back up the entire installation as described above. Choose **Remember window…** in Explorer and confirm **Upgrade workspace**, or use the same explicit command while NXMD is closed. Six-field profiles use **Remember folders…** to enable both features together. Cancelling leaves the previous format in use. The upgrade keeps the exact previous session as `session.v2.backup.json` or `session.v1.backup.json` beside `session.json`. A v2 upgrade leaves the v1 backup alone. Never delete a conflicting backup just to dismiss an upgrade error.

A different monitor setup can change the restored position. NXMD fits the window to the available work area and falls back to the primary display when the saved display is unavailable. Invalid session data stops startup to protect the file. Preserve the installation before troubleshooting. Earlier builds, including the Explorer-only build, cannot use a v3 session.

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

The Windows workflow copies the production executable into disposable installations and runs it against disposable vaults. It exercises relocation, an unrelated working directory, access-denied startup, independent profile import, repeated restore and crash recovery. A bounded kernel file/registry ETW capture accompanies one startup, edit, autosave and close. On an idle hosted runner, a supplemental Microsoft-signed Process Monitor capture records resolved write paths where available. Its download, driver and trace files belong to the test harness. Trace status and PID-filtered events are in the validation artifact under `portable/`. The trace covers the recorded process and interval. It cannot certify every dependency path, kernel-completed write, shell helper, crash, driver or Windows version. Setup and test harness outputs are separate from application data.

A hosted Windows sample at `62f4aaf` recorded 139 write-related operations during an edit of a disposable note. Process Monitor resolved the file writes to the portable profile, bounded log, vault save transaction, and NTFS volume metadata (`$LogFile` and `$Mft`). The two registry value writes went to Windows Notifications and Background Activity Moderator keys. Three registry operations set handle tags. This evidence describes that interval. Its IME probe passed its content checks and exposed a separate test teardown race while removing the disposable executable. [Trace and native test artifacts](https://github.com/nxway/nxmd/actions/runs/46503910611)
