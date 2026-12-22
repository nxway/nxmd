# Execute from checkout root in a fresh Windows pwsh -STA, after package authentication.
param(
    [string]$Exe='artifacts/nxmd.exe',
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [string]$Results='results/native',
    [string[]]$Controls=@('appearance','palette','transfer','contrast','protected','legacy','conflict','editor','workspace',
                         'note','vault','vault_folder','note_folder','invalid_folder','veto','keep_retry','discard','lifecycle','veto_cancel','veto_save')
)
$ErrorActionPreference='Stop'
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
. "$PSScriptRoot/settings.ps1"
. "$PSScriptRoot/attachments.ps1"
. "$PSScriptRoot/close.ps1"
. "$PSScriptRoot/lifecycle.ps1"
. "$PSScriptRoot/veto-focus.ps1"
$package=(Resolve-Path -LiteralPath $Exe).Path
$meta=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $package) 'package.json') | ConvertFrom-Json
if ($meta.executable_sha256 -ne $ExpectedHash -or (Get-FileHash -LiteralPath $package).Hash -ne $ExpectedHash){throw 'Authenticated package mismatch'}
$graphite=Get-Content -Raw "$PSScriptRoot/graphite.json" | ConvertFrom-Json
$ridge=[Convert]::FromBase64String([IO.File]::ReadAllText("$PSScriptRoot/ridge.txt"))
if (Test-Path -LiteralPath $Results){throw 'Choose a new results directory to preserve prior evidence'}
$report=(New-Item -ItemType Directory -Path $Results -Force).FullName
$summary=[ordered]@{
    executable=$ExpectedHash; package=$meta; run=$env:GITHUB_RUN_ID; attempt=$env:GITHUB_RUN_ATTEMPT
    controller=$env:GITHUB_SHA
    host_image=$env:ImageVersion; desktop="$screen"; powershell="$($PSVersionTable.PSVersion)"
    planned=$Controls; results=[ordered]@{}
}
function Write-Report {
    $summary | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$report/summary.json" -Encoding utf8NoBOM
}
Write-Report
foreach($case in $Controls){
    if ($case -cnotmatch '^[a-z_]+$' -or $summary.results.Contains($case)){throw 'Invalid or duplicate control'}
    $out=(New-Item -ItemType Directory -Path "$report/$case").FullName
    $scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    $proc=$null
    $hwnd=[IntPtr]::Zero
    $result=[ordered]@{status='INCOMPLETE'}
    $summary.results[$case]=$result
    Write-Report
    Write-Host "Running S5 control $case"
    try {
        $install=(New-Item -ItemType Directory "$scratch/app").FullName
        $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
        $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
        $prefs=Join-Path $install 'data/settings.json'
        $session=Join-Path $config 'session.json'
        $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
        foreach ($folder in 'Archive','Expeditions','Reference','Trails') {
            [void](New-Item -ItemType Directory "$vault/$folder")
            [IO.File]::WriteAllText("$vault/$folder/Index.md","## $folder")
        }
        foreach ($name in 'Camp log','East pass','Equipment','Route notes','Weather') {
            [IO.File]::WriteAllText("$vault/$name.md","# $name")
        }
        [IO.File]::WriteAllBytes("$vault/Trails/ridge.png",$ridge)
        $relative='Ridge survey.md'
        $source=@(
            '# Ridge survey',
            'North approach · [Route notes](Route%20notes.md) · **12 October**',
            '',
            '![Ridge](Trails/ridge.png)',
            '',
            '## Waypoints',
            '| Station | Elevation | Route |',
            '| --- | --- | --- |',
            '| Pine saddle | 1,840 m | North trail |',
            '| East pass | 2,165 m | Upper ridge |',
            '',
            '- Check the route before sunrise.',
            '- Bring the field notebook.',
            '',
            'See [[Weather]] for wind reports.'
        ) -join "`r`n"
        if ($case -in 'note','vault','vault_folder','note_folder','invalid_folder') {
            $relative='Trails\Ridge survey.md'
            $source="# Ridge survey`r`n`r`nSurvey photos"
        } elseif ($case -in 'veto','veto_cancel','veto_save'){
            $source='original'
        } elseif ($case -eq 'workspace'){
            $lines=@(0..130 | ForEach-Object {"Line {0:000} | Survey marker {1}" -f $_,($_*7919)})
            $lines[60]='Q60 Ridge survey waypoint'
            $source=$lines -join "`r`n"
        }
        $note=Join-Path $vault $relative
        $withBom=$relative.StartsWith('Trails')
        [IO.File]::WriteAllText($note,$source,[Text.UTF8Encoding]::new($withBom))
        $original=(Get-FileHash -LiteralPath $note).Hash
        $other=(Get-FileHash "$vault/Weather.md").Hash
        $initial=[ordered]@{
            version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($relative,'Weather.md')
            active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
        }
        [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
        Copy-Item $session "$out/session-before.json"
        Write-Observation 'fixture' @{source=$original;path=$relative;bom=$withBom;weather=$other}
        switch ($case){
            'appearance'    { Test-Appearance }
            'palette'       { Test-Palette }
            'transfer'      { Test-Transfer }
            'contrast'      { Test-Contrast }
            'protected'     { Test-Protected }
            'legacy'        { Test-Legacy }
            'conflict'      { Test-Conflict }
            'editor'        { Test-Editor }
            'workspace'     { Test-Workspace }
            'invalid_folder'{ Test-InvalidFolder }
            'veto'          { Test-NoteVeto }
            'veto_cancel'   { Test-BackgroundVeto '{ESC}' }
            'veto_save'     { Test-BackgroundVeto '^s' }
            'lifecycle'     { Test-Lifecycle }
            'keep_retry'    { Test-WorkspaceDecision 'Retry' }
            'discard'       { Test-WorkspaceDecision 'Close without saving workspace' }
            {$_ -in 'note','vault','vault_folder','note_folder'} { Test-Attachment $case }
            default { throw "Unknown case $case" }
        }
        if (!$proc -or !$proc.HasExited -or $proc.ExitCode -ne 0){throw 'Missing successful final process exit'}
        $final=Get-Content -LiteralPath $session -Raw | ConvertFrom-Json
        $sha=(Get-FileHash -LiteralPath $note).Hash
        Write-Observation 'final' @{source=$sha;session=$final}
        if ($final.version -ne 5 -or $final.vault.current -ne $vault -or $final.tabs.Count -ne 2 -or
            $final.tabs[0] -cne $relative -or $final.tabs[1] -cne 'Weather.md' -or $final.active -ne 0 -or
            $final.recent -notcontains $vault -or $final.sidebar_width -ne 256 -or $null -ne $final.window){throw 'Unexpected final v5 workspace'}
        if (($case -notin 'veto','veto_cancel','veto_save' -and $sha -ne $original) -or (Get-FileHash "$vault/Weather.md").Hash -ne $other){throw 'Note bytes changed'}
        if ($case -notin 'veto','veto_cancel','veto_save' -and (Get-RecoveryFile)){throw 'Unexpected retained recovery draft'}
        $result.status='PASS'
    } catch {
        $result.status='FAIL'
        $result.reason=$_.Exception.Message
        $result.stack=$_.ScriptStackTrace
        Write-Host "FAILED $case $($result.reason) $($result.stack)"
        Write-Observation 'failure' $result
        if ($proc -and !$proc.HasExited){
            $front=[S5Gui]::GetForegroundWindow()
            if ([S5Gui]::Owner($front) -eq $proc.Id){
                try {Save-Frame 'failure' $front} catch {Write-Observation 'capture-error' $_.Exception.Message}
            }
        }
    } finally {
        if ($proc -and !$proc.HasExited){
            $proc.Kill()
            if(!$proc.WaitForExit(8000)){throw 'Failed to retire fixture process'}
        }
        if($proc){$proc.Dispose()}
        Write-Report
        if(Test-Path "$scratch/app/data"){Copy-Item -Recurse -LiteralPath "$scratch/app/data" -Destination "$out/final-data"}
        if(Test-Path "$scratch/Fieldwork"){Copy-Item -Recurse -LiteralPath "$scratch/Fieldwork" -Destination "$out/final-vault"}
        Remove-Item -Recurse -Force -LiteralPath $scratch
    }
    Write-Host "$case $($result.status)"
}
[Windows.Forms.Clipboard]::Clear()
$failed=@($summary.results.Keys | Where-Object {$summary.results[$_].status -ne 'PASS'})
if ($failed.Count -or !$summary.results.Count){throw "S5 failures $($failed -join ', ')"}
Write-Host "Completed $($summary.results.Count) S5 scenarios"
