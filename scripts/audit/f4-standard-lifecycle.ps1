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
$name='nxmd-f4-'+[Guid]::NewGuid().ToString('N')
$principal=New-ScheduledTaskPrincipal -UserId ([Security.Principal.WindowsIdentity]::GetCurrent().Name) -RunLevel Limited -LogonType Interactive
$cmd=(Get-Command pwsh).Source
$action=New-ScheduledTaskAction -Execute $cmd -Argument ('-NoProfile -File "{0}" -Child -Lab "{1}" -Replicate {2}' -f $PSCommandPath,$Lab,$Replicate) -WorkingDirectory (Get-Location)
try{
 Register-ScheduledTask -TaskName $name -Action $action -Principal $principal|Out-Null
 Start-ScheduledTask -TaskName $name
 $clock=[Diagnostics.Stopwatch]::StartNew()
 while(!(Test-Path "$Lab/completion.txt")){
  if($clock.Elapsed.TotalMinutes -gt 30){throw 'Diagnostic reservation expired'}
  Start-Sleep -Seconds 10
 }
 if(([IO.File]::ReadAllText("$Lab/completion.txt")).Trim() -ne 'passed'){throw ([IO.File]::ReadAllText("$Lab/completion.txt"))}
}finally{
 $dir=New-Item -Type Directory -Force evidence
 if(Test-Path "$Lab/token.json"){Copy-Item "$Lab/token.json" $dir}
 if(Test-Path "$Lab/completion.txt"){Copy-Item "$Lab/completion.txt" $dir}
 if(Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue){Unregister-ScheduledTask -TaskName $name -Confirm:$false}
}
