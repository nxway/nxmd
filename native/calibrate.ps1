$ErrorActionPreference='Stop'
$base=(New-Item -ItemType Directory 'results/witness' -Force).FullName
$test=Start-Process "$PSScriptRoot/positive.exe" -NoNewWindow -PassThru -RedirectStandardOutput "$base/positive.txt"
try{
  $keys=@('\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\*')
  foreach($n in 1..13){
    if($test.HasExited){break}
    $r=Get-Counter -Counter $keys -SampleInterval 1 -MaxSamples 2 -ErrorAction Continue 2>$null|Select-Object -Last 1
    $gpu=@($r.CounterSamples|Where-Object { $_.InstanceName -like "pid_$($test.Id)_*" }|Select-Object Path,Status,CookedValue)
    if(!$test.HasExited){
      $test.Refresh()
      @{t=[DateTime]::UtcNow.ToString('o');pid=$test.Id;bytes=$test.PrivateMemorySize64;values=$gpu}|ConvertTo-Json -Compress -Depth 6|Add-Content "$base/control.jsonl"
    }
  }
}finally{$test.WaitForExit(30000)|Out-Null;$test.ExitCode|Set-Content "$base/code"}
