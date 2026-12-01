. "$PSScriptRoot/f4-lab.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'pilot')).FullName
$text="# Pilot`r`n`r`nUnicode 東京`r`n"
[IO.File]::WriteAllText((Join-Path $v 'Pilot.md'),$text)
try{
 Open-App $v @('Pilot.md')
 Copy-All $text
 1..10|ForEach-Object {$null=Probe}
 $sam=$null
 # Counterbalanced blocks. Start the collector outside the timed interval.
 foreach($block in 1..8){
   $observed=$block -in 2,3,6,7
   if($observed){
     $sam=Sample "pilot-$block" 120
     Wait-Until {(Test-Path (Join-Path $results "pilot-$block.csv"))} 'sampler start'
     Start-Sleep -Seconds 2
   }
   $app.Refresh();$before=$app.TotalProcessorTime.TotalMilliseconds
   $clock=[Diagnostics.Stopwatch]::StartNew()
   $t=@(1..32|ForEach-Object {Probe})
   $app.Refresh()
   Event 'pilot-block' @{block=$block;observed=$observed;latencies=$t;elapsed_ms=$clock.Elapsed.TotalMilliseconds;cpu_ms=$app.TotalProcessorTime.TotalMilliseconds-$before}
   if($observed){
     $sam.Kill();$sam.WaitForExit();$sam.Dispose()
   }
   Copy-All $text
 }
 $sam=Sample 'cadence' 30
 if(!$sam.WaitForExit(45000) -or $sam.ExitCode -ne 0){throw 'Sampler cadence control failed'}
 $rows=@(Import-Csv (Join-Path $results 'cadence.csv'))
 if($rows.Count -ne 31 -or @($rows.pid|Select-Object -Unique).Count -ne 1 -or [int]$rows[0].pid -ne $app.Id){throw 'Sampler count/PID wrong'}
 $app.Refresh()
 Event 'positive-control' @{private=$app.PrivateMemorySize64;working_set=$app.WorkingSet64;handles=$app.HandleCount;threads=$app.Threads.Count;windows=[F4Window]::Visible($app.Id);sampler=$rows[-1];available_counters=@(Get-Counter -ListSet 'GPU Process Memory' -ErrorAction SilentlyContinue|ForEach-Object CounterSetName)}
 if([int]$rows[-1].user -le 0 -or [int]$rows[-1].handles -lt 1 -or [long]$rows[-1].private_bytes -le 0){throw 'Missing core process/GUI counters'}
 Guard
 Close-App
 if([IO.File]::ReadAllText((Join-Path $v 'Pilot.md')) -cne $text){throw 'Pilot bytes changed'}
}finally{Capture-Lab}
