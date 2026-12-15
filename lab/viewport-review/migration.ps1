Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
function Reader([string]$build){
    $script:exe=(Copy-Item "$build/nxmd.exe" "$appDir/nxmd.exe" -Force -PassThru).FullName
    $env:F4_LC_PACKAGE_HASH=$packages.$build.exe
    if((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Reader identity mismatch'}
}
function Stamp {
  $paths=@(Get-ChildItem "$profile/session*.json" -File|Sort-Object Name|ForEach-Object {$_.FullName})
  $s=python -c 'import os,sys,hashlib,json;print(json.dumps([[os.path.basename(p),os.stat(p).st_ino,os.stat(p).st_mtime_ns,hashlib.sha256(open(p,"rb").read()).hexdigest()] for p in sys.argv[1:]]))' @paths
  if($LASTEXITCODE -or !$s){throw 'fingerprint'}
  return $s
}
function Challenge([string]$build,[string]$label,[bool]$upgrade,[bool]$accept){
    $script:role=$label
    Reader $build
    $before=Stamp
    $saved=(Get-FileHash $session).Hash
    $opts=@{WorkingDirectory=$root;FilePath=$exe;PassThru=$true}
    if($upgrade){$opts.ArgumentList='--upgrade-session'}
    $child=Start-Process @opts
    $msg=''
    try{
       if($accept){
         if(!$child.WaitForExit(15000) -or $child.ExitCode -ne 0 -or (Current).version -ne 5 -or (Get-FileHash "$profile/session.v4.backup.json").Hash -ne $saved){throw 'v4 consent or backup error'}
       }else{
         $deadline=[DateTime]::UtcNow.AddSeconds(15)
         do {$child.Refresh();if($child.HasExited){throw "Early exit $label"};Start-Sleep -Milliseconds 60}until($child.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
         $elem=[Windows.Automation.AutomationElement]::FromHandle($child.MainWindowHandle)
         $msg=($elem.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}) -join ' '
         if($elem.Current.ClassName -ne '#32770' -or !$msg.Contains('session.json')){throw "wrong diagnostic $msg"}
         if(!$child.CloseMainWindow() -or !$child.WaitForExit(15000) -or $child.ExitCode -ne 1){throw "wrong refusal $label"}
       }
       $after=Stamp
       Event reader @{label=$label;binary=$build;exe=$env:F4_LC_PACKAGE_HASH;pid=$child.Id;message=$msg;exit=$child.ExitCode;before=$before;after=$after}
       if(!$accept -and $after -cne $before){throw "session or backups changed $label"}
       Copy-Item $session "$results/$label.json"
    }finally{if(!$child.HasExited){$child.Kill();$child.WaitForExit()};$child.Dispose()}
}

# Author a genuine v4 profile on the integrated v4 binary.
Seed M 'upgrade'
$old=(Get-FileHash "$profile/session.v2.backup.json").Hash
Launch
Key '^{END}'
Require-Offset 'Alpha.md' ([Text.Encoding]::UTF8.GetByteCount($alpha))
Finish
Validate-Notes
$v4=Current
if($v4.version -ne 4 -or $v4.carets.Count -ne 1){throw 'setup'}
Reader C
Launch
Visible 1
Key '^{HOME}'
Require-Offset 'Alpha.md' 0
Key '{DOWN 5}'
Wait-Until {(Current).carets[0].offset -gt 0} 'changed position on v4'
Finish
Validate-Notes
$beforeUpgrade=Current
if($beforeUpgrade.version -ne 4 -or $beforeUpgrade.carets[0].view -or (Test-Path "$profile/session.v4.backup.json")){throw 'opportunistic upgrade'}
Challenge C 'upgrade-populated' $true $true
$afterUpgrade=Current
$afterUpgrade.version=4
if(($beforeUpgrade|ConvertTo-Json -Depth 10 -Compress) -cne ($afterUpgrade|ConvertTo-Json -Depth 10 -Compress)){throw 'changed fields'}
Launch
Visible 1
Key '^{END}'
Require-Offset 'Alpha.md' ([Text.Encoding]::UTF8.GetByteCount($alpha))
# Separate the historical EOF observation from the fully visible challenge.
# Preserve a capture and explicit result even when the last line cannot be seen.
Frame 'end-observed'
Start-Sleep -Milliseconds 650
Frame 'end-settled'
Event eof @{state=Current;old_backup=(Get-FileHash "$profile/session.v2.backup.json").Hash;initial=$old}
if((Get-FileHash "$profile/session.v2.backup.json").Hash -ne $old){throw 'backup after Ctrl+End'}
Key '{UP 10}'
Key '{HOME}'
Require-Offset 'Alpha.md' $offset
Frame 'interior'
Finish
Validate-Notes
if(!(Current).carets[0].view -or (Get-FileHash "$profile/session.v2.backup.json").Hash -ne $old){throw 'missed anchor or old backup'}
Challenge M 'populated-with-anchor' $false $false
Validate-Notes
$upgraded=[IO.File]::ReadAllText($session)
$pattern='"view"\s*:\s*\{[^{}]+\}'
if([regex]::Matches($upgraded,$pattern).Count -ne 1){throw 'missing viewport object'}
foreach($pair in @(
    @('null','null'),
    @('positional','[0,0,1]'),
    @('duplicate','{"anchor":0,"\u0061nchor":0,"clip":0,"geometry":1}'),
    @('underflow','{"anchor":0,"clip":-30001,"geometry":1}'),
    @('overflow','{"anchor":0,"clip":10000,"geometry":1}'),
    @('future','{"anchor":0,"clip":0,"geometry":1,"next":0}'),
    @('after-caret','{"anchor":999999,"clip":0,"geometry":1}'),
    @('negative-key','{"anchor":0,"clip":0,"geometry":-1}')
)){
    $bad=$upgraded -replace $pattern,('"view":'+$pair[1])
    [IO.File]::WriteAllText($session,$bad)
    Challenge C $pair[0] $false $false
}
[IO.File]::WriteAllText($session,($upgraded -replace '"version"\s*:\s*5','"version":4'))
Challenge C 'v4-view-forbidden' $false $false
Validate-Notes

# New isolated no-vault profile. No prior bytes are repaired in the controls.
$appDir=(mkdir "$root/bin-empty").FullName
$profile=(New-Item -ItemType Directory -Force "$appDir/data/profile").FullName
$session=Join-Path $profile 'session.json'
[IO.File]::WriteAllText($session,'{"version":4,"window":null,"carets":[],"vault":{"current":null,"explorer":[]},"recent":[],"tabs":[],"active":0,"sidebar_width":256,"sidebar_visible":true}')
Challenge C 'upgrade-empty' $true $true
Challenge M 'empty-downgrade' $false $false
