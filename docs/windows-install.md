# NXMD 0.5 Beta for Windows x64

Your notes. Your files. Your machine.

## First launch

1. Download `nxmd-0.5-beta-windows-x64.zip` and `SHA256SUMS.txt` from the same trusted NXMD release. This is an unsigned prerelease. Check the source and compare both hashes before running anything. In PowerShell, from the download folder, run the following command.

   ```powershell
   Get-FileHash .\nxmd-0.5-beta-windows-x64.zip -Algorithm SHA256
   ```

2. Use **Extract All** into a new writable local folder. Keep the whole package together. In PowerShell inside that folder run `Get-FileHash .\nxmd.exe -Algorithm SHA256`. Both results must match their respective entries in `SHA256SUMS.txt`. Stop on any mismatch. The source commit and executable hash are also in `package.json`.
3. **Upgrading from 0.4?** Follow the next section before first launch. For a fresh installation, double-click `nxmd.exe`. Windows SmartScreen may warn about an unfamiliar unsigned executable. Follow your security policy. If you cannot verify the download, leave it closed. Keep your security software enabled.
4. Create an empty folder in Explorer or choose an existing folder of Markdown files. Open it with **Ctrl+O**. This folder is your vault. Keep it separate from the application's `data` directory. Try a copy of important notes first.
5. Choose **New Note**, name the file and start writing. Press **Ctrl+S** to save now. Open **Settings** with **Ctrl+,** to choose a theme, set text size and select where new images go.

## Upgrading from v0.4.0-alpha

- Review drafts in the old app with **Ctrl+Shift+R**. Save or keep each version you need. Close every instance. Back up the entire old installation including `data` and back up your vaults separately.
- Extract the beta to a **different, empty folder**. Copy your old `data` directory into it before launching. Never merge profiles, overwrite the old executable or run both copies on the same vault at once. The Windows-profile import command is unnecessary for 0.4.
- Check your vault, tabs and drafts in the beta. Older sessions keep their format initially. To remember folders and reading positions, choose **Remember positions…** in Explorer, then **Upgrade workspace**. This creates a protected workspace v5 and keeps a byte-exact backup of your previous session. If refused, keep both files and resolve the reported problem.
- Close and reopen the beta to verify your upgrade. **Earlier versions cannot read v5.** To roll back, first save and safeguard newer notes and drafts, close the beta, preserve its entire folder and return to your untouched old installation. Restoring a profile does not reverse edits to vault files. See [Portable storage](portable.md).

## Fully portable

Carry the entire closed application folder on a local disk, external drive or USB stick with working locks and atomic renames. Eject safely. Settings, custom colors, workspace, logs and recovery live under `data` beside `nxmd.exe`. Vaults travel separately. Reopen them if a drive letter or absolute path changes. No installer, sign-in or cloud connection is required. Windows and its dialogs may maintain their own history.

## Help with startup and recovery

- Target platform is Windows 10 or 11 x64 with Direct3D and compatible graphics drivers. If runtime DLLs are missing, install the official [Microsoft Visual C++ v14 x64 Redistributable](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). See `native-dependencies.txt` for imports. Hosted validation does not establish compatibility with every clean machine.
- Do not run inside the ZIP or from a read-only directory. Check available space, permissions and whether another instance owns the installation. Do not delete lock files or recovery records to bypass a warning.
- If changes conflict, preserve both versions and save a separate copy before resolving the conflict. After a crash, inspect **Ctrl+Shift+R** before editing. The last keystrokes may not have reached a checkpoint. Review `data/logs` locally for errors. These files can contain private paths.
- Keep the included license, dependency notices and redistribution material with the program.
