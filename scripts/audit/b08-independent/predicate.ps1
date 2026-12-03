# Differential control on a disposable directory. Parse the submitted predicate
# from the installed driver and execute its actual Current() and watcher.
. "$PSScriptRoot/../f4-lab.ps1"
. "$PSScriptRoot/../f4-interaction.ps1"
$ast=(Get-Command Switch-Vault).ScriptBlock.Ast
$test=$ast.FindAll({param($n)
 $n -is [Management.Automation.Language.CommandAst] -and $n.GetCommandName() -eq 'Wait-Until' -and
 $n.CommandElements[-1].Extent.Text -eq "'switch persisted'"
},$true)
if($test.Count -ne 1){throw 'Ambiguous submitted predicate'}
$oracle=$test[0].CommandElements[1].ScriptBlock.GetScriptBlock()
$vault=(New-Item -ItemType Directory "$root/expected").FullName
$other=(New-Item -ItemType Directory "$root/prior").FullName
$correct=[ordered]@{vault=$vault;recent=@($vault,$other);tabs=@();active=0;sidebar_width=256.0;sidebar_visible=$true}
$seed=@{vault=$other;tabs=@('00.md');active=0;recent=@($other)}
$expectedJson=Get-ExpectedSwitchJson ($seed|ConvertTo-Json) ([NativeSmoke]::LongPath($vault))
$failed=0
foreach($case in 'correct','different-vault','stale-tabs','stale-active','stale-recent','wrong-width','wrong-visibility','incomplete','unrelated'){
 $payload=[ordered]@{};foreach($k in $correct.Keys){$payload[$k]=$correct[$k]}
 if($case -eq 'different-vault'){$payload.vault=$other}
 if($case -eq 'stale-tabs'){$payload.tabs=@('00.md','01.md');$payload.active=1}
 if($case -eq 'stale-recent'){$payload.recent=@($other)}
 if($case -eq 'stale-active'){$payload.active=1}
 if($case -eq 'wrong-width'){$payload.sidebar_width=280}
 if($case -eq 'wrong-visibility'){$payload.sidebar_visible=$false}
 if($case -eq 'incomplete'){$payload.Remove('tabs')}
 [IO.File]::WriteAllText($session,($correct|ConvertTo-Json))
 $publication=[B08Publication]::new($session)
 try{
  $tmp=Join-Path $profile 'pending'
  [IO.File]::WriteAllText($tmp,($payload|ConvertTo-Json))
  $target=if($case -eq 'unrelated'){Join-Path $profile 'other.json'}else{$session}
  [IO.File]::Move($tmp,$target,$true)
  $timer=[Diagnostics.Stopwatch]::StartNew()
  $accepted=$false
  do{
   if(&$oracle){$accepted=$true;break}
   Start-Sleep -Milliseconds 35
  }while($timer.ElapsedMilliseconds -lt 15000)
  Event 'independent-predicate' @{case=$case;accepted=$accepted;ms=$timer.ElapsedMilliseconds;predicate=$oracle.ToString();actual=(Current);expected=$correct}
  if($accepted -ne ($case -eq 'correct')){$failed++}
 }finally{$publication.Dispose()}
}
if($failed){throw "Submitted publication predicate disagreed with full session in $failed control(s)"}
