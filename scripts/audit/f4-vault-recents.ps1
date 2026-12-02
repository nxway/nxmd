# Runs inside the disposable nonadministrator account, using an exact packaged exe.
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$prior=$wanted -eq '00c1a07bf666a1c7a60f827564259a11ec1e6a36'
$nonce=[guid]::NewGuid().ToString('N')
$first=(New-Item -ItemType Directory (Join-Path $root "vault A Ω $nonce")).FullName
$second=(New-Item -ItemType Directory (Join-Path $root "vault B 東京 $nonce")).FullName
foreach($vault in $first,$second){[IO.File]::WriteAllText((Join-Path $vault '00.md'),(Split-Path $vault -Leaf))}
function Shell-History {
 $dir=[Environment]::GetFolderPath('Recent')
 if(!$dir -or !(Test-Path -LiteralPath $dir)){throw 'Disposable shell Recent folder unavailable'}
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
 $folderHits=@($entries|Where-Object {$_ -in (Split-Path $first -Leaf),(Split-Path $second -Leaf)})
 [pscustomobject]@{recent=$dir;links=$links;folderEntries=$entries;hits=$hits;folderHits=$folderHits}
}
function Recent-Vaults([string]$a,[string]$b){
 $paths=@((Current).recent)
 if($paths.Count -ne 2 -or $paths[0] -cne $a -or $paths[1] -cne $b){throw "Wrong portable recent order: $paths"}
 Event 'portable-recent-vaults' $paths
}
try{
 $initial=Shell-History; Event 'recent-before' $initial
 if($initial.hits.Count -or $initial.folderHits.Count){throw 'Test paths already in shell history'}
 Open-App $first @('00.md')
 Switch-Vault $second;Switch-Vault $first;Recent-Vaults $first $second
 Switch-Vault $second -cancel;Recent-Vaults $first $second
 Click-Row 0 '00.md';Close-App
 Start-RetainedSession $first @('00.md') 0 'first' 0
 Switch-Vault $second;Recent-Vaults $second $first
 Click-Row 0 '00.md';Close-App
 Start-RetainedSession $second @('00.md') 0 'second' 0
 Recent-Vaults $second $first;Close-App
 Start-Sleep -Seconds 5
 $final=Shell-History; Event 'recent-after' $final
 if(!$prior -and ($final.hits.Count -or $final.folderHits.Count)){throw 'Corrected Open Vault was registered in shell Recent Documents'}
 if($prior -and !($final.hits.Count -or $final.folderHits.Count)){throw 'Prior shell history registration was not independently observable'}
} finally {Capture-Lab}
