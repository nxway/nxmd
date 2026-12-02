# Measures an exact package in a disposable Windows user profile.
param([switch]$HostedDesktop)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$prior=$wanted -eq '00c1a07bf666a1c7a60f827564259a11ec1e6a36'
$nonce=[guid]::NewGuid().ToString('N')
# A new noninteractive local profile can have no initialized Recent folder.
# Resolve/create only this disposable user's known folder before taking the baseline.
$who=[Security.Principal.WindowsIdentity]::GetCurrent()
if($HostedDesktop){
 if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -cne 'nxway/nxmd' -or $env:USERNAME -ine 'runneradmin'){throw 'Expected the disposable GitHub-hosted desktop'}
} elseif($who.Name.Split('\')[-1] -notmatch '^f4lab[0-9a-f]{10}$'){throw 'Expected disposable account'}
# Shell history policies can omit temporary paths. Choose unique directories in
# this throwaway account's Documents folder for the desktop control.
$fixture=if($HostedDesktop){
 $documents=[Environment]::GetFolderPath('MyDocuments')
 if(!$documents -or !$documents.StartsWith($env:USERPROFILE+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Expected own Documents folder'}
 (New-Item -ItemType Directory -Path (Join-Path $documents "nxmd-f4-$nonce")).FullName
}else{$root}
$first=(New-Item -ItemType Directory (Join-Path $fixture "vault A Ω $nonce")).FullName
$second=(New-Item -ItemType Directory (Join-Path $fixture "vault B 東京 $nonce")).FullName
foreach($vault in $first,$second){[IO.File]::WriteAllText((Join-Path $vault '00.md'),(Split-Path $vault -Leaf))}
$recentDir=Join-Path $env:APPDATA 'Microsoft/Windows/Recent'
if(![IO.Path]::GetFullPath($recentDir).StartsWith($env:USERPROFILE+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid disposable Recent path'}
$unverified=[Environment]::GetFolderPath('Recent','DoNotVerify')
New-Item -ItemType Directory -Force $recentDir | Out-Null
if([Environment]::GetFolderPath('Recent') -ne $recentDir){
 if($HostedDesktop){throw 'Interactive account Recent folder differs, leaving settings intact'}
 Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AuditRecentFolder {
 [DllImport("shell32.dll",CharSet=CharSet.Unicode)]
 public static extern int SHSetKnownFolderPath(ref Guid folder,uint flags,IntPtr token,string path);
}
'@
 $recentId=[Guid]'AE50C081-EBD2-438A-8655-8A092E34987A'
 $hr=[AuditRecentFolder]::SHSetKnownFolderPath([ref]$recentId,0,[IntPtr]::Zero,$recentDir)
 if($hr -lt 0){throw "Initializing own disposable Recent folder failed: $hr"}
}
Event 'recent-folder-setup' @{sid=$who.User.Value;original=$unverified;expected=$recentDir;actual=[Environment]::GetFolderPath('Recent')}
Event 'recent-desktop-context' @{hosted=[bool]$HostedDesktop;fixture=$fixture;explorer=@(Get-Process explorer -ErrorAction SilentlyContinue|Select-Object Id,SessionId);trackDocs=[Microsoft.Win32.Registry]::GetValue('HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','Start_TrackDocs',$null);noRecentDocs=[Microsoft.Win32.Registry]::GetValue('HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer','NoRecentDocsHistory',$null)}
function Shell-History {
 $dir=[Environment]::GetFolderPath('Recent')
 if($dir -ne $recentDir -or !(Test-Path -LiteralPath $dir)){throw 'Disposable shell Recent folder unavailable'}
 $shell=New-Object -ComObject WScript.Shell
 try {
  $links=@(foreach($file in Get-ChildItem -LiteralPath $dir -Filter '*.lnk'){
   $link=$shell.CreateShortcut($file.FullName)
   try{[pscustomobject]@{link=$file.Name;target=$link.TargetPath}}finally{[void][Runtime.InteropServices.Marshal]::ReleaseComObject($link)}
  })
 }finally{[void][Runtime.InteropServices.Marshal]::ReleaseComObject($shell)}
 $folderKey=Get-Item 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Explorer/RecentDocs/Folder' -ErrorAction SilentlyContinue
 $entries=@(if($folderKey){foreach($n in $folderKey.GetValueNames()){
  if($n -match '^\d+$'){[Text.Encoding]::Unicode.GetString($folderKey.GetValue($n)).Split([char]0)[0]}
 }})
 $hits=@($links|Where-Object {$_.target -in $first,$second})
 # Folder shortcuts may identify a shell item by PIDL and expose an empty
 # WScript TargetPath. Preserve the actual entries for independent decoding.
 $folderLinks=@(foreach($v in $first,$second){
  $fileName=(Split-Path $v -Leaf)+'.lnk'
  foreach($item in $links|Where-Object {$_.link -ceq $fileName}){
   $path=Join-Path $dir $fileName
   Copy-Item -LiteralPath $path -Destination (Join-Path $results $fileName) -Force
   [pscustomobject]@{link=$fileName;requested=$v;target=$item.target;sha256=(Get-FileHash -LiteralPath $path).Hash}
  }
 })
 $folderHits=@($entries|Where-Object {$_ -in (Split-Path $first -Leaf),(Split-Path $second -Leaf)})
 $destinations=@(foreach($child in 'AutomaticDestinations','CustomDestinations'){
  $base=Join-Path $dir $child
  if(Test-Path $base){foreach($f in Get-ChildItem -LiteralPath $base -File){
   $bytes=[IO.File]::ReadAllBytes($f.FullName)
   foreach($v in $first,$second){
    $needle=Split-Path $v -Leaf
    foreach($offset in 0,1){
     if($bytes.Length -gt $offset -and [Text.Encoding]::Unicode.GetString($bytes,$offset,$bytes.Length-$offset).Contains($needle)){
      [pscustomobject]@{file=$f.Name;fixture=$needle};break
     }
    }
   }
  }}
 })
 [pscustomobject]@{fixtureShortcuts=$folderLinks;destinationHits=$destinations;recent=$dir;links=$links;folderEntries=$entries;hits=$hits;folderHits=$folderHits}
}
function Recent-Vaults([string]$a,[string]$b){
 $paths=@((Current).recent)
 if($paths.Count -ne 2 -or $paths[0] -cne $a -or $paths[1] -cne $b){throw "Wrong portable recent order: $paths"}
 Event 'portable-recent-vaults' $paths
}
# Calibrate the observation on a separate, unique fixture in this disposable SID.
# This is an explicit test-driver write, recorded after the product observations.
function Check-Observer {
 $marker=Join-Path $fixture "observer-$nonce.txt"
 [IO.File]::WriteAllText($marker,'shell observer positive control')
 Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AuditRecentMarker {
 [DllImport("shell32.dll",CharSet=CharSet.Unicode)]
 public static extern void SHAddToRecentDocs(uint flag, [MarshalAs(UnmanagedType.LPWStr)] string path);
}
'@
 [AuditRecentMarker]::SHAddToRecentDocs(3,$marker)
 Start-Sleep -Seconds 3
 $obs=Shell-History
 $seen=@($obs.links|Where-Object {$_.target -ieq $marker})
 Event 'recent-observer-positive' @{marker=$marker;links=$obs.links;matching=$seen.Count}
 if($HostedDesktop -and $seen.Count -ne 1){throw 'Unable to detect the explicit positive-control Recent shortcut'}
}
try{
 $initial=Shell-History; Event 'recent-before' $initial
 if($initial.hits.Count -or $initial.folderHits.Count -or $initial.fixtureShortcuts.Count){throw 'Test paths already in shell history'}
 Open-App $first @('00.md')
 Switch-Vault $second;Switch-Vault $first;Recent-Vaults $first $second
 Event 'recent-after-two-confirmations' (Shell-History)
 Switch-Vault $second -cancel;Recent-Vaults $first $second
 Start-Sleep -Milliseconds 500
 Click-Row 0 '00.md';Close-App
 Start-RetainedSession $first @('00.md') 0 'first' 0
 Switch-Vault $second;Recent-Vaults $second $first
 Start-Sleep -Milliseconds 500
 Click-Row 0 '00.md';Close-App
 Start-RetainedSession $second @('00.md') 0 'second' 0
 Recent-Vaults $second $first;Close-App
 Start-Sleep -Seconds 5
 $final=Shell-History; Event 'recent-after' $final
 if(!$prior -and ($final.hits.Count -or $final.folderHits.Count -or $final.destinationHits.Count -or $final.fixtureShortcuts.Count)){throw 'Corrected Open Vault was registered in shell Recent Documents'}
 if($prior -and !($final.hits.Count -or $final.folderHits.Count -or $final.destinationHits.Count -or $final.fixtureShortcuts.Count -eq 2)){throw 'Prior shell history registration was not independently observable'}
 } finally {
 try {
  Event 'recent-at-exit' (Shell-History)
  Check-Observer
 } finally {Capture-Lab}
}
