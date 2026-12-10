param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$false
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_EVENT_NAME -ne 'workflow_dispatch') {
    throw 'The packaged ETW gate requires an explicitly selected hosted release run'
}
$base=(New-Item -ItemType Directory -Force footprint-raw).FullName
$suite=(New-Item -ItemType Directory -Force (Join-Path $base 'observer-preflight')).FullName
$product=(New-Item -ItemType Directory -Force (Join-Path $base 'shipping')).FullName
$helpers=Join-Path $env:RUNNER_TEMP ('etw-' + [guid]::NewGuid().ToString('N'))
$pythonRoot=Join-Path $helpers 'python'
$qualification=Get-Content "$PSScriptRoot/qualification.json" -Raw | ConvertFrom-Json
if($qualification.verdict -cne 'QUALIFIED' -or $qualification.run -ne '48590156409' -or
   $qualification.review -cne 'ddda1aec3d27f5b970de9c74453ef299d60f4683') {throw 'Expected independent ETW acceptance record'}
foreach($entry in $qualification.sources.psobject.Properties) {
    if((Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $entry.Name)).Hash -ine $entry.Value){throw 'Sealed observer source mismatch'}
}
if((Get-FileHash "$PSScriptRoot/helpers.zip").Hash -ine $qualification.helperArchive) {throw 'Pinned build artifact digest mismatch'}
Expand-Archive "$PSScriptRoot/helpers.zip" $helpers
$manifest=Get-Content "$helpers/helpers.json" -Raw | ConvertFrom-Json
if($manifest.sha -cne $qualification.source -or $manifest.run -ne $qualification.helperRun -or
   $manifest.writer -ine $qualification.writer -or $manifest.controller -ine $qualification.controller -or
   (Get-FileHash "$helpers/writer.exe").Hash -ine $qualification.writer -or (Get-FileHash "$helpers/controller.exe").Hash -ine $qualification.controller) {
    throw 'Precompiled Windows SDK helpers differ from the qualified bytes'
}
Copy-Item "$PSScriptRoot/qualification.json","$helpers/helpers.json" $base
python -m pip install --disable-pip-version-check --quiet --target $pythonRoot --only-binary=:all: dissect.etl==3.14 dissect.util==3.24 dissect.cstruct==4.7 defusedxml==0.7.1
if($LASTEXITCODE){throw 'Pinned ETL reader unavailable'}
$oldPython=$env:PYTHONPATH
$env:PYTHONPATH=$pythonRoot
try {
    & "$PSScriptRoot/capture.ps1" -RawDirectory $suite -HelperDirectory $helpers
    python "$PSScriptRoot/score.py" $suite "$suite/report.json"
    if($LASTEXITCODE){throw 'Same-host synthetic observer failed before the packaged fixture'}
    & "$PSScriptRoot/capture.ps1" -RawDirectory $product -HelperDirectory $helpers -ProductExecutable $Executable -PreflightReport "$suite/report.json"
    python "$PSScriptRoot/score.py" $product "$product/report.json"
    if($LASTEXITCODE){throw 'ETW shipping ownership, lifecycle, write, witness or source-byte gate failed'}
} finally {
    $env:PYTHONPATH=$oldPython
    Remove-Item -LiteralPath $helpers -Recurse -Force
}
