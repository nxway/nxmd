# Testing an NXMD development build on Windows

## Before running

1. Obtain the ZIP from the intended **Windows release** workflow run in [nxway/nxmd](https://github.com/nxway/nxmd/actions/workflows/windows.yml). Match its commit to the one you intended to test. The workflow name describes the build type. An uploaded ZIP can precede a failed check.
2. Run `Get-FileHash .\download.zip -Algorithm SHA256` in PowerShell, substituting your ZIP name. Compare the result with the artifact digest for that run from a trusted source. Extract the entire ZIP into a **new writable folder** outside the vault. Do not mix files from different builds.
3. In the extracted folder run `Get-FileHash .\nxmd.exe -Algorithm SHA256`. Compare with the expected executable hash for that build, `package.json` and `SHA256.txt`. Compare `commit.txt` and the source in [the build notes](windows-development.md) with the workflow. Internal files alone cannot authenticate a download.
4. Check the aggregate result, default portable footprint gate and separate **Windows dialog regression** against this exact package. Missing results are unverified. A prior build's outcome cannot qualify this one.

## Start safely

Use Windows 10 or 11 x64 with Direct3D and compatible graphics drivers. If runtime DLLs are missing, install the official [Microsoft Visual C++ v14 x64 Redistributable](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist). See `native-dependencies.txt` for imports. Hosted validation does not establish compatibility with every clean machine.

The executable is unsigned. SmartScreen may warn. Stop on a mismatch or an untrusted source and follow local security policy. No browser runtime or network connection is required to edit notes.

Start `nxmd.exe` with an empty installation and a disposable copy of a vault first. Application data lives beside the executable under `data`. Use one process per installation. Do not run two installations on the same vault. For existing profiles read [PORTABLE.md](portable.md) **before the first launch**. Keep the prior installation intact.

The license, third-party notices and redistribution material are included. Keep them with the package. Local diagnostics in `data/logs` can contain filenames. Review them before sharing.
