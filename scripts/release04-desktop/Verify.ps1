#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding()]
param([switch]$DisposableDesktop,[switch]$AcceptProcmonEula)
$ErrorActionPreference='Stop'
if (!$DisposableDesktop -or !$AcceptProcmonEula) {throw 'Use only in a clean interactive VM. Read README.txt before opting in.'}
if (![Environment]::Is64BitProcess -or ![Environment]::UserInteractive -or $env:RUNNER_ENVIRONMENT) {throw 'Use an interactive x64 desktop'}
if (Get-Process -Name 'nxmd','Procmon*' -ErrorAction SilentlyContinue) {throw 'An editor or monitor is already running. Use an isolated desktop.'}
. "$PSScriptRoot\Analyze.ps1"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -Path "$PSScriptRoot\Live.cs"
$source='e510d16131981ba1e4b456ddcb6e51dac07cf362'
$zipHash='221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542'
$exeHash='8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b'
$toolHash='29d4969de9fe274c1b89147612ecf7cf1df5e5ee3cb54daad6641fa9a64ff54f'
$distHash='f4156a80f127f65d40decdcedc7c50720f7bdbc9f81dce34e3a2f8d9737b561f'
$run=[guid]::NewGuid().ToString('N')
$root=(New-Item -ItemType Directory -Path (Join-Path $env:TEMP "nx04-$run")).FullName
Write-Host "PRIVATE evidence directory: $root"
$report=[ordered]@{result='UNVERIFIED';source=$source;archive=$zipHash;exe=$exeHash;observer=$toolHash;run=$run;start=[DateTime]::UtcNow.ToString('o');stage='setup'}
function Json($value,$path) { $value | ConvertTo-Json -Depth 10 | Set-Content -Encoding UTF8 -LiteralPath $path }
function Check-Hash($file,$hash) {
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ine $hash) {throw "Digest mismatch for $file"}
}
function Check-Tool {
    Check-Hash $tool $toolHash
    $signature=Get-AuthenticodeSignature -LiteralPath $tool
    $ver=(Get-Item -LiteralPath $tool).VersionInfo
    $report.signer=$signature.SignerCertificate.Subject
    $report.thumbprint=$signature.SignerCertificate.Thumbprint
    $report.signature=[string]$signature.Status
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '(?:^|, )O=Microsoft Corporation(?:,|$)' -or
        $report.thumbprint -ine 'AB172913A2960A224809EE8A0C371CD47A079B72' -or
        $ver.ProductName -cne 'Sysinternals Procmon' -or $ver.FileVersion -cne '4.21') {
        throw 'Expected Microsoft-signed Sysinternals Process Monitor 4.21 x64'
    }
}
function Monitor-Command($arguments,$seconds) {
    Check-Hash $tool $toolHash
    $cmd=Start-Process -FilePath $tool -ArgumentList $arguments -PassThru
    if (!$cmd.WaitForExit($seconds*1000) -or $cmd.ExitCode -ne 0) {throw "Monitor command failed: $arguments"}
}
function Snapshot($file) {
    try { $s=[IO.File]::Open($file,'Open','Read',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)) }
    catch [IO.IOException] {return ''}
    try {
        $ms=New-Object IO.MemoryStream
        $s.CopyTo($ms)
        return [BitConverter]::ToString($ms.ToArray())
    } finally { $s.Dispose() }
}
function Record-Actor($proc,$role,$image) {
    if ($proc.MainModule.FileName -ine $image) {throw 'Process path mismatch'}
    $actor=[ordered]@{role=$role;id=$proc.Id;exe=$image;image=[IO.Path]::GetFileName($image);started=$proc.StartTime.ToUniversalTime().ToString('o')}
    $spec.actors+=@($actor)
    return $actor
}
function Witness($role) {
    $id=[guid]::NewGuid().ToString('N')
    $reg="Software\nxmd-observer-test\$id"
    $scratch=Join-Path $folder $id
    $names=@('portable\data\allowed.txt','vault\Note.md','outside\denied.txt')
    $files=@($names | ForEach-Object {Join-Path $scratch $_})
    foreach ($file in $files) { [void][IO.Directory]::CreateDirectory((Split-Path $file)) }
    if (Test-Path "HKCU:\$reg") {throw 'Registry witness collision'}
    $hostExe="$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
    try {
        $p=Start-Process $hostExe -WindowStyle Hidden -ArgumentList "-NoProfile -NonInteractive -File `"$PSScriptRoot\Witness.ps1`" `"$scratch`" `"$reg`"" -PassThru
        $a=Record-Actor $p $role $hostExe
        $a.reg=$reg; $a.files=$files
        $a.renameFrom=Join-Path $scratch 'portable\data\rename.tmp'
        $a.renameTo=Join-Path $scratch 'outside\renamed.txt'
        if (!$p.WaitForExit(30000) -or $p.ExitCode -ne 0) {throw "Failed witness $role"}
        $a.exitUtc=$p.ExitTime.ToUniversalTime().ToString('o')
        $markers=@()
        for ($i=0;$i -lt 3;$i++) {
            if ([IO.File]::ReadAllText($files[$i]) -cne "seed-$($names[$i])") {throw 'Wrong witness bytes'}
            $markers+="$id\$($names[$i])"
        }
        if ((Get-ItemPropertyValue -Path "HKCU:\$reg" -Name denied) -cne 'qualification') {throw 'Wrong registry witness'}
        if ((Test-Path -LiteralPath $a.renameFrom) -or [IO.File]::ReadAllText($a.renameTo) -cne 'rename-check') {throw 'Wrong rename witness'}
        $markers+="$id\outside\renamed.txt"
        $markers+="$id\denied"
        # This final file is created by the controller after the witness process exits.
        $drain="$id\drain.ok"
        [IO.File]::WriteAllText((Join-Path $folder $drain),'end')
        $markers+=$drain
        $until=[DateTime]::UtcNow.AddSeconds(25)
        do {
            if ([Live]::Seen($pml,$markers)) { $a.backingProgressUtc=[DateTime]::UtcNow.ToString('o'); return }
            Start-Sleep -Milliseconds 250
        } while ([DateTime]::UtcNow -lt $until)
        throw "Raw backing file did not reach $role markers"
    } finally {
        if (Test-Path "HKCU:\$reg") {Remove-Item -LiteralPath "HKCU:\$reg" -Force}
    }
}
function Exercise-Editor {
    Check-Hash $exe $exeHash
    $old=$env:LOCALAPPDATA
    try {
        $env:LOCALAPPDATA=$isolated
        $app=Start-Process -FilePath $exe -WorkingDirectory $root -PassThru
    } finally { $env:LOCALAPPDATA=$old }
    try {
        $a=Record-Actor $app 'product' $exe
        $a.original=Snapshot $note
        if ($a.original -cne '63-6F-6E-74-72-6F-6C-6C-65-64') {throw 'Wrong seed bytes'}
        $limit=[DateTime]::UtcNow.AddSeconds(35)
        do {
            $app.Refresh()
            if ($app.HasExited) {throw 'Premature exit'}
            if ($app.MainWindowHandle -ne 0 -and $app.MainWindowTitle -ceq 'nxmd' -and $app.Responding) {break}
            Start-Sleep -Milliseconds 100
        } while ([DateTime]::UtcNow -lt $limit)
        $hwnd=$app.MainWindowHandle
        if ($hwnd -eq [IntPtr]::Zero -or $app.MainWindowTitle -cne 'nxmd' -or !$app.WaitForInputIdle(5000)) {throw 'No interactive nxmd window'}
        [void][Live]::SetForegroundWindow($hwnd)
        while ([Live]::GetForegroundWindow() -ne $hwnd -and [DateTime]::UtcNow -lt $limit) {
            Start-Sleep -Milliseconds 50
        }
        foreach ($keys in '^{END}','x') {
            if ($app.HasExited -or [Live]::GetForegroundWindow() -ne $hwnd) {throw 'Focus lost, keyboard stopped'}
            [Windows.Forms.SendKeys]::SendWait($keys)
        }
        $limit=[DateTime]::UtcNow.AddSeconds(12)
        do {
            Start-Sleep -Milliseconds 100
            $a.saved=Snapshot $note
        } until ($a.saved -ceq '63-6F-6E-74-72-6F-6C-6C-65-64-78' -or [DateTime]::UtcNow -gt $limit)
        if ($a.saved -cne '63-6F-6E-74-72-6F-6C-6C-65-64-78') {throw 'Wrong autosaved bytes'}
        if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000) -or $app.ExitCode -ne 0) {throw 'No clean exit'}
        $a.exitUtc=$app.ExitTime.ToUniversalTime().ToString('o')
        $a.final=Snapshot $note
        if ($a.final -cne $a.saved -or (Test-Path (Join-Path $isolated 'nxmd'))) {throw 'Final bytes or profile boundary failed'}
    } finally {
        if (!$app.HasExited) { $app.Kill(); $app.WaitForExit() }
    }
}
function Capture($kind) {
    $folder=(New-Item -ItemType Directory -Path (Join-Path $root $kind)).FullName
    $pml=Join-Path $folder 'fixture.pml'
    $csv=Join-Path $folder 'fixture.csv'
    $etl=Join-Path $folder 'events.etl'
    $session="nx04-$run"
    $spec=[ordered]@{kind=$kind;data=$data;vault=$vault;actors=@()}
    $owned=$false; $tracing=$false
    if (Get-Process 'Procmon*' -ErrorAction SilentlyContinue) {throw 'Close other Process Monitor sessions first'}
    Check-Tool
    try {
        $launcher=Start-Process $tool -ArgumentList "/AcceptEula /Quiet /NoFilter /Minimized /BackingFile `"$pml`"" -PassThru
        $owned=$true
        $spec.launcher=$launcher.Id
        Monitor-Command '/WaitForIdle' 30
        if (!(Test-Path $pml)) {throw 'No backing file'}
        if ($kind -eq 'qualification') {
            Witness 'qualify'
        } else {
            $providers=Join-Path $folder 'providers.txt'
            @('Microsoft-Windows-Kernel-File 0xffffffffffffffff 5','Microsoft-Windows-Kernel-Registry 0xffffffffffffffff 5') | Set-Content -Encoding ascii $providers
            & "$env:SystemRoot\System32\logman.exe" start $session -ets -o $etl -f bin -max 512 -bs 256 -nb 32 128 -pf $providers *> (Join-Path $folder 'etw-start.txt')
            if ($LASTEXITCODE) {throw 'ETW startup failed'}
            $tracing=$true
            Witness 'before'
            Exercise-Editor
            Witness 'after'
        }
    } finally {
        $stopError=$null
        try { Json $spec (Join-Path $folder 'actors.json') } catch { $stopError='Failed to persist process identities' }
        if ($tracing) {
            & "$env:SystemRoot\System32\logman.exe" stop $session -ets *> (Join-Path $folder 'etw-stop.txt')
            if ($LASTEXITCODE) { $stopError='ETW stop failed' }
        }
        if ($owned) {
            Monitor-Command '/Terminate' 45
            if (Test-Path $pml) { Monitor-Command "/Quiet /OpenLog `"$pml`" /SaveAs `"$csv`"" 180 }
        }
        if ($stopError) {throw $stopError}
    }
    $summary=Measure-Trace $folder $spec
    $report[$kind]=$summary
    if ($kind -eq 'workload') {
        $appId=$spec.actors[1].id
        if ((Get-Item $etl).Length -ge 512MB) { throw 'ETW capture hit its limit' }
        $events=@(Get-WinEvent -Path $etl -Oldest -FilterXPath "*[System[Execution[@ProcessID=$appId]]]" -ErrorAction SilentlyContinue)
        if (!$events.Count) { $events=@(Get-WinEvent -Path $etl -Oldest | Where-Object ProcessId -eq $appId) }
        if (!$events.Count) {throw 'No PID-scoped ETW records'}
        $report.etwEvents=$events.Count
        $events | ForEach-Object {
            [pscustomobject]@{id=$_.Id;provider=$_.ProviderName;process=$_.ProcessId;utc=$_.TimeCreated.ToUniversalTime().ToString('o');xml=$_.ToXml()}
        } | Export-Csv -Encoding UTF8 -NoTypeInformation (Join-Path $folder 'process-events.csv')
        $report.productPid=$appId
        $report.sourceBytes=$spec.actors[1].final
    }
}
try {
    if ($root -notmatch '^[a-z]:\\' -or [IO.DriveInfo]::new($root.Substring(0,3)).DriveFormat -ne 'NTFS') {throw 'Use a local NTFS temporary drive'}
    if ((Get-PSDrive -Name $root.Substring(0,1)).Free -lt 6GB) {throw 'Need at least 6 GiB free on the local temporary drive'}
    $zip=Join-Path $PSScriptRoot 'nxmd-v0.4.0-alpha-windows-x64.zip'
    Check-Hash $zip $zipHash
    $install=Join-Path $root 'install'
    Expand-Archive -LiteralPath $zip -DestinationPath $install
    $exe=Join-Path $install 'nxmd.exe'
    Check-Hash $exe $exeHash
    $m=Get-Content (Join-Path $install 'package.json') -Raw | ConvertFrom-Json
    if ($m.commit -cne $source -or $m.product -cne 'nxmd' -or $m.version -cne '0.4.0-alpha' -or
        $m.target -cne 'x86_64-pc-windows-msvc' -or $m.executable_sha256 -cne $exeHash -or
        (Get-Content (Join-Path $install 'commit.txt') -Raw).Trim() -cne $source) {throw 'Wrong package'}
    $report.stage='observer acquisition'
    $url='https://download.sysinternals.com/files/ProcessMonitor.zip'
    $dist=Join-Path $PSScriptRoot 'ProcessMonitor.zip'
    if (Test-Path -LiteralPath $dist) {
        $report.distribution='Local copy of pinned Microsoft ZIP'
    } else {
        $dist=Join-Path $root 'ProcessMonitor.zip'
        $report.distribution=$url
        [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
        Invoke-WebRequest -UseBasicParsing -Uri $url -TimeoutSec 90 -OutFile $dist
    }
    Check-Hash $dist $distHash
    $report.distributionSha256=$distHash
    Expand-Archive -LiteralPath $dist -DestinationPath (Join-Path $root 'observer')
    $tool=Join-Path $root 'observer\Procmon64.exe'
    Check-Tool
    $data=Join-Path $install 'data'
    $vault=(New-Item -ItemType Directory -Path (Join-Path $root 'vault')).FullName
    $isolated=(New-Item -ItemType Directory -Path (Join-Path $root 'localappdata')).FullName
    $note=Join-Path $vault 'Trace.md'
    [IO.File]::WriteAllText($note,'controlled')
    $profileDir=[IO.Directory]::CreateDirectory((Join-Path $data 'profile')).FullName
    $seed=@{vault=$vault;tabs=@('Trace.md');active=0} | ConvertTo-Json
    [IO.File]::WriteAllText((Join-Path $profileDir 'session.json'),$seed)
    $report.monitorVersion=(Get-Item $tool).VersionInfo.FileVersion
    $report.os=[Environment]::OSVersion.VersionString
    $report.powershell=$PSVersionTable.PSVersion.ToString()
    $report.stage='qualification'
    Write-Host 'Qualifying the observer before starting the editor...'
    Capture 'qualification'
    $report.stage='workload'
    Write-Host 'Continuous recording. Do not touch the keyboard or mouse.'
    Capture 'workload'
    $report.stage='complete'
    $report.result='PASS'
} catch {
    $report.reason=$_.Exception.Message.Replace($root,'<scratch>').Replace($PSScriptRoot,'<kit>')
    ($_ | Out-String) + $_.ScriptStackTrace | Set-Content -Encoding UTF8 (Join-Path $root 'failure.txt')
    Write-Warning $report.reason
} finally {
    $report.finish=[DateTime]::UtcNow.ToString('o')
    Get-ChildItem -LiteralPath $root -File -Recurse | Get-FileHash -Algorithm SHA256 |
        Export-Csv -NoTypeInformation -Encoding UTF8 (Join-Path $root 'private-hashes.csv')
    Json $report (Join-Path $root 'summary.json')
    Write-Host "Result: $($report.result). Review $root\summary.json"
}
if ($report.result -ne 'PASS') {exit 1}
