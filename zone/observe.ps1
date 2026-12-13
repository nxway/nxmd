# Disposable hosted Windows jobs only. Never run on an owner desktop.
param([ValidateSet("missing","matching","different")][string]$Seed,
      [ValidateSet("launch","dialogs")][string]$Route)
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -ne 'nxway/nxmd' -or
   $env:GITHUB_REF -ne 'refs/heads/validation/s52-zone-comparison' -or !$IsWindows -or !$Seed -or !$Route){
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
function Filter-Events($file,$owner){
    # The ETL stays on this VM, in the private job temporary. Retain four names only.
    $rows=Get-WinEvent -Path $file -Oldest -ErrorAction Stop
    $handles=@{}
    $seen=0
    $skipped=0; $otherIds=0
    $joined=0
    $events=@()
    foreach($row in $rows){
        if($row.ProviderName -ne 'Microsoft-Windows-Kernel-Registry'){continue}
        if($row.ProcessId -ne $owner){$skipped++;continue}
        if($row.Id -notin 1,2,5,13){$otherIds++;continue}
        $seen++
        [xml]$xml=$row.ToXml()
        $f=@{}
        foreach($field in $xml.Event.EventData.Data){if($field.Name){$f[$field.Name]=$field.InnerText}}
        $id=$f.KeyObject
        if(!$id){continue}
        if($row.Id -eq 13){$handles.Remove($id);continue}
        if($row.Id -in 1,2){
            if($f.Status -eq '0'){
                $handles.Remove($id)
                $path=([string]$f.RelativeName).Trim('\')
                if($path -eq $zone -or $path -eq ('Registry\User\'+[Security.Principal.WindowsIdentity]::GetCurrent().User.Value+'\'+$zone)){
                    $handles[$id]=@{when=$row.TimeCreated.ToUniversalTime().ToString('o');thread=$row.ThreadId;destination='ZoneMap'}
                }
            }
            continue
        }
        $nm=([string]$f.ValueName).Trim('\')
        if($nm -notin $names){continue}
        if($handles.ContainsKey($id)){$joined++}
        $events+=@([ordered]@{utc=$row.TimeCreated.ToUniversalTime().ToString('o');thread=$row.ThreadId;pid=$owner;
            name=$nm;type=$f.Type;status=$f.Status;bytes=$f.DataSize;dataSizeCaptured=$f.CapturedDataSize;
            priorSizeCaptured=$f.PreviousDataCapturedSize;matchedOpen=$handles[$id]})
    }
    Receipt 'witness' @{filteredEvents=$seen;otherPids=$skipped;otherIds=$otherIds;joined=$joined;sets=$events}
}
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
$etl=Join-Path $scratch 'zone.etl'
$p=$null
$observer=@{active=$null}
Receipt 'environment' @{build=$env:ImageVersion;os=[Environment]::OSVersion.Version.ToString();pwsh=$PSVersionTable.PSVersion.ToString();
    host=$env:RUNNER_ENVIRONMENT;run=$env:GITHUB_RUN_ID;head=$env:GITHUB_SHA;archive=$zip;source=$stamp;executable=$pin;
    urlmon=(Get-Item "$env:SystemRoot/System32/urlmon.dll").VersionInfo.FileVersion;abi=[ZoneWitness]::Sizes()}
Receipt 'original' $original
Policy 'policyBefore'
try{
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
        Mark-Zone 'unassisted'
        Prepare-User $vector
        Mark-Zone 'prepared'
        Start-Sleep -Milliseconds 650
    try{
        $observer.active=[ZoneWitness]::new()
        $observer.active.Start($etl,$p.Id)
        Receipt 'enabled' @{pid=$p.Id;registryIds=@(1,2,5,13)}
    }catch{Receipt 'enableError' $_.Exception.Message}
        $atClick=Read-Zone $cu $zone $names
        Receipt 'beforeExport' $atClick
        foreach($n in $names){
            if($atClick.values[$n].unsigned -ne $vector[$n] -or $atClick.values[$n].exists -ne ($null -ne $vector[$n])){throw "Not ready $n"}
        }
    }
    function Stop-ExportObservation {
        if($observer.active){
            try{
                $counts=$observer.active.Stop()
                Receipt 'loss' $counts
            } catch { Receipt 'stopError' $_.Exception.Message }
            $observer.active=$null
        }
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
}finally{
    if($p -and !$p.HasExited){$p.Kill();$p.WaitForExit()}
    try {
        Stop-ExportObservation
        if(Test-Path -LiteralPath $etl){ Filter-Events $etl $p.Id }
    }catch{Receipt 'witnessError' $_.Exception.Message}
    finally{
        $env:LOCALAPPDATA=$originalLocal
        try {
            & pwsh -NoLogo -NoProfile -STA -File "$PSScriptRoot/standalone.ps1" -Seed $Seed -Directory $install
            if($LASTEXITCODE){throw 'Standalone incomplete'}
        } finally {
        Prepare-User $before
        Mark-Zone 'restored'
        if(Test-Path -LiteralPath $etl){Remove-Item -LiteralPath $etl}
        }
    }
}
