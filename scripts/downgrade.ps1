param([string]$version)
$ErrorActionPreference='Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Only disposable runner'}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$result=(mkdir receipts).FullName
$scratch=(mkdir (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$env:LOCALAPPDATA=(mkdir "$scratch/isolated").FullName
if($version -eq 'release'){
  $zip='221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542'
  $source='e510d16131981ba1e4b456ddcb6e51dac07cf362'
  $hash='8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b'
  Invoke-WebRequest 'https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/nxmd-v0.4.0-alpha-windows-x64.zip' -OutFile old.zip
}else{
  $zip='5b7459d12c26da6a5d4d55d8e1b2df1d47d210685fc274f2ebda7c06dd6a9600'
  $source='7bc73a77eb8ac85491798231aef0f7963ece6e83'
  $hash='140495fe0e38d47f1f73b45aa857fb465407b98a72d2b01c6e31bb5af7030354'
  gh api repos/nxway/nxmd/actions/artifacts/16719693295/zip > old.zip
  if ($LASTEXITCODE){throw 'Artifact download'}
}
if((Get-FileHash old.zip).Hash -ne $zip){throw 'Wrong archive'}
Expand-Archive old.zip old
if((Get-Content old/commit.txt) -cne $source -or (Get-Content old/package.json -Raw|ConvertFrom-Json).executable_sha256 -ne $hash){throw 'Wrong identity'}
@{zip=$zip;source=$source;exe=$hash;os=[Environment]::OSVersion.VersionString;runner=$env:ImageVersion;run=$env:GITHUB_RUN_ID}|ConvertTo-Json|Set-Content "$result/package.json"
function Fingerprint {
  $s=python -c 'import os,sys,hashlib,json;print(json.dumps([[os.stat(p).st_ino,os.stat(p).st_mtime_ns,hashlib.sha256(open(p,"rb").read()).hexdigest()] for p in sys.argv[1:]]))' $session $note "$slot/lease" "$slot/draft.json"
  if($LASTEXITCODE){throw 'fingerprint'}
  return $s
}
foreach($case in @('populated','empty','legacy')){
  $dir=(mkdir "$scratch/$case").FullName
  $exe=(Copy-Item old/nxmd.exe $dir -PassThru).FullName
  $profileDir=(New-Item -ItemType Directory -Force "$dir/data/profile").FullName
  $session=Join-Path $profileDir session.json
  $slot=(New-Item -ItemType Directory -Force "$profileDir/recovery-v1/doc-check").FullName
  $vault=(mkdir "$scratch/vault-$case-Ω").FullName
  $sub=mkdir "$vault/Nested"
  $note=Join-Path $vault Note.md
  [IO.File]::WriteAllText($note,'protected')
  [IO.File]::WriteAllText("$slot/lease",'')
  $text='retained edit'
  $draft=@{draft=@{version=1;vault=$vault;note='Note.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1;nanos_since_epoch=0}};text_sha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()}
  [IO.File]::WriteAllText("$slot/draft.json",($draft|ConvertTo-Json -Depth 6))
  $body=[ordered]@{version=2;vault=[ordered]@{current=$vault;explorer=@([ordered]@{root=$vault;identity=('a'*64);expanded=@('Nested')})};recent=@($vault);tabs=@('Note.md');active=0;sidebar_width=231.0;sidebar_visible=$false}
  if($case -eq 'empty'){$body.vault.current=$null;$body.vault.explorer=@();$body.recent=@();$body.tabs=@()}
  if($case -eq 'legacy'){$body.Remove('version');$body.vault=$vault}
  [IO.File]::WriteAllText($session,($body|ConvertTo-Json -Depth 8))
  Copy-Item $session "$result/$case-before.json"
  $before=Fingerprint
  if((Get-FileHash $exe).Hash -ne $hash){throw 'Executable mismatch'}
  $child=Start-Process $exe -WorkingDirectory $scratch -PassThru
  try{
    $deadline=[DateTime]::UtcNow.AddSeconds(35)
    do {$child.Refresh();if($child.HasExited){throw "Early exit $case"};Start-Sleep -Milliseconds 75}until($child.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
    $elem=[Windows.Automation.AutomationElement]::FromHandle($child.MainWindowHandle)
    $class=$elem.Current.ClassName
    $msg=($elem.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}) -join ' '
    if(!$child.CloseMainWindow() -or !$child.WaitForExit(15000)){throw "No orderly exit $case"}
    $after=Fingerprint
    Copy-Item $session "$result/$case-after.json"
    @{case=$case;pid=$child.Id;class=$class;message=$msg;exit=$child.ExitCode;before=($before|ConvertFrom-Json);after=($after|ConvertFrom-Json)} |ConvertTo-Json -Depth 6|Tee-Object "$result/$case.json"
    if($case -eq 'legacy'){
      if($class -eq '#32770' -or $child.ExitCode -ne 0 -or (Get-Content $session -Raw|ConvertFrom-Json).vault -cne $vault){throw 'Legacy control'}
    }elseif($class -ne '#32770' -or !$msg.Contains('Cannot load') -or !$msg.Contains('session.json') -or $child.ExitCode -ne 1 -or $before -cne $after){throw "Downgrade refusal $case"}
  }finally{if(!$child.HasExited){$child.Kill();$child.WaitForExit()};$child.Dispose()}
}
