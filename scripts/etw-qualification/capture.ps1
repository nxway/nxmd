param([Parameter(Mandatory)][string]$RawDirectory,
      [Parameter(Mandatory)][string]$HelperDirectory,
      [string]$ProductExecutable, [string]$PreflightReport)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$false
$root=Join-Path $env:RUNNER_TEMP ("footprint-qualified-"+[guid]::NewGuid().ToString('N'))
$raw=(New-Item -ItemType Directory -Force $RawDirectory).FullName
$names='portable-data','vault','prohibited'
foreach ($name in $names) { New-Item -ItemType Directory -Path (Join-Path $root $name) -Force | Out-Null }
$tag=[guid]::NewGuid().ToString('N')
$reg='Software\NxmdObserverFixture\'+$tag
$regItem="HKCU:\$reg"
New-Item -Path $regItem -Force | Out-Null
New-ItemProperty $regItem -Name AllowedReadOnly -Value 7243 -PropertyType DWord | Out-Null
$manifest=Join-Path $raw 'manifest.etl'
$kernel=Join-Path $raw 'kernel.etl'
$session="footprint-$tag"
$exe=(Resolve-Path (Join-Path $HelperDirectory 'writer.exe')).Path
$controllerExe=(Resolve-Path (Join-Path $HelperDirectory 'controller.exe')).Path
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
using System.Text;
public static class EtwDosDevice {
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
    public static extern uint QueryDosDevice(string dev,StringBuilder target,int length);
}
'@
$drive=[IO.Path]::GetPathRoot($root).TrimEnd('\')
$native=[Text.StringBuilder]::new(2048)
if(![EtwDosDevice]::QueryDosDevice($drive,$native,$native.Capacity)){throw 'Volume mapping missing'}
$os=Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber,Version
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$ids=@{run=$env:GITHUB_RUN_ID;head=$env:GITHUB_SHA;attempt=$env:GITHUB_RUN_ATTEMPT;runner=$env:ImageVersion;machine=$env:COMPUTERNAME;os=$os;pid=$PID;root=$root;sid=$sid;registrySubkey=$reg;drive=$drive;device=$native.ToString();exe=$exe;exeSha=(Get-FileHash $exe).Hash;controllerSha=(Get-FileHash $controllerExe).Hash;cases=@();state='initial'}
$ids.mountedDriveDevices=@{}
foreach($volume in [IO.DriveInfo]::GetDrives()) {
    if($volume.DriveType -ne [IO.DriveType]::Fixed){continue}
    $name=$volume.Name.TrimEnd('\')
    $buffer=[Text.StringBuilder]::new(2048)
    if([EtwDosDevice]::QueryDosDevice($name,$buffer,$buffer.Capacity)){$ids.mountedDriveDevices[$name]=$buffer.ToString()}
}
$ids.currentControlSet=[int](Get-ItemPropertyValue 'HKLM:\SYSTEM\Select' -Name Current)
$ids.kind=if($ProductExecutable){'product'}else{'synthetic'}
$priorLocalAppData=$env:LOCALAPPDATA
$p=$null
if($ProductExecutable) {
    $q=Get-Content -LiteralPath $PreflightReport -Raw | ConvertFrom-Json
    if($q.verdict -cne 'QUALIFIED' -or $q.sourceRun -ne $env:GITHUB_RUN_ID -or
       $q.sourceSHA -ine $env:GITHUB_SHA -or $q.helperSha -ine $ids.exeSha -or
       $q.controllerSha -ine $ids.controllerSha -or $q.machine -cne $env:COMPUTERNAME) {
        throw 'Same-run, same-host observer preflight unavailable'
    }
    . "$PSScriptRoot/../windows-portable-copy.ps1"
    . "$PSScriptRoot/../windows-snapshot.ps1"
    Add-Type -AssemblyName System.Windows.Forms
    $package=Get-Content (Join-Path (Split-Path $ProductExecutable) 'package.json') -Raw | ConvertFrom-Json
    if($package.commit -cne $env:GITHUB_SHA -or $package.executable_sha256 -ine (Get-FileHash $ProductExecutable).Hash) {
        throw 'Shipping artifact provenance mismatch'
    }
    $scratch=$root
    $exe=Copy-PortableExecutable $ProductExecutable (Join-Path $root 'trace-install')
    $data=Join-Path (Split-Path $exe) 'data'
    $vault=(New-Item -ItemType Directory (Join-Path $root 'test-vault')).FullName
    $config=(New-Item -ItemType Directory -Force (Join-Path $data 'profile')).FullName
    $note=Join-Path $vault 'Trace.md'
    [IO.File]::WriteAllText($note,'controlled')
    @{vault=$vault;tabs=@('Trace.md');active=0} | ConvertTo-Json | Set-Content -Encoding utf8NoBOM (Join-Path $config 'session.json')
    $env:LOCALAPPDATA=(New-Item -ItemType Directory (Join-Path $root 'isolated-localappdata')).FullName
    $ids.exe=$exe; $ids.exeSha=(Get-FileHash $exe).Hash
    if($ids.exeSha -ine $package.executable_sha256){throw 'Isolated image differs from packaged bytes'}
    $ids.data=$data; $ids.vault=$vault; $ids.note=$note; $ids.package=$package
    $ids.originalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))
}
function Write-IntervalWitness([string]$Phase) {
    $path=Join-Path $root "observer-$Phase.bin"
    $token=[guid]::NewGuid().ToString('N')
    $from=[DateTime]::UtcNow.ToFileTimeUtc()
    [IO.File]::WriteAllText($path,$token,[Text.Encoding]::ASCII)
    New-ItemProperty $regItem -Name $Phase -Value $token -PropertyType String -ErrorAction Stop | Out-Null
    if([IO.File]::ReadAllText($path) -cne $token -or (Get-ItemPropertyValue $regItem -Name $Phase) -cne $token) {
        throw 'File/registry witness byte verification failed'
    }
    return @{path=$path;token=$token;before=$from;after=[DateTime]::UtcNow.ToFileTimeUtc()}
}
$ids | ConvertTo-Json -Depth 6 | Set-Content "$raw/identity.json"
$k=$false;$m=$false
try {
    $pi=[Diagnostics.ProcessStartInfo]::new($controllerExe)
    $pi.UseShellExecute=$false
    $pi.RedirectStandardInput=$true
    $pi.RedirectStandardOutput=$true
    $pi.ArgumentList.Add($kernel)
    $controller=[Diagnostics.Process]::Start($pi)
    $k=$true
    $ready=$controller.StandardOutput.ReadLineAsync()
    if(!$ready.Wait(15000)){throw 'Kernel controller readiness timed out'}
    $ready.Result | Set-Content "$raw/kernel-start.txt"
    if($ready.Result -cne 'start=0'){throw 'Kernel logger unavailable, including existing-session collision'}
    $providers=Join-Path $raw 'providers.txt'
    @('Microsoft-Windows-Kernel-File 0xffffffffffffffff 5','Microsoft-Windows-Kernel-Registry 0xffffffffffffffff 5') | Set-Content -Encoding ascii $providers
    & logman start $session -ets -o $manifest -f bin -bs 256 -nb 32 128 -pf $providers *> "$raw/manifest-start.txt"
    if($LASTEXITCODE){throw 'Manifest providers failed to start'}
    $m=$true
    $ids.pre=Write-IntervalWitness 'pre'
    if($ProductExecutable) {
        $identity=$ids
        $p=Start-Process $exe -WorkingDirectory $scratch -PassThru
        $identity.targetPid=$p.Id
        $identity.processStart=$p.StartTime.ToUniversalTime().ToString("o")
        $identity.image=$p.MainModule.FileName
        $until=[DateTime]::UtcNow.AddSeconds(35)
        do {$p.Refresh();Start-Sleep -Milliseconds 100} until ($p.MainWindowHandle -ne 0 -or $p.HasExited -or [DateTime]::UtcNow -gt $until)
        if ($p.MainWindowHandle -eq 0) {throw 'Trace fixture failed to launch'}
        Start-Sleep -Seconds 1
        $shell=New-Object -ComObject WScript.Shell
        if (!$shell.AppActivate($p.Id)) {throw 'Could not focus trace fixture'}
        $identity.inputUtc=[DateTime]::UtcNow.ToString("o")
        [Windows.Forms.SendKeys]::SendWait('^{END}')
        [Windows.Forms.SendKeys]::SendWait('x')
        $until=[DateTime]::UtcNow.AddSeconds(12)
        do {Start-Sleep -Milliseconds 100; $saved=Read-SmokeSnapshot $note} until ($saved -ceq 'controlledx' -or [DateTime]::UtcNow -gt $until)
        if ($saved -cne 'controlledx') {throw 'Traced editing did not autosave the expected bytes'}
        if (!$p.CloseMainWindow() -or !$p.WaitForExit(15000) -or $p.ExitCode) {throw 'Traced native close failed'}
        if ([Convert]::ToHexString([IO.File]::ReadAllBytes($note)) -cne [Convert]::ToHexString([Text.Encoding]::UTF8.GetBytes('controlledx'))) {throw 'Final source bytes differ after close'}
        if (Test-Path (Join-Path $env:LOCALAPPDATA 'nxmd')) {throw 'Found unexpected application profile'}
        $identity.verifiedBytesUtc=[DateTime]::UtcNow.ToString("o")
        $identity.exitUtc=$p.ExitTime.ToUniversalTime().ToString("o")
        $ids.finalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($note))
        $ids.cases=@(@{mode='product';pid=$p.Id;startFiletime=$p.StartTime.ToUniversalTime().ToFileTimeUtc();
                        exitFiletime=$p.ExitTime.ToUniversalTime().ToFileTimeUtc();code=$p.ExitCode})
    } else {
        foreach($mode in 'allowed','file-denied','reg-denied'){
            $homeDir=if($mode -ceq 'file-denied'){'prohibited'}else{'portable-data'}
            $scratch=Join-Path $root "$homeDir/$mode-temp.tmp"
            # Deliberately move a file across two allowed policy roots in the positive case.
            $final=if($mode -ceq 'file-denied'){Join-Path $root "prohibited/$mode-final.bin"}else{Join-Path $root "vault/$mode-final.bin"}
            $erase=Join-Path $root "$homeDir/$mode-delete.tmp"
            $marker='etl-'+[guid]::NewGuid().ToString('N')
            $start=[DateTime]::UtcNow
            $psi=[Diagnostics.ProcessStartInfo]::new($exe)
            $psi.UseShellExecute=$false
            foreach($arg in @($mode,$scratch,$final,$erase,$reg,$marker)){$psi.ArgumentList.Add($arg)}
            $proc=[Diagnostics.Process]::Start($psi)
            $actualStart=$proc.StartTime.ToUniversalTime()
            if(!$proc.WaitForExit(15000)){$proc.Kill();throw 'Synthetic fixture timed out'}
            $case=@{mode=$mode;pid=$proc.Id;start=$actualStart.ToString('o');observedStart=$start.ToString('o');exit=$proc.ExitTime.ToUniversalTime().ToString('o');code=$proc.ExitCode;scratch=$scratch;final=$final;erase=$erase;marker=$marker}
            $ids.cases+=@($case)
            if($proc.ExitCode -ne 0){throw "Synthetic helper failed for $mode"}
            if((Test-Path $scratch) -or (Test-Path $erase) -or [IO.File]::ReadAllText($final,[Text.Encoding]::ASCII) -cne $marker){throw "Independent file oracle failed for $mode"}
            $case.startFiletime=$actualStart.ToFileTimeUtc()
            $case.exitFiletime=$proc.ExitTime.ToUniversalTime().ToFileTimeUtc()
            $case.finalHex=[Convert]::ToHexString([IO.File]::ReadAllBytes($final))
            if($mode -ceq 'reg-denied'){
                $val=Get-ItemPropertyValue $regItem -Name QualificationMarker
                $case.registryHex=[Convert]::ToHexString($val)
                if([Convert]::ToHexString($val) -cne $case.finalHex -or (Get-Item $regItem).GetValueNames() -ccontains 'DeleteMe'){throw 'Independent registry-byte oracle failed'}
            }
            $proc.Dispose()
            $ids | ConvertTo-Json -Depth 6 | Set-Content "$raw/identity.json"
        }
    }
    $ids.post=Write-IntervalWitness 'post'
    $ids.tailPath=$ids.post.path
    $ids.state='workloads-complete'
} catch {
    $ids.error=$_.Exception.Message
    throw
} finally {
    if($p -and !$p.HasExited){$p.Kill();$p.WaitForExit()}
    $env:LOCALAPPDATA=$priorLocalAppData
    if($m){& logman stop $session -ets *> "$raw/manifest-stop.txt"; $ids.manifestStop=$LASTEXITCODE}
    if($k){
        $controller.StandardInput.Close()
        if(!$controller.WaitForExit(45000)){throw 'Kernel controller failed to stop'}
        $controller.StandardOutput.ReadToEnd() | Set-Content "$raw/kernel-stop.txt"
        $ids.kernelStop=$controller.ExitCode
        $controller.Dispose()
    }
    $ids | ConvertTo-Json -Depth 6 | Set-Content "$raw/identity.json"
    if(Test-Path $regItem){Remove-Item $regItem -Force}
    if(Test-Path $root){Remove-Item $root -Recurse -Force}
}
if($ids.manifestStop -ne 0 -or $ids.kernelStop -ne 0){throw 'One trace session failed to flush'}
# The native TDH data cover all processes and both original manifest providers. Preserve
# the unmodified ETLs as well. Limit plaintext diagnostics to this encrypted directory.
$out=[IO.StreamWriter]::new("$raw/manifest-all.jsonl",$false,[Text.UTF8Encoding]::new($false))
try {
 Get-WinEvent -Path $manifest -Oldest -ErrorAction Stop | ForEach-Object {
    if($_.ProviderName -notin 'Microsoft-Windows-Kernel-File','Microsoft-Windows-Kernel-Registry'){ return }
    [xml]$xml=$_.ToXml()
    $fields=@{};foreach($p in $xml.Event.EventData.Data){if($p.Name){$fields[$p.Name]=$p.InnerText}}
    $row=@{kind=$_.ProviderName.Split('-')[-1];id=$_.Id;version=$_.Version;pid=$_.ProcessId;tid=$_.ThreadId;time=$_.TimeCreated.ToUniversalTime().ToFileTimeUtc();f=$fields}
    $out.WriteLine(($row|ConvertTo-Json -Depth 4 -Compress))
 }
} finally {$out.Dispose()}
$ids.state='decoded';$ids | ConvertTo-Json -Depth 6 | Set-Content "$raw/identity.json"
