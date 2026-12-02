$sha='a19029a12aee6ec1cb555490b50f0fb41e3868fe'
$hash=(Get-Content package/instrumented.sha256).Trim()
if((Get-FileHash package/nxmd.exe).Hash -ne $hash -or (Get-Content package/commit.txt).Trim() -cne $sha){throw 'Diagnostic binary mismatch'}
$tmp=Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString('N'))
Copy-Item scripts $tmp -Recurse
$lab=Join-Path $tmp 'audit/f4-lab.ps1'
$s=[IO.File]::ReadAllText($lab).Replace('08a4182de24df0bf46e21bf09e2decec8b00b8a2',$sha).Replace('52577375405c3f6eeaf9e551df0f1b1a4d194b70e0af8f1823323537bb6b51cd',$hash)
[IO.File]::WriteAllText($lab,$s)
$dir=if($env:F4_EVIDENCE_DIRECTORY){$env:F4_EVIDENCE_DIRECTORY}else{'evidence'}
$env:RS_TRACE=Join-Path (Get-Location) "$dir/editor.log"
