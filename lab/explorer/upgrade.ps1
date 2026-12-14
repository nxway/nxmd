$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$result=(mkdir 'evidence/migration').FullName
$scratch=(mkdir (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$env:LOCALAPPDATA=(mkdir "$scratch/isolated").FullName
Invoke-WebRequest 'https://github.com/nxway/nxmd/releases/download/v0.4.0-alpha/nxmd-v0.4.0-alpha-windows-x64.zip' -OutFile old.zip
if((Get-FileHash old.zip).Hash -ne '221555e9acf7d23bbdc7318b830f6be3653fb891b1197b4fc0c76191bc28d542'){throw 'release mismatch'}
Expand-Archive old.zip old
function Stamp([string[]]$paths){
  $s=python -c 'import os,sys,hashlib,json;print(json.dumps([[os.stat(p).st_ino,os.stat(p).st_mtime_ns,hashlib.sha256(open(p,"rb").read()).hexdigest()] for p in sys.argv[1:]]))' @paths
  if($LASTEXITCODE){throw 'fingerprint'}
  return $s
}
function Run-Reader($version,$mode){
  $hash=switch($version){
    'old' {'8609615c1d909eff6a34ec3ae90301e2111a47618c560228eecb8d5eba5e9e2b'}
    'main' {'140495fe0e38d47f1f73b45aa857fb465407b98a72d2b01c6e31bb5af7030354'}
    'package' {$env:F4_LC_PACKAGE_HASH}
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
         if($version -ne 'package' -and !$msg.Contains('expected path string')){throw "not rejected on type $msg"}
      }
    }
    @{test=$case;mode=$mode;binary=$version;sha=$hash;pid=$child.Id;message=$msg;exit=$child.ExitCode}|ConvertTo-Json -Compress|Tee-Object -Append "$result/actions.jsonl"
  }finally{if(!$child.HasExited){$child.Kill();$child.WaitForExit()};$child.Dispose()}
}
foreach($case in @('populated','empty','duplicate','unsupported','malformed','oversized','collision','interrupted')){
  $dir=(mkdir "$scratch/$case").FullName
  $p=(New-Item -ItemType Directory -Force "$dir/data/profile").FullName
  $session=Join-Path $p session.json
  $backup=Join-Path $p session.v1.backup.json
  $slot=(New-Item -ItemType Directory -Force "$p/recovery-v1/doc-check").FullName
  $vault=(mkdir "$scratch/vault-$case-Ω").FullName
  $note=Join-Path $vault Note.md
  [IO.File]::WriteAllText($note,'protected')
  [IO.File]::WriteAllText("$slot/lease",'')
  $text='retained edit'
  $draft=@{draft=@{version=1;vault=$vault;note='Note.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1;nanos_since_epoch=0}};text_sha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()}
  [IO.File]::WriteAllText("$slot/draft.json",($draft|ConvertTo-Json -Depth 6))
  $body=[ordered]@{vault=$vault;recent=@($vault);tabs=@('Note.md');active=0;sidebar_width=231.0;sidebar_visible=$false}
  if($case -eq 'empty'){$body.vault=$null;$body.recent=@();$body.tabs=@()}
  $bytes=($body|ConvertTo-Json -Depth 8)+[Environment]::NewLine
  switch($case){
    'duplicate' {$bytes='{"tabs":[],"t\u0061bs":[]}'}
    'unsupported' {$bytes='{"version":42}'}
    'malformed' {$bytes='{"active":'}
    'oversized' {$bytes=(' '*8388608)+'{}'}
    'collision' {[IO.File]::WriteAllText($backup,'must survive')}
  }
  [IO.File]::WriteAllText($session,$bytes)
  $rest=@($note,"$slot/lease","$slot/draft.json")
  $source=Stamp $rest
  $pre=Stamp @($session)
  if($case -in 'populated','empty','interrupted'){
    Copy-Item $session "$result/$case-original.json"
    if($case -eq 'interrupted'){
      $held=[IO.File]::Open($session,'Open','Read','ReadWrite')
      try{Run-Reader package kill}finally{$held.Dispose()}
      if((Stamp @($session)) -cne $pre){throw 'original changed across kill'}
      $bak=Stamp @($backup)
    }
    Run-Reader package ok
    if([IO.File]::ReadAllText($backup) -cne $bytes -or (Get-FileHash $backup).Hash -ne (Get-FileHash "$result/$case-original.json").Hash){throw 'backup differs'}
    if($case -eq 'interrupted' -and (Stamp @($backup)) -cne $bak){throw 'clobbered recovery evidence'}
    $s=Get-Content $session -Raw|ConvertFrom-Json
    if($s.version -ne 2 -or $s.vault.current -cne $body.vault -or $s.vault.explorer.Count -ne 0 -or ($s.tabs -join '|') -cne ($body.tabs -join '|') -or ($s.recent -join '|') -cne ($body.recent -join '|') -or $s.active -ne 0 -or $s.sidebar_width -ne 231 -or $s.sidebar_visible -ne $false){throw 'workspace changes'}
    Copy-Item $session "$result/$case-published.json"
    $stamp=Stamp @($session,$backup)
    foreach($reader in 'old','main'){
      Run-Reader $reader reject
      if((Stamp @($session,$backup)) -cne $stamp -or (Stamp $rest) -cne $source){throw 'downgrade mutation'}
    }
  }else{
    Run-Reader package reject
    if((Stamp @($session)) -cne $pre){throw 'rewritten on refusal'}
    if($case -eq 'collision'){if([IO.File]::ReadAllText($backup) -cne 'must survive'){throw 'backup replaced'}}
    elseif(Test-Path $backup){throw 'backup on invalid input'}
  }
  if((Stamp $rest) -cne $source){throw 'note, draft or lease changed'}
  @{invariants=$source;sessionBefore=$pre;sessionAfter=(Stamp @($session));pass=$case}|ConvertTo-Json -Compress|Tee-Object -Append "$result/proof.jsonl"
}
