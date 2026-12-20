# NXMD for Windows x64

Development builds include the C1.1 icon and Graphite, Dark and Bright palettes. Run `nxmd.exe` for Graphite, or pass `--theme=dark` or `--theme=bright` before an optional vault path. No setting is written. Keep the executable name and portable folder structure unchanged. These changes are newer than the v0.4.0-alpha release. Verify the commit and executable digest in `package.json` for the exact build.

Development archives include [build notes](windows-development.md) with the exact source and executable hash, [installation instructions](windows-install.md) and [portable guidance](portable.md). Keep historical release notes tied to their own public archive.

## Windows release validation

Download the `nxmd-windows-x64-v0.4.0-alpha-<commit>` artifact from a completed **Windows release** GitHub Actions run, extract the ZIP, and run `nxmd.exe`. Use a copy of your vault for initial testing. This unsigned pre-release application may trigger a Windows SmartScreen reputation warning. Check the trusted download source and compare the published archive hash and executable hash before deciding whether to run it. Follow local security policy.

The artifact is uploaded after tests, release compilation and dependency inspection, before the GUI smoke test. Check the smoke-test step and the separate `nxmd-windows-validation-<commit>` artifact before treating the run as validated. A downloadable executable does not imply the entire workflow passed.

For the public prerelease, use the [Windows x64 ZIP and SHA256SUMS.txt](https://github.com/nxway/nxmd/releases/tag/v0.4.0-alpha). Compare both the archive and extracted nxmd.exe with the published hashes. Check package.json for the version, source commit, architecture and executable hash. Preserve the original Actions archive byte for byte when publishing. The default policy requires the portable footprint check and a separate native dialog run on each exact executable.

**CONDITIONAL PASS — owner-accepted, portable footprint verification deferred.** For v0.4.0-alpha only, the owner authorized publication of the archived executable with SHA-256 `8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b`. Native dialogs passed. Footprint is UNVERIFIED because observer qualification failed before the traced workload. The prior PERF-02 exception remains separate. Every subsequent executable requires the default check. See the [release record](release04-validation.md).

## Runtime requirements

* Windows 10/11 x64 is the intended desktop target. CI uses `windows-latest` (Windows Server); this does not establish Windows 10 compatibility.
* GPUI uses native Windows rendering and text APIs. A compatible graphics driver and Direct3D support are required. A hosted runner may have different graphics capabilities from a desktop.
* The accepted Windows build directly imports VCRUNTIME140.dll and Universal CRT APIs. Have the **Microsoft Visual C++ Redistributable v14 x64** installed. The artifact's `native-dependencies.txt` records exact imported DLLs; the hosted runner already has development runtimes and cannot establish clean-machine availability. Install Microsoft's official x64 redistributable if Windows reports missing `VCRUNTIME140*.dll` or `MSVCP140*.dll`: https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist
* No Rust installation, Node.js, Electron, Chromium, WebView2 runtime, or bundled browser engine should be required. The package step inspects PE imports and the Windows runtime dependency tree and rejects known browser dependencies. GitHub's own JavaScript-based automation actions run only on the build machine.

## Reproduce

Install Rust stable x64 MSVC, Visual Studio C++ Build Tools and Windows SDK:

```powershell
rustup component add rust-docs
cargo test --locked --no-default-features
cargo build --locked --release
cargo test --locked --release --bin nxmd
./scripts/windows-package.ps1
./scripts/windows-smoke.ps1 -Executable ./target/release/nxmd.exe
```

The smoke test uses a temporary vault and a disposable portable executable directory. It checks native window creation, responsiveness, typing and selection undo/redo, targeted context actions, mouse/middle tab closing, external-conflict close protection, unchanged note bytes and graceful exit. It also exercises native bitmap clipboard import, automatic image discovery, image tabs and restart, corrupt-image errors, standard/Obsidian image painting, source preservation and a large image directory. It does not certify IME, Windows shell drag-and-drop or exhaustive editing correctness. No personal vault is used.

`artifacts/` contains the executable, its SHA-256 digest, commit, compiler/runner details, native import report and Windows Rust dependency tree. Workflow logs contain compilation and test output. The package includes the application license, modified-fork and embedded-component notices, the transitive Windows license index and the Rust standard-library copyright file. The packaging check records Authenticode status and release identity in package.json. The application version comes from Cargo and appears in its startup log. See RELEASE-NOTES.md in the ZIP for development scope and limitations.

## Dialog crash fix and diagnostics

File/folder pickers and the trash confirmation now use GPUI's asynchronous native
prompt APIs. On Windows, GPUI owns the dialog, serializes requests and runs the
modal loops on bounded persistent COM apartment workers for independent owners. NXMD no longer invokes rfd
synchronously while a GPUI event handler holds application state.

Diagnostic files are written per process under `data/logs`.
They include startup, dialog request/completion and error messages. Rust panics
include a forced backtrace. A best-effort native unhandled-exception handler
records the exception code to a pre-opened file without allocating, then leaves
normal Windows crash handling in place. Forced termination, stack exhaustion or
severe corruption cannot be guaranteed to produce a log. These files are local;
they are not uploaded by the application. Bounded retention runs at startup.

The Windows smoke test exercises all six dialog entry points, accepts a vault
and a new note through the real native dialogs, checks cancellation and owner
re-enabling, verifies unchanged existing note bytes, and checks persistent panic
logging using a separate `nxmd.exe --test-panic-log` process. That diagnostic
switch intentionally exits with a panic; it is not a normal launch command.

## Retesting an existing executable

Dispatch **Windows dialog regression** on the same commit as the executable's
successful **Windows release** run, supplying that release's numeric run ID as
`source_run_id`. The workflow compares the artifact's `commit.txt` with the
checked-out test commit before launching the executable. A mismatched artifact
fails with both commit IDs and a correction instruction; `provenance.json` is
retained in the results. Selecting a newer workflow ref does not rebuild an old
artifact. The context test also accepts Save as copy and compares the copied
bytes with the right-clicked note while checking that the unrelated active note
remains unchanged.
