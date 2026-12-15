$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$result=(mkdir 'evidence/migration').FullName
$scratch=(mkdir (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$env:LOCALAPPDATA=(mkdir "$scratch/isolated").FullName
Invoke-WebRequest 'https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/nxmd-v0.4.0-alpha-windows-x64.zip' -OutFile old.zip
if((Get-FileHash old.zip).Hash -ne '221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542'){throw 'release mismatch'}
Expand-Archive old.zip old
$pins=Get-Content probes.json -Raw|ConvertFrom-Json
function Stamp([string[]]$paths){
  $s=python -c 'import os,sys,hashlib,json;print(json.dumps([[os.stat(p).st_ino,os.stat(p).st_mtime_ns,hashlib.sha256(open(p,"rb").read()).hexdigest()] for p in sys.argv[1:]]))' @paths
  if($LASTEXITCODE){throw 'fingerprint'}
  return $s
}
function Run-Reader($version,$mode){
  $hash=switch($version){
    'old' {'8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b'}
    'package' {$env:F4_LC_PACKAGE_HASH}
    default {$pins.$version.exe}
  }
  $exe=(Copy-Item "$version/nxmd.exe" "$dir/nxmd.exe" -Force -PassThru).FullName
  if ((Get-FileHash $exe).Hash -ne $hash){throw 'identity mismatch'}
  $opts=@{WorkingDirectory=$scratch;FilePath=$exe;PassThru=$true}
  if($version -eq 'package'){$opts.ArgumentList='--upgrade-session'}
  $child=Start-Process @opts
  $msg=''
  try{
    if($mode -eq 'ok'){
      if(!$child.WaitForExit(15000) -or $child.ExitCode -ne 0){throw 'invalid success'}
    }else{
      $deadline=[DateTime]::UtcNow.AddSeconds(15)
      do {$child.Refresh();if($child.HasExited){throw "Early exit $case"};Start-Sleep -Milliseconds 60}until($child.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
      $elem=[Windows.Automation.AutomationElement]::FromHandle($child.MainWindowHandle)
      $msg=($elem.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}) -join ' '
      if($elem.Current.ClassName -ne '#32770' -or !$msg.Contains('session.json')){throw "wrong diagnostic $msg"}
      if($mode -eq 'kill'){
         if(!(Test-Path $backup) -or (Get-FileHash $session).Hash -ne (Get-FileHash $backup).Hash){throw 'backup boundary'}
         $child.Kill();$child.WaitForExit()
      }else{
         if(!$child.CloseMainWindow() -or !$child.WaitForExit(15000) -or $child.ExitCode -ne 1){throw "wrong refusal $case"}
         if($version -in @('B','old') -and !$msg.Contains('expected path string')){throw "not rejected on type $msg"}
      }
    }
    @{test=$case;mode=$mode;binary=$version;sha=$hash;pid=$child.Id;message=$msg;exit=$child.ExitCode}|ConvertTo-Json -Compress|Tee-Object -Append "$result/actions.jsonl"
  }finally{if(!$child.HasExited){$child.Kill();$child.WaitForExit()};$child.Dispose()}
}
foreach($generation in 1,2,3,4){
 foreach($variant in @('populated','empty','duplicate','unsupported','malformed','oversized','collision','interrupted')){
  $case="v$generation-$variant"

  $dir=(mkdir "$scratch/$case").FullName
  $p=(New-Item -ItemType Directory -Force "$dir/data/profile").FullName
  $session=Join-Path $p session.json
  $backup=Join-Path $p "session.v$generation.backup.json"
  $slot=(New-Item -ItemType Directory -Force "$p/recovery-v1/doc-check").FullName
  $vault=(mkdir "$scratch/vault-$case-Ω").FullName
  $note=Join-Path $vault Note.md
  [IO.File]::WriteAllText($note,'protected')
  [IO.File]::WriteAllText("$slot/lease",'')
  $text='retained edit'
  $draft=@{draft=@{version=1;vault=$vault;note='Note.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1;nanos_since_epoch=0}};text_sha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()}
  [IO.File]::WriteAllText("$slot/draft.json",($draft|ConvertTo-Json -Depth 6))
  $body=[ordered]@{vault=$vault;recent=@($vault);tabs=@('Note.md');active=0;sidebar_width=231.0;sidebar_visible=$false}
  if($variant -eq 'empty'){$body.vault=$null;$body.recent=@();$body.tabs=@()}
  $rootPath=$body.vault
  $records=@()
  $placement=$null
  if($generation -gt 1){
    if($rootPath){$records+=@{identity='b'*64;root=$rootPath;expanded=@('one','one\two')}}
    $body.version=$generation
    $body.vault=@{current=$rootPath;explorer=$records}
    [IO.File]::WriteAllText("$p/session.v1.backup.json",'legacy evidence')
  }
  if($generation -ge 3){$placement=@{display='OLD';x=-35;y=50;width=710;height=510;maximized=$true};$body.window=$placement}
  if($generation -eq 4){
    $body.carets=@()
    if($rootPath){$body.carets+=@{vault='b'*64;path='Note.md';file='c'*64;sha256=(Get-FileHash $note).Hash.ToLowerInvariant();offset=2}}
  }
  $bytes=($body|ConvertTo-Json -Depth 8)+[Environment]::NewLine
  switch($variant){
    'duplicate' {$bytes='{"tabs":[],"t\u0061bs":[]}'}
    'unsupported' {$bytes='{"version":42}'}
    'malformed' {$bytes='{"active":'}
    'oversized' {$bytes=(' '*8388608)+'{}'}
    'collision' {[IO.File]::WriteAllText($backup,'must survive')}
  }
  [IO.File]::WriteAllText($session,$bytes)
  $rest=@($note,"$slot/lease","$slot/draft.json")
  if($generation -gt 1){$rest+="$p/session.v1.backup.json"}
  $source=Stamp $rest
  $pre=Stamp @($session)
  if($variant -in 'populated','empty','interrupted'){
    Copy-Item $session "$result/$case-original.json"
    if($variant -eq 'interrupted'){
      $held=[IO.File]::Open($session,'Open','Read','ReadWrite')
      try{Run-Reader package kill}finally{$held.Dispose()}
      if((Stamp @($session)) -cne $pre){throw 'original changed across kill'}
      $bak=Stamp @($backup)
    }
    Run-Reader package ok
    if([IO.File]::ReadAllText($backup) -cne $bytes -or (Get-FileHash $backup).Hash -ne (Get-FileHash "$result/$case-original.json").Hash){throw 'backup differs'}
    if($variant -eq 'interrupted' -and (Stamp @($backup)) -cne $bak){throw 'clobbered recovery evidence'}
    $s=Get-Content $session -Raw|ConvertFrom-Json
    $body.version=5
    $body.vault=@{current=$rootPath;explorer=$records}
    $body.window=$placement
    if($generation -ne 4){$body.carets=@()}
    if(![Text.Json.Nodes.JsonNode]::DeepEquals([Text.Json.Nodes.JsonNode]::Parse(($body|ConvertTo-Json -Depth 9)),[Text.Json.Nodes.JsonNode]::Parse([IO.File]::ReadAllText($session)))){throw "wrong upgraded contents $case $s"}
    Copy-Item $session "$result/$case-published.json"
    $stamp=Stamp @($session,$backup)
    $readers=if($variant -ne 'interrupted'){@('old','B','M','W','V')}else{@('M','W','V')}
    foreach($reader in $readers){
      Run-Reader $reader reject
      if((Stamp @($session,$backup)) -cne $stamp -or (Stamp $rest) -cne $source){throw 'downgrade mutation'}
    }
  }else{
    Run-Reader package reject
    if((Stamp @($session)) -cne $pre){throw 'rewritten on refusal'}
    if($variant -eq 'collision'){if([IO.File]::ReadAllText($backup) -cne 'must survive'){throw 'backup replaced'}}
    elseif(Test-Path $backup){throw 'backup on invalid input'}
  }
  if((Stamp $rest) -cne $source){throw 'note, draft or lease changed'}
  @{invariants=$source;sessionBefore=$pre;sessionAfter=(Stamp @($session));pass=$case}|ConvertTo-Json -Compress|Tee-Object -Append "$result/proof.jsonl"
}
}
