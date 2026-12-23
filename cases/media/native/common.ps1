$ErrorActionPreference='Stop'
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
Add-Type -Path "$PSScriptRoot/Counter.cs"
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$out=(New-Item -ItemType Directory "results/$case" -Force).FullName
$install=(New-Item -ItemType Directory "$scratch/app").FullName
$binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
$config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
$session=Join-Path $config 'session.json'
$vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
$second=(New-Item -ItemType Directory "$scratch/Offsite").FullName
$proc=$null
$counter=$null
$hwnd=[IntPtr]::Zero
$g=$null
function Initial([string[]]$names) {
    $s=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault,$second);tabs=$names
        active=($names.Count-1);sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($s | ConvertTo-Json -Depth 6))
    Copy-Item $session "$out/before.json"
}
function Phase([string]$tag) {
    $counter.state=$tag
    $proc.Refresh()
    if($proc.HasExited -or $counter.err){throw "PID or sampler failure $($counter.err)"}
    Write-Observation 'phase' @{phase=$tag;cpu=$proc.TotalProcessorTime.TotalMilliseconds;pid=$proc.Id;samples=$counter.samples}
}
function Current { $s=Read-SmokeSnapshot $session; if ($s) {return ($s|ConvertFrom-Json)} }
function Active([string]$name,[string]$v=$vault) {
    Wait-Check "active $name" {
       $r=Current
       $r -and $r.version -eq 5 -and $r.vault.current -ceq $v -and $r.tabs.Count -gt 0 -and $r.tabs[$r.active] -ceq $name
    } 18
}
function Quick([string]$name,[string]$v=$vault) {
    Send-Keys '^p'
    [Windows.Forms.Clipboard]::SetText($name)
    Send-Keys '^v'
    Start-Sleep -Milliseconds 260
    Send-Keys '{ENTER}'
    Active $name $v
}
function Switch-Recent([string]$v) {
    Send-Keys '^+o'
    Send-Keys '{ENTER}'
    Wait-Check "new vault $v" { (Current).vault.current -ceq $v } 20
    Start-Sleep -Milliseconds 780
}
function Check-Body([string]$value){
    Send-Keys '^a'
    $sentinel=[guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    Send-Keys '^c'
    Wait-Check 'copy' { [Windows.Forms.Clipboard]::GetText() -cne $sentinel }
    $actual=[Windows.Forms.Clipboard]::GetText().Replace("`r`n","`n")
    if ($actual -cne $value){throw "body mismatch actual=$($actual.Length) expected=$($value.Length)"}
    Send-Keys '^{END}'
}
function Census([string]$tag){
    $proc.Refresh()
    $prev=$proc.HandleCount
    $raw=& "$PSScriptRoot/census.exe" $proc.Id names-and-stacks
    if($LASTEXITCODE){throw 'census'}
    $proc.Refresh()
    $counts=@{}
    foreach($row in $raw){if ($row -match '^OBJECT ([a-f0-9]+) ([^ ]+) ') { $counts[$Matches[2]]=1+[int]$counts[$Matches[2]] }}
    $raw | Where-Object {$_ -match '^[a-f0-9]+ [0-9]+ ' -or $_ -match '^OBJECT '} | ForEach-Object { ($_ -split ' ')[0..2] -join ' ' } | Set-Content "$out/$tag-handles.txt"
    $files=@(Get-ChildItem "$install/data" -Recurse -File|ForEach-Object { @{file=[IO.Path]::GetRelativePath($install,$_.FullName);bytes=$_.Length} })
    Write-Observation 'census' @{pid=$proc.Id;tag=$tag;before=$prev;after=$proc.HandleCount;classes=$counts;data=$files;state=(Current);samples=$counter.samples}
    try {
        $net=@(Get-NetTCPConnection -OwningProcess $proc.Id -ErrorAction SilentlyContinue)
        $udp=@(Get-NetUDPEndpoint -OwningProcess $proc.Id -ErrorAction SilentlyContinue)
        Write-Observation 'sockets' @{tag=$tag;tcp=$net.Count;udp=$udp.Count}
    } catch {Write-Observation 'net-unknown' $_.Exception.Message}
}
function Begin-Trial([int]$step=1000) {
    Write-Observation 'identity' @{exe=$ExpectedHash;case=$case;image=$env:ImageVersion;run=$env:GITHUB_RUN_ID;driver=$env:GITHUB_SHA;screen="$screen";interval=$step;cpu=$env:PROCESSOR_IDENTIFIER;cores=[Environment]::ProcessorCount}
    Start-NativeApp
    $script:g=Start-Job -ArgumentList $proc.Id,$out -ScriptBlock {
        param($who,$dest)
        $ErrorActionPreference='Stop'
        try {
            Get-CimInstance Win32_VideoController|Select-Object Name,CurrentHorizontalResolution,CurrentVerticalResolution,DriverVersion,AdapterRAM|ConvertTo-Json|Set-Content "$dest/adapter.json"
            $available=Get-Counter -ListSet 'GPU*'
            $available.CounterSetName|Set-Content "$dest/gpu-types.txt"
            if(!$available){throw 'no GPU counters'}
            $keys=@('\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Shared Usage','\GPU Process Memory(*)\Dedicated Usage')
            while(!(Test-Path "$dest/stop.txt")){
                $rows=@((Get-Counter -Counter $keys -SampleInterval 2 -MaxSamples 2 -ErrorAction Continue 2>$null)|Select-Object -Last 1)
                $gpu=@($rows.CounterSamples|Where-Object { $_.InstanceName -like "pid_$($who)_*" }|Select-Object Path,Status,CookedValue)
                @{t=[DateTime]::UtcNow.ToString('o');pid=$who;total=$rows.CounterSamples.Count;values=$gpu}|ConvertTo-Json -Compress -Depth 6|Add-Content "$dest/gpu.jsonl"
                Start-Sleep -Seconds 3
            }
        }catch{$_.Exception.Message|Set-Content "$dest/gpu-error.txt"}
    }
}
function Finish-Trial {
    try{
       if($counter){$counter.stop=$true}
       if($proc -and !$proc.HasExited){
          if([S5Gui]::GetForegroundWindow() -eq $hwnd){try{Save-Frame failure}catch{}}
          $proc.Kill();$proc.WaitForExit(5000)|Out-Null
       }
       if(Test-Path $session){Copy-Item $session "$out/end.json"}
       if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
    }finally{
       if($g){New-Item "$out/stop.txt" -ItemType File -Force|Out-Null; Wait-Job $g -Timeout 8|Out-Null;Remove-Job $g -Force}
    }
}
