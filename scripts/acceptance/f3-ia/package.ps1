$ErrorActionPreference='Stop'
$root=(Get-Location).Path
if ((Get-Content candidate/commit.txt) -ne 'adfb3235ca12e340c92dba5471771e49f051c9d3' -or (Get-FileHash candidate/nxmd.exe).Hash -ne '88a6a9f951b26d9f5c7e031825fd00dfb04dc0aef148f0d15645e992139b443e') { throw 'Package mismatch' }
$dir=Join-Path $env:RUNNER_TEMP 'f3-independent-harness'
Copy-Item scripts $dir -Recurse
$harness=Join-Path $dir 'windows-smoke.ps1'
$s=[IO.File]::ReadAllText($harness).Replace('../tests/fixtures/responsive-exercise-tables.md','ia-source.md').Replace('windows-table-layout.ps1','acceptance/f3-ia/window.ps1')
[IO.File]::WriteAllText($harness,$s)
$word='W'*24
$prefix="| A | B | C | D |`r`n| --- | --- | --- | --- |`r`n| a | b | $word | d |`r`n"
foreach($fixture in 'control','span','rtl'){
    $body=switch($fixture){'control'{$prefix+'| z | x |'} 'span'{$prefix+"| z | $word |"} 'rtl'{"<!-- table:grid cols=160,140 -->`r`n| שם | פריט |`r`n| --- | --- |`r`n| שלום | 東京 |"}}
    [IO.File]::WriteAllText((Join-Path $dir 'ia-source.md'),$body)
    & $harness -Executable (Join-Path $root 'candidate/nxmd.exe') -TableFixture exercise -ResultDirectory "evidence/$fixture"
}
