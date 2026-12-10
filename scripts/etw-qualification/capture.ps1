$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$false
$root=Join-Path $env:RUNNER_TEMP ("footprint-qualified-"+[guid]::NewGuid().ToString('N'))
$raw=(New-Item -ItemType Directory -Force raw).FullName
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
$exe=(Resolve-Path './writer.exe').Path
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
$ids=@{run=$env:GITHUB_RUN_ID;head=$env:GITHUB_SHA;attempt=$env:GITHUB_RUN_ATTEMPT;runner=$env:ImageVersion;machine=$env:COMPUTERNAME;os=$os;pid=$PID;root=$root;sid=$sid;registrySubkey=$reg;drive=$drive;device=$native.ToString();exe=$exe;exeSha=(Get-FileHash $exe).Hash;controllerSha=(Get-FileHash ./controller.exe).Hash;cases=@();state='initial'}
$ids | ConvertTo-Json -Depth 6 | Set-Content "$raw/identity.json"
$k=$false;$m=$false
try {
    $pi=[Diagnostics.ProcessStartInfo]::new((Resolve-Path ./controller.exe).Path)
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
    $ids.tailPath=Join-Path $root 'observer-tail.bin'
    $ids.tailToken=[guid]::NewGuid().ToString('N')
    $ids.tailBefore=[DateTime]::UtcNow.ToFileTimeUtc()
    [IO.File]::WriteAllText($ids.tailPath,$ids.tailToken,[Text.Encoding]::ASCII)
    if([IO.File]::ReadAllText($ids.tailPath) -cne $ids.tailToken){throw 'Tail witness readback failed'}
    $ids.tailAfter=[DateTime]::UtcNow.ToFileTimeUtc()
    $ids.state='workloads-complete'
} finally {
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
