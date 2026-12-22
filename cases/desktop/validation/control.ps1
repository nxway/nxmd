param(
 [Parameter(Mandatory)][string]$Case,
 [switch]$Baseline
)
$ErrorActionPreference='Stop'
$which=if($Baseline){'s5'}else{'s6'}
$path=if($Baseline){'baseline/nxmd.exe'}else{'artifacts/nxmd.exe'}
$receipt=if($Baseline){'authentication/prior.json'}else{'authentication/archive.json'}
$pin=Get-Content -Raw -LiteralPath $receipt|ConvertFrom-Json
$dest="results/$which-$Case"
$sha=$pin.exe
if($pin.observedRun -ne $env:GITHUB_RUN_ID -or $pin.driver -ne $env:GITHUB_SHA -or (Get-FileHash $path).Hash -ne $sha){throw 'Launch identity mismatch'}
if ($Case -eq 'settings') {
    # Exercise the established S5 keyboard, appearance and storage contracts.
    & ./native/run.ps1 -Exe $path -ExpectedHash $sha -Results $dest -Controls @('appearance','palette','transfer','editor','note','vault_folder','veto_cancel','veto_save')
} elseif ($Case -eq 'reading') {
    Get-ChildItem native -File | Where-Object { !(Test-Path "matched/$($_.Name)") } | Copy-Item -Destination matched
    & ./matched/run.ps1 -Exe $path -ExpectedHash $sha -Results $dest -Controls workspace
} elseif($Baseline){
    & "./native/$Case.ps1" -Exe $path -ExpectedHash $sha -Results $dest -Baseline
} else {
    & "./native/$Case.ps1" -Exe $path -ExpectedHash $sha -Results $dest
}
$report=Get-Content "$dest/summary.json" -Raw | ConvertFrom-Json
if ($report.run -ne $env:GITHUB_RUN_ID -or $report.controller -ne $env:GITHUB_SHA -or $report.executable -ne $sha -or $report.package.commit -ne $pin.source){throw "Missing or unexpected identity $dest"}
if ($report.planned) {
    if(!$report.results -or !$report.planned.Count){throw "Empty plan $dest"}
    foreach ($key in $report.planned) {if ($report.results.$key.status -ne 'PASS'){throw "$key incomplete"}}
} elseif ($report.status -ne 'PASS' -or [bool]$report.baseline -ne $Baseline.IsPresent) {throw "Incomplete $dest"}
Write-Host "Verified $dest on $sha"
