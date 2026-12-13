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
$sub='SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings'
$pol='SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\Internet Settings'
$zone="$sub\ZoneMap"
$names=@('ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect')
$cu=[Microsoft.Win32.Registry]::CurrentUser
$lm=[Microsoft.Win32.Registry]::LocalMachine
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
function Receipt($tag,$fields){
    [ordered]@{at=[datetime]::UtcNow.ToString('o');stage=$tag;seed=$Seed;route=$Route;data=$fields}|
        ConvertTo-Json -Depth 10 -Compress|Add-Content -LiteralPath $audit -Encoding utf8NoBOM
}
function Read-Zone($hive,$subkey,$items) {
    $k=$hive.OpenSubKey($subkey,$false)
    $state=[ordered]@{keyExists=($null -ne $k);lastWrite=$null;values=[ordered]@{}}
    try {
        if($k){ $state.lastWrite=[ZoneWitness]::Last($k.Handle).ToString() }
        foreach($n in $items){
            $entry=[ordered]@{exists=$false;type=$null;unsigned=$null;hex=$null}
            if($k -and $null -ne $k.GetValue($n,$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)){
                $entry.exists=$true
                $entry.type=$k.GetValueKind($n).ToString()
                if($entry.type -eq 'DWord'){
                    $v=[BitConverter]::ToUInt32([BitConverter]::GetBytes([int]$k.GetValue($n)),0)
                    $entry.unsigned=$v
                    $entry.hex='0x{0:X8}' -f $v
                }
            }
            $state.values[$n]=$entry
        }
        if($k -and $state.lastWrite -ne [ZoneWitness]::Last($k.Handle).ToString()){throw 'Key changed during sample'}
    } finally { if($k){$k.Dispose()} }
    return $state
}
function Mark-Zone($tag){ Receipt $tag (Read-Zone $cu $zone $names) }
function Policy($tag){
    $res=[ordered]@{}
    foreach($h in $cu,$lm){
        $res[$h.Name]=[ordered]@{
            policyZoneMap=Read-Zone $h "$pol\ZoneMap" $names
            machineOnly=Read-Zone $h $pol @('Security_HKLM_only')
            localMachineOnly=Read-Zone $h $sub @('Security_HKLM_only')
        }
    }
    $res.machineZoneMap=Read-Zone $lm $zone $names
    Receipt $tag $res
}
function Prepare-User($vector){
    # Only the four named DWORDs in this one disposable HKCU.
    $k=$cu.CreateSubKey($zone)
    try{
        foreach($n in $names){
            if($null -eq $vector[$n]){$k.DeleteValue($n,$false)}
            else{$k.SetValue($n,[int]$vector[$n],[Microsoft.Win32.RegistryValueKind]::DWord)}
        }
    }finally{$k.Dispose()}
}
function Filter-Events($file,$owner){
    # The ETL stays on this VM, in the private job temporary. Retain four names only.
    $rows=Get-WinEvent -Path $file -Oldest -ErrorAction Stop
    $handles=@{}
    $seen=0
    $skipped=0
    $joined=0
    $events=@()
    foreach($row in $rows){
        if($row.ProviderName -ne 'Microsoft-Windows-Kernel-Registry'){continue}
        if($row.ProcessId -ne $owner -or $row.Id -notin 1,2,5,13){$skipped++;continue}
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
                $path=([string]$f.RelativeName).TrimStart('\')
                if($path -eq $zone -or $path -eq ('Registry\User\'+[Security.Principal.WindowsIdentity]::GetCurrent().User.Value+'\'+$zone)){
                    $handles[$id]=@{when=$row.TimeCreated.ToUniversalTime().ToString('o');thread=$row.ThreadId;destination='ZoneMap'}
                }
            }
            continue
        }
        $nm=([string]$f.ValueName).TrimStart('\')
        if($nm -notin $names){continue}
        if($handles.ContainsKey($id)){$joined++}
        $events+=@([ordered]@{utc=$row.TimeCreated.ToUniversalTime().ToString('o');thread=$row.ThreadId;pid=$owner;
            name=$nm;type=$f.Type;status=$f.Status;bytes=$f.DataSize;dataSizeCaptured=$f.CapturedDataSize;
            priorSizeCaptured=$f.PreviousDataCapturedSize;matchedOpen=$handles[$id]})
    }
    Receipt 'witness' @{filteredEvents=$seen;unexpected=$skipped;joined=$joined;sets=$events}
}
$original=Read-Zone $cu $zone $names
$before=@{}
$vector=@{}
foreach($n in $names){
    $entry=$original.values[$n]
    if($entry.exists -and ($entry.type -ne 'DWord' -or $entry.unsigned -notin 0,1)){throw "Unexpected original $n"}
    $before[$n]=$entry.unsigned
    $value=[int]($n -ne 'AutoDetect')
    $vector[$n]=switch($Seed){'matching'{$value} 'different'{1-$value} default{$null}}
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
$witness=$null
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
    $p=Start-Process $exe -WorkingDirectory $scratch -PassThru
    Receipt 'process' @{pid=$p.Id;start=$p.StartTime.ToUniversalTime().ToString('o')}
    try{
        $witness=[ZoneWitness]::new()
        $witness.Start($etl,$p.Id)
        Receipt 'enabled' @{pid=$p.Id;registryIds=@(1,2,5,13)}
    }catch{Receipt 'enableError' $_.Exception.Message}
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
        if($witness){
            $counts=$witness.Stop()
            Receipt 'loss' $counts
            if($counts){Filter-Events $etl $p.Id}
        }
    }catch{Receipt 'witnessError' $_.Exception.Message}
    finally{
        $env:LOCALAPPDATA=$originalLocal
        Prepare-User $before
        Mark-Zone 'restored'
        if(Test-Path -LiteralPath $etl){Remove-Item -LiteralPath $etl}
    }
}
