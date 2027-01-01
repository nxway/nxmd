# Supplemental independent runs use separate installations, vaults, reports and processes.
param(
    [Parameter(Mandatory)][string]$Package,
    [Parameter(Mandatory)][string]$Base,
    [Parameter(Mandatory)][string]$Report,
    [Parameter(Mandatory)][ValidateSet("exfat","ntfs")][string]$Filesystem
)
$ErrorActionPreference='Stop'
if(!$IsWindows -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Only for a disposable Windows runner'}
$null=[IO.Directory]::CreateDirectory($Base)
if(@(Get-ChildItem -LiteralPath $Base -Force).Count){throw 'Use a fresh scratch directory'}
$volume=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($Base))
if($volume.DriveFormat -ine $Filesystem){throw 'Wrong test filesystem'}
$modes=@('long','folder')
if($Filesystem -eq 'exfat'){$modes+='portable'}
$failed=@()
foreach($mode in $modes){
    $trial=Join-Path $Base $mode
    $log=Join-Path $Report $mode
    pwsh -NoLogo -NoProfile -STA -File "$PSScriptRoot/exercise.ps1" -Package $Package -Base $trial -Report $log -Original no -Mode $mode
    if($LASTEXITCODE){$failed+=$mode}
}
if($failed.Count){throw "Unexpected results: $failed"}
