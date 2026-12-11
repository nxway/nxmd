$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$env:MEMORY_LAB = (Resolve-Path memory).Path
$env:F4_RESUMED_AUDIT = '1'
$env:PYTHONDONTWRITEBYTECODE = '1'
$entry = (Resolve-Path scripts/paired).Path
$lane = [int]$env:LANE
$cases = $env:CASES.Split(',')
$machine = $env:COMPUTERNAME
Add-Type -AssemblyName System.Windows.Forms
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$stamp = @{lab=(git rev-parse HEAD);memory=(git -C memory rev-parse HEAD);initiative=(git -C initiative rev-parse HEAD);screen=@($screen.Width,$screen.Height);machine=$machine;runner=$env:ImageVersion;run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;lane=$lane;cases=$cases}
$stamp | ConvertTo-Json | Set-Content evidence/host.json
if ($stamp.lab -cne $env:GITHUB_SHA -or $stamp.memory -cne 'a4ae70e64e192b2a39eb23a4c4251aa82067510c' -or $stamp.initiative -cne '7c76943c86e63d1e7887492a3296f5c393970188') { throw 'Lab revision mismatch' }
if ($screen.Width -ne 1024 -or $screen.Height -ne 768) { throw "Controlled desktop geometry changed: $screen" }
python scripts/paired/adapt.py
if ($LASTEXITCODE) {throw 'Pinned source adaptation failed'}
python scripts/widget/prepare.py
if ($LASTEXITCODE) {throw 'Widget fixture entry point preparation failed'}
python scripts/widget/replay/prepare.py
if ($LASTEXITCODE) {throw 'Matched diagnostic preparation failed'}
$incomplete = @()
$targets = @()
foreach ($case in $cases) {
    $kind,$size,$style = $case.Split('-',3)
    $order = if ($lane -eq 2) { @('candidate','baseline') } else { @('baseline','candidate') }
    foreach ($side in $order) {
        $pin = Get-Content "evidence/$side-pin.json" -Raw | ConvertFrom-Json
        $env:F4_LC_PACKAGE_SHA = $pin.commit
        $env:F4_LC_PACKAGE_HASH = $pin.exe
        $env:F4_EVIDENCE_DIRECTORY = "evidence/$case/$side"
        $dir = New-Item -ItemType Directory -Force $env:F4_EVIDENCE_DIRECTORY
        $start = [DateTime]::UtcNow
        try {
            # The original F4 drivers copy from package/ to a new disposable install per process.
            if (Test-Path package) {Remove-Item package -Recurse -Force}
            Copy-Item $side package -Recurse
            switch ($kind) {
                peak {
                    if ($size -eq '100') {
                        pwsh -STA -NoProfile -File memory/scripts/memory/scaling-100.ps1 -Lane small
                    } else {
                        pwsh -STA -NoProfile -File "memory/scripts/memory/original-$style.ps1" -Replicate $lane
                    }
                }
                paint {pwsh -STA -NoProfile -File initiative/scripts/windows-smoke.ps1 -Executable package/nxmd.exe -FindKiB $size -ResultDirectory $dir.FullName}
                widget {pwsh -STA -NoProfile -File scripts/widget-native-smoke.ps1 -Executable package/nxmd.exe -ResultDirectory $dir.FullName}
                frozen {pwsh -STA -NoProfile -File memory/scripts/audit/f4-large.ps1 -Replicate $lane -Size $size -Style $style -Samples 100}
                default {pwsh -STA -NoProfile -File "$entry/actions.ps1" -CaseId $case}
            }
            if ($LASTEXITCODE) {throw "$case $side exited $LASTEXITCODE"}
            $outcome = 'complete'
        } catch {
            $outcome = $_.Exception.Message
            $incomplete += "$case/$side"
            Write-Host "::error title=$case $side native driver::$outcome"
            $_ | Out-String | Set-Content (Join-Path $dir 'error.txt')
        } finally {
            @{case=$case;side=$side;order=[array]::IndexOf($order,$side);lane=$lane;start=$start.ToString('o');end=[DateTime]::UtcNow.ToString('o');machine=$machine;status=$outcome;exe=$pin.exe;zip=$pin.zip;commit=$pin.commit;artifact=$pin.artifact;lab=$env:GITHUB_SHA} | ConvertTo-Json | Set-Content (Join-Path $dir 'status.json')
        }
        if ($kind -eq 'peak' -and $outcome -ceq 'complete') {
            python scripts/paired/peak.py $case $side $env:GATES
            if ($LASTEXITCODE) {$targets += "$case/$side"}
        }
    }
}
if ($targets.Count) {throw "Individual acquisition gates or receipts failed: $($targets -join ', ')"}
if ($incomplete.Count) {throw "Incomplete controls: $($incomplete -join ', ')"}
