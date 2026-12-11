$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$dir = New-Item -ItemType Directory evidence
$owned = Join-Path $dir.FullName 'overlay.patch'
$lab = (git rev-parse HEAD).Trim()
$memory = (git -C memory rev-parse HEAD).Trim()
$subject = (git -C subject rev-parse HEAD).Trim()
if ($lab -cne $env:GITHUB_SHA -or $memory -cne 'a4ae70e64e192b2a39eb23a4c4251aa82067510c' -or $env:SUBJECT -cnotmatch '^[0-9a-f]{40}$' -or $env:SUBJECT -cne $subject -or (git -C subject status --porcelain)) {throw 'Expected clean pinned shipping source and attribution lab'}
$subjects = @{baseline='aad4cfaa1894ff76eba6467b14f970ea6b651587';candidate='e9496d56634c681702818fcc77ceb1c610a7a314'}
if ($subject -cne $subjects[$env:SIDE]) {throw 'Expected the named PERF-03 validation pair'}
foreach ($flag in 'NXMD_EXACT_ROW_EXPERIMENT','NXMD_EXPERIMENT_EXACT_ROWS','NXMD_EXPERIMENT_COMPACT','NXMD_HEAP_TRACE') {
    if (Test-Path "Env:$flag") {throw "Unexpected environment override $flag"}
}
Add-Type -AssemblyName System.Windows.Forms
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$receipt = @{source=$subject;validation=$lab;observer=$memory;side=$env:SIDE;runner=$env:ImageVersion;machine=$env:COMPUTERNAME;run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;screen=@($screen.Width,$screen.Height);inject=(Get-FileHash memory/scripts/memory/inject.py).Hash;widget_ledger=(Get-FileHash scripts/paired/widget_ledger.py).Hash;allocator=(Get-FileHash memory/scripts/memory/tagged.rs).Hash;driver=(Get-FileHash memory/scripts/memory/tagged-win.ps1).Hash;generator=(Get-FileHash memory/scripts/memory/fixture.py).Hash;lock=(Get-FileHash subject/Cargo.lock).Hash;rustc=@(rustc -Vv);cargo=(cargo -V)}
$receipt | ConvertTo-Json | Set-Content evidence/source.json
if ($screen.Width -ne 1024 -or $screen.Height -ne 768) {throw 'Controlled desktop size changed'}
python memory/scripts/memory/inject.py subject
if ($LASTEXITCODE) {throw 'Attribution hook installation failed'}
python scripts/paired/widget_ledger.py subject $env:SIDE
if ($LASTEXITCODE) {throw 'Widget backing ledger adaptation failed'}
if ((Get-FileHash subject/Cargo.lock).Hash -cne $receipt.lock -or (Get-FileHash subject/vendor/zorite-editor/src/memdiag.rs).Hash -cne $receipt.allocator) {throw 'Allocator overlay or dependency lock mismatch'}
# Include the new allocator file in the patch and leave the checkout uncommitted.
git -C subject add -N vendor/zorite-editor/src/memdiag.rs
if ($LASTEXITCODE) {throw 'Cannot record diagnostic source'}
git -C subject diff --binary --output=$owned
if ($LASTEXITCODE -or (Get-Item $owned).Length -eq 0) {throw 'Cannot capture source overlay'}
git -C subject status --porcelain | Set-Content evidence/changed-paths.txt
cargo build --locked --release --manifest-path subject/Cargo.toml 2>&1 | Tee-Object evidence/build.log
if ($LASTEXITCODE) {throw 'Tagged release build failed'}
New-Item -ItemType Directory package | Out-Null
Copy-Item subject/target/release/nxmd.exe package/
$subject | Set-Content package/commit.txt
$receipt.exe = (Get-FileHash package/nxmd.exe).Hash.ToLowerInvariant()
$receipt.overlay = (Get-FileHash $owned).Hash.ToLowerInvariant()
$receipt | ConvertTo-Json | Set-Content evidence/build.json
$env:F4_LC_PACKAGE_SHA = $subject
$env:F4_LC_PACKAGE_HASH = $receipt.exe
$env:F4_RESUMED_AUDIT = '1'
$styles = if ($env:SIDE -eq 'baseline') {@('plain','formatted')} else {@('formatted','plain')}
$failed = @()
foreach ($style in $styles) {
    $env:F4_EVIDENCE_DIRECTORY = "evidence/$style"
    pwsh -STA -NoProfile -File memory/scripts/memory/tagged-win.ps1 -Style $style
    $driverExit = $LASTEXITCODE
    python scripts/paired/tagged_score.py evidence $style $driverExit $env:GATES
    if ($LASTEXITCODE -or $driverExit) {
        Write-Host "::error title=Tagged allocation $env:SIDE/$style::See the per-fixture high-water mark and source receipt above."
        $failed += $style
    }
}
if ($failed.Count) {throw "Failed tagged controls: $($failed -join ', ')"}
