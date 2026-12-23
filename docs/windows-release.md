# NXMD 0.5 Beta · Windows x64

[First launch, upgrading and backups](windows-install.md) · [Beta notes](beta-notes.md) · [Portable storage](portable.md)

The unsigned package includes C1.1 at every tile size, Settings, protected workspace v5 and the source and executable identities. Run `nxmd.exe` normally for saved preferences. The optional `--theme=dark` or `--theme=bright` before a vault path applies only to that launch.

## Windows release validation

[Beta evidence and checksums](beta/validation.md) · [Captured examples](beta/gallery.md)

Use `nxmd-windows-x64-v0.5.0-beta-<commit>` from **Windows release**. Authenticate the original Actions ZIP, package.json, source commit, executable and guides. Require the complete aggregate, including independent functional and indexed footprint results, then the separate same-run authenticated dialog workflow. Artifact availability alone does not establish acceptance.

## Publication

[NXMD 0.5 Beta](https://github.com/nxway/nxmd/releases/tag/v0.5.0-beta) was published as a GitHub prerelease on 23 December 2026 at 09:21:46 UTC. [Windows x64 ZIP, 7.47 MiB](https://github.com/nxway/nxmd/releases/download/v0.5.0-beta/nxmd-0.5-beta-windows-x64.zip) · [SHA256SUMS.txt](https://github.com/nxway/nxmd/releases/download/v0.5.0-beta/SHA256SUMS.txt) · [Independent public verification and digests](beta/publication.md)

The independent reviewer fast-forwarded main from `ffde3bf` through the owner-approved `4b12955` and the documentation correction at [d91e466](https://github.com/nxway/nxmd/commit/d91e466869543d3b96d55340ffaa3e98e940dbd1). The annotated tag `v0.5.0-beta` points to [442a9de](https://github.com/nxway/nxmd/commit/442a9de2110228f7edb67f953f91d04af7d1cb40), the exact build source. Production, tests, workflows, packaging and embedded resources match. The [automatic tag run](https://github.com/nxway/nxmd/actions/runs/51296626969) was cancelled before release compilation. All acceptance evidence belongs to the original build.

Release 494247765 kept both staged assets. The release notes distinguish new per-vault Explorer and reading-position restoration from navigation already shipped in 0.4. After an anonymous download matched the approved ZIP, [643263b](https://github.com/nxway/nxmd/commit/643263b8434646e058e6f9a63769ac8f65972846) enabled the direct README download. All earlier release asset IDs, sizes and digests were preserved. The [preparation record](beta/validation.md) and [original verdict](beta/independent.md) describe the period before publication.

GitHub parsed all three issue forms without errors. Filing issues requires sign-in. GitHub denied permission to update the About description through the release integration. This metadata task remains separate from the verified distribution.

## Historical decision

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

The smoke test uses a temporary vault and a disposable portable executable directory. It checks native window creation, responsiveness, typing and selection undo/redo, targeted context actions, mouse/middle tab closing, external-conflict close protection, unchanged note bytes and graceful exit. It also exercises native bitmap clipboard import, automatic image discovery, image tabs and restart, corrupt-image errors, Markdown and wiki-style image painting, source preservation and a large image directory. It does not certify IME, Windows shell drag-and-drop or exhaustive editing correctness. No personal vault is used.

`artifacts/` contains the executable, its SHA-256 digest, commit, compiler/runner details, native import report and Windows Rust dependency tree. Workflow logs contain compilation and test output. The package includes the application license, modified-fork and embedded-component notices, the transitive Windows license index and the Rust standard-library copyright file. The packaging check records Authenticode status and release identity in package.json. The application version comes from Cargo and appears in its startup log. See RELEASE-NOTES.md in the ZIP for features and limitations.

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
