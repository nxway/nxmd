# Standalone STA feasibility screen only. No NXMD code runs in this leg.
param([ValidateSet("open","pidl","absolute")][string]$Route)
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -ne 'nxway/nxmd' -or
   $env:GITHUB_REF -ne 'refs/heads/validation/s52-picker-alternatives' -or !$IsWindows -or !$Route -or $env:GITHUB_RUN_ATTEMPT -ne '1'){
    throw 'Only the disposable comparison matrix is allowed'
}
$Seed='different'
$base=(New-Item -ItemType Directory -Force snapshots).FullName
$audit=Join-Path $base 'zone.jsonl'
Add-Type -Path "$PSScriptRoot/Witness.cs"
. "$PSScriptRoot/values.ps1"
. "$PSScriptRoot/interaction.ps1"
$scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$install=(New-Item -ItemType Directory "$scratch/trace-install").FullName
$vault=(New-Item -ItemType Directory "$scratch/test-vault").FullName
$incoming=Join-Path $vault 'incoming.json'
Copy-Item scripts/ia-graphite.json $incoming
$inputHash=(Get-FileHash $incoming).Hash
$saving=$Route -ne 'open'
$leaf=if($saving){'explicit.json'}else{'incoming.json'}
$exe=Join-Path $install 'probe.exe'
Copy-Item probe.exe $exe
$env:LOCALAPPDATA=(New-Item -ItemType Directory "$scratch/isolated-localappdata").FullName
$p=$null
Receipt 'environment' @{build=$env:ImageVersion;os=[Environment]::OSVersion.Version.ToString();pwsh=$PSVersionTable.PSVersion.ToString();
    host=$env:RUNNER_ENVIRONMENT;run=$env:GITHUB_RUN_ID;head=$env:GITHUB_SHA;executable=(Get-FileHash $exe).Hash;
    urlmon=(Get-Item "$env:SystemRoot/System32/urlmon.dll").VersionInfo.FileVersion;source=(Get-FileHash "$PSScriptRoot/probe.cpp").Hash}
Receipt 'original' $original
Policy 'policyBefore'
try{
    $psi=[Diagnostics.ProcessStartInfo]::new($exe)
    $psi.WorkingDirectory=$scratch
    $psi.UseShellExecute=$false
    $psi.CreateNoWindow=$true
    foreach($arg in @($Route,$install,(Join-Path $vault $leaf),"$base/native.tsv")){$psi.ArgumentList.Add($arg)}
    Prepare-User $vector
    Confirm-Seed 'beforeLaunch'
    $p=[Diagnostics.Process]::Start($psi)
    Receipt 'process' @{pid=$p.Id;start=$p.StartTime.ToUniversalTime().ToString('o')}
    Exercise-Modal $p.Id ([IntPtr]::Zero) $vault $leaf $saving 'confirm'
    if(!$p.WaitForExit(10000) -or $p.ExitCode){throw "Native comparator failed $($p.ExitCode)"}
    Mark-Zone 'afterExit'
    Receipt 'exit' @{code=$p.ExitCode;pid=$p.Id}
    Policy 'policyAfter'
    $result=Get-Content $audit|ForEach-Object{ConvertFrom-Json $_}
    $modal=($result|Where-Object stage -eq 'modal').data
    $decision=($result|Where-Object stage -eq 'decision').data
    $native=Get-Content "$base/native.tsv"
    if($native[0].Split([char]9)[1] -ne "$($modal.actualOwner)" -or $native -notcontains ("exactPath"+[char]9+"1")){throw 'Wrong parent window or return path'}
    if((Test-Path "$vault/explicit.json") -or (Get-FileHash $incoming).Hash -ne $inputHash){throw 'Unexpected file change'}
    Receipt 'screen' @{observedReference=$decision.baselineField;fullSuggestionVisible=$decision.initialOK;exactReturnedPath=$true;source=$inputHash}
} catch {
    Receipt 'failure' @{error=$_.Exception.Message;line=$_.InvocationInfo.ScriptLineNumber;stack=$_.ScriptStackTrace}
    Capture-Desktop 'failure'
    Mark-Zone 'errorState'
    throw
} finally {
    if($p -and !$p.HasExited){$p.Kill();$p.WaitForExit()}
}
