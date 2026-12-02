param([int]$Replicate,[switch]$Child,[string]$Lab,[switch]$ReviewOnly,[string]$PackageCommit,[string]$PackageHash)
$ErrorActionPreference='Stop'
if ($Child) {
 Set-Location $PSScriptRoot/../..
 $env:F4_RESUMED_AUDIT='1'
 if($PackageCommit){$env:F4_LC_PACKAGE_SHA=$PackageCommit;$env:F4_LC_PACKAGE_HASH=$PackageHash}
 $env:RUNNER_TEMP=$Lab
 $principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
 try{
  [IO.File]::WriteAllText("$Lab/token.json",(@{elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator);user=$principal.Identity.Name;session=(Get-Process -Id $PID).SessionId;volume=(Get-Volume -DriveLetter C).FileSystem} | ConvertTo-Json))
  if($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) -or (Get-Volume -DriveLetter C).FileSystem -ne 'NTFS'){throw 'Standard-token NTFS condition unavailable'}
  if($ReviewOnly){& "$PSScriptRoot/f4-lifecycle-attribution.ps1" -Case review -Replicate $Replicate}else{& "$PSScriptRoot/f4-lifecycle.ps1" -Replicate $Replicate}
  Set-Content "$Lab/completion.txt" 'passed'
 }catch{Set-Content "$Lab/completion.txt" $_.ToString();exit 1}
 exit 0
}
$Lab=(New-Item -ItemType Directory ("C:\Users\Public\nxmd-f4-"+[Guid]::NewGuid().ToString('N'))).FullName
$kit=New-Item -ItemType Directory (Join-Path $Lab 'kit')
Copy-Item scripts,package $kit.FullName -Recurse
$name='f4lab'+[Guid]::NewGuid().ToString('N').Substring(0,10)
$secret=ConvertTo-SecureString (([Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(36)))+'-wA1!') -AsPlainText -Force
$account=New-LocalUser -Name $name -Password $secret -Description 'Disposable standard-user F4 fixture'
try{
 if(!(Get-LocalGroupMember -SID 'S-1-5-32-545'|Where-Object SID -eq $account.SID)){Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $account}
 $access='*'+$account.SID.Value+':(OI)(CI)M'
 & icacls.exe $Lab /grant $access | Out-Null
 if($LASTEXITCODE){throw 'Unable to grant the test account access to its fixture'}
 $credential=[pscredential]::new(("$env:COMPUTERNAME\$name"),$secret)
 $childPath=Join-Path $kit.FullName 'scripts/audit/f4-standard-lifecycle.ps1'
 $arguments='-NoProfile -File "{0}" -Child -Lab "{1}" -Replicate {2}' -f $childPath,$Lab,$Replicate
 if($env:F4_LC_PACKAGE_SHA){
  if($env:F4_LC_PACKAGE_SHA -cnotmatch '^[a-f0-9]{40}$' -or $env:F4_LC_PACKAGE_HASH -notmatch '^[a-f0-9]{64}$'){throw 'Invalid child package identity'}
  $arguments+=' -PackageCommit '+$env:F4_LC_PACKAGE_SHA+' -PackageHash '+$env:F4_LC_PACKAGE_HASH
 }
 if($ReviewOnly){$arguments+=' -ReviewOnly'}
 $worker=Start-Process (Get-Command pwsh).Source -Credential $credential -LoadUserProfile -ArgumentList $arguments -WorkingDirectory $kit.FullName -PassThru
 $clock=[Diagnostics.Stopwatch]::StartNew()
 while(!(Test-Path "$Lab/completion.txt")){
  if($worker.HasExited){throw "Standard-user observer exited: $($worker.ExitCode)"}
  if(!(Test-Path "$Lab/token.json") -and $clock.Elapsed.TotalSeconds -gt 45){throw 'Standard observer did not acknowledge launch'}
  if($clock.Elapsed.TotalMinutes -gt 30){throw 'Diagnostic reservation expired'}
  Start-Sleep -Seconds 10
 }
 if(([IO.File]::ReadAllText("$Lab/completion.txt")).Trim() -ne 'passed'){throw ([IO.File]::ReadAllText("$Lab/completion.txt"))}
}finally{
 $dir=New-Item -Type Directory -Force evidence
 if(Test-Path (Join-Path $kit.FullName 'evidence')){Copy-Item (Join-Path $kit.FullName 'evidence/*') $dir -Recurse -Force}
 foreach($n in 'token.json','completion.txt'){if(Test-Path (Join-Path $Lab $n)){Copy-Item (Join-Path $Lab $n) $dir}}
 Remove-LocalUser -SID $account.SID
}
