# Validation-only extension on a disposable actions host. The workflow performs
# package provenance and CMS recipient preflight before running this file.
param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference='Stop'
if (!$IsWindows -or !$env:GITHUB_ACTIONS -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
    !(Get-Location).Path.Equals((Split-Path $PSScriptRoot),[StringComparison]::OrdinalIgnoreCase)) {
    throw 'Run only from the repository root on a fresh hosted Windows desktop'
}
$install=Split-Path (Resolve-Path -LiteralPath $Executable).Path
$m=Get-Content "$install/package.json" -Raw | ConvertFrom-Json
$stamp=(Get-Content "$install/commit.txt" -Raw).Trim()
$sha=(Get-FileHash -LiteralPath $Executable).Hash
if ($m.commit -cne $stamp -or $stamp -cnotmatch '^[a-f0-9]{40}$' -or $m.product -cne 'nxmd' -or
    $m.target -cne 'x86_64-pc-windows-msvc' -or $sha -ne $m.executable_sha256 -or
    (Get-Content "$install/SHA256.txt" -Raw) -notmatch $sha) {throw 'Authenticated package required'}
$evidence=(New-Item -ItemType Directory smoke-results/independent).FullName
$sealed=(New-Item -ItemType Directory footprint-raw).FullName
python -B ./independent/prepare.py
if ($LASTEXITCODE) {throw 'Pinned workload preparation failed'}
python -B ./independent/after.py
if ($LASTEXITCODE) {throw 'Guarding failed'}
python -B ./independent/test_audit.py
if ($LASTEXITCODE) {throw 'Independent control self-tests failed'}
[ordered]@{
    source=$stamp; driver=$env:GITHUB_SHA; run=$env:GITHUB_RUN_ID; sha256=$sha
    image=$env:ImageVersion; os=[Environment]::OSVersion.VersionString
    coverageSource='752b6d552aa5168d9bc6b3ad047996d7ee6949f5'
    extendedSHA256=(Get-FileHash "$sealed/guarded-walk.ps1").Hash
    qualificationSHA256=(Get-FileHash "$sealed/guarded-qualify.ps1").Hash
    observer=(Get-FileHash './scripts/footprint/recording.py').Hash
} | ConvertTo-Json | Set-Content "$evidence/subject.json"
. "$PSScriptRoot/workload.ps1"
Write-ZoneSample 'before-observer'
try {
    & "$sealed/guarded-walk.ps1" -Executable $Executable -ResultDirectory $evidence
} finally {
    Write-ZoneSample 'finished'
    if ((Test-Path "$sealed/fixture.csv") -and (Test-Path "$evidence/identity.json")) {
        python -B ./independent/audit.py $evidence $sealed
        if ($LASTEXITCODE) {throw 'Extended footprint rejected. Inspect audit and indexed coverage receipts.'}
    }
}
if (!(Test-Path "$evidence/audit.json") -or (Get-Content "$evidence/audit.json" -Raw | ConvertFrom-Json).complete -ne $true) {
    throw 'Extended trace incomplete'
}
