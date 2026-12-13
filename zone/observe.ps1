# Disposable hosted Windows jobs only. Never run on an owner desktop.
param([ValidateSet("missing","matching","different")][string]$Seed,
      [ValidateSet("launch","dialogs")][string]$Route)
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -ne 'nxway/nxmd' -or
   $env:GITHUB_REF -ne 'refs/heads/validation/s52-picker-independent' -or !$IsWindows -or $Seed -ne 'different' -or $Route -ne 'dialogs' -or $env:GITHUB_RUN_ATTEMPT -ne '1'){
    throw 'Only the disposable comparison matrix is allowed'
}
$base=(New-Item -ItemType Directory -Force snapshots).FullName
$audit=Join-Path $base 'zone.jsonl'
$stamp='20db44feb1e19282c353d400d381d921fbf3989d'
$pin='bd93cf81039752ee86f5ba628e3d5ba02c9b6753e81739361ba53a96f7a8cab5'
$zip='e778fcae41a8d3c6351422a52a76af54cbd55a408f4416e5f84d6a859104b22e'
if((Get-FileHash candidate.zip).Hash -ne $zip -or (Get-FileHash candidate/nxmd.exe).Hash -ne $pin -or
    (Get-Content candidate/commit.txt) -cne $stamp){throw 'Wrong archive, stamp or executable'}
$meta=Get-Content candidate/package.json -Raw|ConvertFrom-Json
if($meta.commit -cne $stamp -or $meta.executable_sha256 -cne $pin){throw 'Package metadata'}
Add-Type -Path "$PSScriptRoot/Witness.cs"
Add-Type -AssemblyName System.Windows.Forms
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/values.ps1"
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$install=(New-Item -ItemType Directory "$scratch/trace-install").FullName
$exe=Join-Path $install 'nxmd.exe'
Copy-Item candidate/nxmd.exe $exe
$data=Join-Path $install 'data'
$config=(New-Item -ItemType Directory -Force "$data/profile").FullName
$vault=(New-Item -ItemType Directory "$scratch/test-vault").FullName
$note=Join-Path $vault 'Trace.md'
[IO.File]::WriteAllText($note,'controlled')
@{vault=$vault;tabs=@('Trace.md');active=0}|ConvertTo-Json|Set-Content -Encoding utf8NoBOM "$config/session.json"
$originalLocal=$env:LOCALAPPDATA
$env:LOCALAPPDATA=(New-Item -ItemType Directory "$scratch/isolated-localappdata").FullName
$p=$null
Receipt 'environment' @{build=$env:ImageVersion;os=[Environment]::OSVersion.Version.ToString();pwsh=$PSVersionTable.PSVersion.ToString();
    host=$env:RUNNER_ENVIRONMENT;run=$env:GITHUB_RUN_ID;head=$env:GITHUB_SHA;archive=$zip;source=$stamp;executable=$pin;
    urlmon=(Get-Item "$env:SystemRoot/System32/urlmon.dll").VersionInfo.FileVersion;abi=[ZoneWitness]::Sizes()}
Receipt 'original' $original
Policy 'policyBefore'
try{
    # Our only fixture write. Windows discards this VM after the job.
    Prepare-User $vector
    $sample=Read-Zone $cu $zone $names
    Receipt 'beforeLaunch' $sample
    foreach($n in $names){
        if($sample.values[$n].unsigned -ne $vector[$n] -or $sample.values[$n].exists -ne ($null -ne $vector[$n])){throw "Did not establish $n"}
    }
    if((Get-FileHash $exe).Hash -ne $pin){throw 'Copy hash'}
    $psi=[Diagnostics.ProcessStartInfo]::new($exe)
    $psi.WorkingDirectory=$scratch
    $psi.UseShellExecute=$false
    $p=[Diagnostics.Process]::Start($psi)
    Receipt 'process' @{pid=$p.Id;start=$p.StartTime.ToUniversalTime().ToString('o')}
    function Start-ExportObservation {
        $atClick=Read-Zone $cu $zone $names
        foreach($n in $names){
            $field=$atClick.values[$n]
            if(!$field.exists -or $field.type -ne 'DWord' -or $field.unsigned -ne $vector[$n]){throw "Not ready $n"}
        }
        Receipt 'beforeExportMouseDown' $atClick
    }
    $until=[DateTime]::UtcNow.AddSeconds(35)
    do {$p.Refresh();Start-Sleep -Milliseconds 100} until ($p.MainWindowHandle -ne 0 -or $p.HasExited -or [datetime]::UtcNow -gt $until)
    if($p.MainWindowHandle -eq 0 -or (Get-FileHash $p.MainModule.FileName).Hash -ne $pin){throw 'Wrong process'}
    Start-Sleep -Seconds 1
    Mark-Zone 'launched'
    $expected='controlled'
    if($Route -eq 'dialogs'){
        $shell=New-Object -ComObject WScript.Shell
        if(!$shell.AppActivate($p.Id)){throw 'No application focus'}
        [Windows.Forms.SendKeys]::SendWait('^{END}')
        [Windows.Forms.SendKeys]::SendWait('x')
        $until=[DateTime]::UtcNow.AddSeconds(12)
        do{Start-Sleep -Milliseconds 100; $saved=Read-SmokeSnapshot $note}until($saved -ceq 'controlledx' -or [DateTime]::UtcNow -gt $until)
        if($saved -cne 'controlledx'){throw 'Source control failed'}
        $expected='controlledx'
        Mark-Zone 'beforeSettings'
        & "$PSScriptRoot/../scripts/ia-settings.ps1" -Mode portable -ProcessId $p.Id -DataDir $data -TestVault $vault
    }
    Mark-Zone 'beforeExit'
    if(!$p.CloseMainWindow() -or !$p.WaitForExit(15000) -or $p.ExitCode){throw 'Native exit failed'}
    Mark-Zone 'afterExit'
    if([Convert]::ToHexString([IO.File]::ReadAllBytes($note)) -cne [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes($expected))){throw 'Source mismatch'}
    Receipt 'exit' @{code=$p.ExitCode;pid=$p.Id;source=$expected;sha256=(Get-FileHash $note).Hash}
    Policy 'policyAfter'
    $final=Read-Zone $cu $zone $names
    foreach($n in $names){
        $field=$final.values[$n]
        if(!$field.exists -or $field.type -ne 'DWord' -or $field.unsigned -ne [int]($n -ne 'AutoDetect')){throw "Expected persistent historical overwrite not observed for $n"}
    }
    Receipt 'negativeControl' @{source='controlledx';expected='1110';observed='1110'}
}finally{
    if($p -and !$p.HasExited){$p.Kill();$p.WaitForExit()}
    $env:LOCALAPPDATA=$originalLocal
}
