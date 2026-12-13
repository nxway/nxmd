. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
$v=(New-Item -Type Directory "$root/Timing").FullName
[IO.File]::WriteAllText("$v/A.md","baseline")
try{
 Open-App $v @('A.md')
 Copy-All 'baseline'
 $data=[IO.File]::ReadAllText($session)
 Event 'build' @{hash=$binHash;image=$env:ImageVersion;payload=$data}
 $timer=[Diagnostics.Stopwatch]::new()
 foreach($n in 1..26){
    $observer=[B08Publication]::new($session)
    try{
       $timer.Restart()
       Key '^+l'
       while(!$observer.Consume()){
         if($timer.ElapsedMilliseconds -gt 15000){throw 'Missing rename'}
         [Threading.Thread]::Sleep(1)
       }
       $ack=$timer.Elapsed.TotalMilliseconds
       $s=[IO.File]::ReadAllText($session)|ConvertFrom-Json
       if($s.sidebar_visible -ne ($n%2 -eq 0) -or $s.vault -ne $v -or $s.tabs.Count -ne 1 -or $s.tabs[0] -cne 'A.md' -or $s.active -ne 0 -or $s.sidebar_width -ne 256 -or $s.recent.Count){throw 'Session mismatch'}
       $app.Refresh()
       Event 'toggle' @{n=$n;elapsed=$ack;pid=$app.Id;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count}
    } finally {$observer.Dispose()}
 }
 Close-App
 # Isolated NTFS sibling replace, observing both short reads and blocked writes.
 $dir=(New-Item -Type Directory "$root/timing-files").FullName
 $dest="$dir/session.json"
 [IO.File]::WriteAllText($dest,$data)
 foreach($i in 1..52){
   $timer.Restart()
   $blob=[IO.File]::ReadAllBytes($dest)
   $read=$timer.Elapsed.TotalMilliseconds
   $timer.Restart()
   $tmp="$dir/staged"
   $file=[IO.File]::Open($tmp,'CreateNew','Write','None')
   $file.Write($blob,0,$blob.Length);$file.Flush($true);$file.Dispose()
   $sync=$timer.Elapsed.TotalMilliseconds
   $h=[IO.File]::Open($dest,'Open','Read','ReadWrite')
   $timer.Restart()
   $win=0
   try{[IO.File]::Move($tmp,$dest,$true)}
   catch{$win=$_.Exception.GetBaseException().HResult -band 65535}
   $denied=$timer.Elapsed.TotalMilliseconds
   $h.Dispose()
   if($win -notin 5,32,33){throw "unexpected status $win"}
   $timer.Restart()
   [IO.File]::Move($tmp,$dest,$true)
   $replace=$timer.Elapsed.TotalMilliseconds
   $timer.Restart();[Threading.Thread]::Sleep(100)
   $wake=$timer.Elapsed.TotalMilliseconds
   Event 'timing' @{n=$i;read=$read;stage=$sync;denial=$denied;win=$win;released=$replace;wake=$wake}
 }
}finally{if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()};Capture-Lab}
