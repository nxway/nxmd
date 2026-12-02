param([int]$Replicate,[switch]$Child,[string]$Lab)
$ErrorActionPreference='Stop'
if ($Child) {
 Set-Location $PSScriptRoot/../..
 $env:F4_RESUMED_AUDIT='1'
 $env:RUNNER_TEMP=$Lab
 $principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
 try{
  [IO.File]::WriteAllText("$Lab/token.json",(@{elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator);user=$principal.Identity.Name;session=(Get-Process -Id $PID).SessionId;volume=(Get-Volume -DriveLetter C).FileSystem} | ConvertTo-Json))
  if($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) -or (Get-Volume -DriveLetter C).FileSystem -ne 'NTFS'){throw 'Standard-token NTFS condition unavailable'}
  & "$PSScriptRoot/f4-lifecycle.ps1" -Replicate $Replicate
  Set-Content "$Lab/completion.txt" 'passed'
 }catch{Set-Content "$Lab/completion.txt" $_.ToString();exit 1}
 exit 0
}
$Lab=(New-Item -ItemType Directory ("C:\Users\Public\nxmd-f4-"+[Guid]::NewGuid().ToString('N'))).FullName
$cmd=(Get-Command pwsh).Source
try{
 $levelList=& runas.exe /showtrustlevels
 $levelList|Set-Content "$Lab/trustlevels.txt"
 if(($levelList -join ' ') -notmatch '0x20000'){throw 'Windows Basic User trust level unavailable'}
 # RUNAS applies the documented Basic User restriction to the same interactive
 # identity. The child independently checks the effective token and NTFS volume.
 $line='"{0}" -NoProfile -File "{1}" -Child -Lab "{2}" -Replicate {3}' -f $cmd,$PSCommandPath,$Lab,$Replicate
 & runas.exe /trustlevel:0x20000 $line
 if($LASTEXITCODE){throw "Basic User launch returned $LASTEXITCODE"}
 $clock=[Diagnostics.Stopwatch]::StartNew()
 while(!(Test-Path "$Lab/completion.txt")){
  if(!(Test-Path "$Lab/token.json") -and $clock.Elapsed.TotalSeconds -gt 45){throw 'Restricted observer did not acknowledge launch'}
  if($clock.Elapsed.TotalMinutes -gt 30){throw 'Diagnostic reservation expired'}
  Start-Sleep -Seconds 10
 }
 if(([IO.File]::ReadAllText("$Lab/completion.txt")).Trim() -ne 'passed'){throw ([IO.File]::ReadAllText("$Lab/completion.txt"))}
}finally{
 $dir=New-Item -Type Directory -Force evidence
 if(Test-Path "$Lab/token.json"){Copy-Item "$Lab/token.json" $dir}
 if(Test-Path "$Lab/completion.txt"){Copy-Item "$Lab/completion.txt" $dir}
 if(Test-Path "$Lab/trustlevels.txt"){Copy-Item "$Lab/trustlevels.txt" $dir}
}
