param([string]$Seed,[string]$Directory)
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -ne 'nxway/nxmd' -or
   $env:GITHUB_REF -ne 'refs/heads/validation/s52-zone-comparison' -or !$IsWindows -or !$Seed -or
   ![IO.Path]::GetFullPath($Directory).StartsWith("$env:RUNNER_TEMP\",[StringComparison]::OrdinalIgnoreCase)){
   throw 'Disposable counterpart only'
}
if([Threading.Thread]::CurrentThread.GetApartmentState().ToString() -ne 'STA'){throw 'Not on STA'}
Add-Type -Path "$PSScriptRoot/Parse.cs"
Add-Type -Path "$PSScriptRoot/Witness.cs"
$Route='shell'
$base=(Resolve-Path snapshots).Path
$audit=Join-Path $base 'shell.jsonl'
. "$PSScriptRoot/values.ps1"
Receipt 'process' @{pid=$PID;apartment='STA';head=$env:GITHUB_SHA;run=$env:GITHUB_RUN_ID}
Receipt 'original' $original
Policy 'policyBefore'
try{
    $clsid=[type]::GetTypeFromCLSID([guid]'C0B4E2F3-BA21-4773-8DBA-335EC946EB8B')
    Prepare-User $vector
    Mark-Zone 'prepared'
    Start-Sleep -Milliseconds 650
    Mark-Zone 'beforeCOM'
    $dialog=[Activator]::CreateInstance($clsid)
    try{
        Mark-Zone 'afterCOM'
        $hresult=[FolderParsing]::Run($Directory)
        Mark-Zone 'afterParse'
        Receipt 'result' @{hr=$hresult}
    } finally { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($dialog) }
    Mark-Zone 'afterRelease'
    Policy 'policyAfter'
}finally{
    Prepare-User $before
    Mark-Zone 'restored'
}
