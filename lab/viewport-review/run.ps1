# Windows-only checks on authenticated packages, no application instrumentation.
$ErrorActionPreference='Stop'
$prev=Join-Path $PSScriptRoot '../caret/windows.ps1'
if((git hash-object --path=lab/caret/windows.ps1 $prev) -cne 'b50492d6dab01d210b5b05b04d8d2c8fa30cfa4c'){throw 'Reviewed helper mismatch'}
$intro=([IO.File]::ReadAllText($prev) -split '(?m)^Guard\r?$',2)[0]
if(!$intro.Contains('function Launch {') -or !$intro.Contains("if(`$build -eq 'C')") -or !$intro.Contains('(Current).version -ne 4')){throw 'driver setup boundary'}
$intro=$intro.Replace("if(`$build -eq 'C')","if(`$build -in 'C','M')").Replace('(Current).version -ne 4',"(Current).version -ne `$(if(`$build -eq 'C'){5}else{4})")
[IO.File]::WriteAllText("$PSScriptRoot/_retained.ps1",$intro)
. "$PSScriptRoot/_retained.ps1"
Guard
$role='start'
$clock=[Diagnostics.Stopwatch]::StartNew()
$base='M'
$test='C'
$body=0..127|ForEach-Object {('W'*(4+($_%4)))+' α'+$_.ToString('D3')+('·'*($_%7))}
$marker='W'*16+'X'
$body[117]=$marker
$alpha=$body -join "`r`n"
$offset=[Text.Encoding]::UTF8.GetByteCount($alpha.Substring(0,$alpha.IndexOf($marker)))
$sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($alpha)))
Event environment @{case=$env:REVIEW_CASE;kernel=[Environment]::OSVersion.Version.ToString();image=$env:ImageVersion;source=$sha;offset=$offset;length=[Text.Encoding]::UTF8.GetByteCount($alpha);screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString();wheel=[Windows.Forms.SystemInformation]::MouseWheelScrollLines;driver=$env:GITHUB_SHA}
[IO.File]::WriteAllText("$results/fixture.txt",$alpha)
try{
    if($env:REVIEW_CASE -eq 'frame'){. "$PSScriptRoot/frame.ps1"}
    elseif($env:REVIEW_CASE -eq 'migration'){. "$PSScriptRoot/migration.ps1"}
    elseif($env:REVIEW_CASE -eq 'end'){. "$PSScriptRoot/end.ps1"}
    else{throw 'unrecognized challenge'}
    Event finished $env:REVIEW_CASE
} catch {
    Event failed @{exception=$_.Exception.Message;detail=$_.ScriptStackTrace;role=$role}
    Frame failed
    if($session -and (Test-Path $session)){Copy-Item $session "$results/failed.json"}
    if($appDir -and (Test-Path "$appDir/data/logs")){Copy-Item "$appDir/data/logs" "$results/interrupted" -Recurse}
    throw
} finally {
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
}
