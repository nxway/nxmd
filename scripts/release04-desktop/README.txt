nxmd v0.4.0-alpha | Private Windows footprint verification kit
=============================================================

For the owner on a disposable interactive desktop. This is an unsigned,
unreleased test package. The kit does not publish, install or upgrade nxmd.
A PASS covers only the fixture and executable below. No previous footprint
exception applies.

Before you start
----------------
* Use a clean, unlocked Windows 10/11 x64 VM with a snapshot, an interactive
  local administrator account, English Windows/Procmon event labels, US
  keyboard, Direct3D, VC++ v14 x64 runtime and at least 6 GiB free on a local
  NTFS temporary drive. Use the built-in 64-bit Windows PowerShell 5.1.
  No Python, Rust or compiler installation is needed.
* No personal work or shared vaults. Disconnect shared folders, close other
  applications, turn off IME for the probe, and close Process Monitor. The
  driver and kernel traces observe the WHOLE guest. The full evidence can
  include command lines, paths, usernames, environment variables and registry
  data. Never upload the raw directory publicly. Use a short local folder.
* Verify the outer kit SHA-256 from the handoff with PowerShell
  Get-FileHash .\nxmd-v0.4.0-alpha-desktop-footprint-kit-4.21.zip
  Review the scripts. Use a VM where reviewed local scripts are permitted.
  Follow local policy for Internet-marked files. Extract the entire outer
  archive to a short new local folder such as C:\nx04. Keep the inner ZIP
  intact. Do not copy a personal profile or vault into this folder.
* Read https://learn.microsoft.com/sysinternals/license-terms first.
  The kit downloads https://download.sysinternals.com/files/ProcessMonitor.zip
  from Microsoft. To pre-stage it, place the same unchanged Microsoft ZIP
  beside Run.cmd. No third-party archive or separate EXE is needed.
  Microsoft software is not redistributed. The kit verifies the distribution
  hash before extraction, then the x64 tool hash, version, product name and
  valid Microsoft certificate. If the official download changes or trust
  cannot be verified, stop and keep the error. Never adjust the pins.

Run
---
1. Right-click Run.cmd and select Run as administrator. Confirm Y only
   in this disposable environment and if you accept the Microsoft license.
   The probe creates two temporary HKCU registry witness keys during the
   workload and one during qualification. It removes its own keys.
   Procmon may record EULA acceptance and load its signed driver in the VM.
2. Leave the desktop unlocked. Do not type, click or switch windows. Allow
   several minutes for capture export and analysis. Everything runs in a
   fresh %TEMP%\nx04-<random> folder printed at startup. No existing nxmd
   profile is imported. The isolated Trace.md starts as "controlled".
3. Read summary.json there. Only result PASS and exit code 0 are a positive
   receipt. Any error, absent report, suspected dropped events, interrupted
   session or unverified witness leaves the footprint UNVERIFIED. Do not
   keep rerunning. Preserve the directory, console error and VM snapshot.
   Inspect summary.json for private details before sharing it with the
   reviewer. Keep private-hashes.csv and raw files together for secure
   review. After evidence handoff, revert the disposable VM.

What the script does
--------------------
First, qualify a separate capture with an identified writer and check its
export before launching nxmd. Then start ONE uninterrupted Procmon recording
and a supplemental file/registry ETW trace. A fresh writer flushes known
portable, vault and outside file payloads, a cross-directory rename and
an HKCU value. Verify exact
readback, writer exit and marker progress in the backing PML. Launch the
hash-verified executable with an isolated profile from an unrelated working
directory, wait for focus and send Ctrl+End and x. Require "controlledx"
within 12 seconds and again after clean exit. Repeat the witnesses with
new identifiers after nxmd exits, before stopping either recorder.

The current download passed static Windows Authenticode verification.
signature.json is that receipt. The 4.21 capture path still needs real
desktop qualification. Before nxmd starts, the independent writer capture
must pass all witness checks and the observed PML v9 x64 index checks
(including event count, valid nonoverlapping offsets and file extent).
The matching UTF-8 CSV must contain the seven default English columns in
order and a complete quoted record for every indexed event. Unsupported
formats stop the run. The same checks apply to the workload.

The live marker scan only checks progress. It does not award a pass. The
final analyzer reads the full unfiltered CSV, reconciles the PML count,
requires ordered process start/exit events, checks actual file and registry
operations for each writer and analyzes all events under the nxmd PID.
The negative-control writes outside the two roots must belong to the
witness, never to nxmd. Both allowed trees need successful nxmd WriteFile
events. Successful rename and link targets are checked as well as origins.
Unclassified mutations fail the gate. System metadata, BAM, notifications
and handle tags remain separate. The ETL must contain PID-scoped evidence.
These checks do not prove zero OS activity or rule out every possible trace
loss. A locked backing file, absent marker, localization difference, hidden
event class or unsupported Procmon capture format can prevent qualification.

Private evidence includes fixture.pml and fixture.csv per capture, actor
identities, timestamps, destination counts, isolated files and logs, the
workload's monitor-writes.csv, events.etl and process-events.csv when available.
Failure can leave partial files. There is no need to read thousands of rows.
Test-Analysis.ps1 is an optional offline analyzer self-test. Its synthetic
results do not verify Windows or nxmd.

Pins
----
Original run 48864761607 / artifact 16565860012
Source e510d16131981ba1e4b456ddcb6e51dac07cf362
Release ZIP SHA-256
221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542
nxmd.exe SHA-256
8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b
Microsoft ProcessMonitor.zip 4.21 SHA-256
f4156a80f127f65d40decdcedc7c50720f7bdbc9f81dce34e3a2f8d9737b561f
Microsoft Procmon64.exe 4.21 SHA-256
29d4969de9fe274c1b89147612ecf7cf1df5e5ee3cb54daad6641fa9a64ff54f
Microsoft code signing certificate thumbprint
AB172913A2960A224809EE8A0C371CD47A079B72
Policy reference: nxway/nxmd scripts/footprint at the above source.
