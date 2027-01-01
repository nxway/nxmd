# Fresh process, authenticated installation, disposable notes only.
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class DriveCounters {
 [DllImport("kernel32.dll")] static extern bool GetProcessIoCounters(IntPtr process,[Out] ulong[] data);
 [DllImport("psapi.dll")] static extern bool GetPerformanceInfo([Out] byte[] info,int n);
 public static ulong[] Read(IntPtr h) {
    var io=new ulong[6]; if(!GetProcessIoCounters(h,io))throw new Exception("No IO counters");
    return io;
 }
 public static void Check(){
    var p=new byte[104];
    if(IntPtr.Size!=8||!GetPerformanceInfo(p,p.Length))throw new Exception("No x64 host memory counters");
    if((double)BitConverter.ToUInt64(p,8)/BitConverter.ToUInt64(p,16)>0.85 ||
       BitConverter.ToUInt64(p,40)*BitConverter.ToUInt64(p,80)<1073741824UL)throw new Exception("Memory safety stop");
 }
}
'@
function Guard {
    [DriveCounters]::Check()
    if([IO.DriveInfo]::new([IO.Path]::GetPathRoot($out)).AvailableFreeSpace -lt 2GB){throw 'Evidence disk safety stop'}
}
function Mid([double[]]$list){
    $values=@($list|Sort-Object)
    if(!$values.Count){throw 'Empty sample'}
    $l=[int][Math]::Floor(($values.Count-1)/2);$r=[int][Math]::Floor($values.Count/2)
    return ($values[$l]+$values[$r])/2.0
}
function Rest([string]$id,[int]$seconds){
    $t=[Diagnostics.Stopwatch]::StartNew()
    $readings=@()
    $prev=$null
    for($tick=0;$tick -le $seconds;$tick+=2){
        $wait=$tick*1000-$t.ElapsedMilliseconds
        if($wait -gt 0){Start-Sleep -Milliseconds $wait}
        Guard
        $s=Snapshot "$id-$tick"
        $data=[DriveCounters]::Read($proc.Handle)
        $s['readBytes']=$data[3]
        $s['writeBytes']=$data[4]
        if($null -ne $prev){
            $s['cpuPct']=100*($s.cpuMs-$prev.cpuMs)/($s.ms-$prev.ms)
        }
        Write-Observation counters $s
        $readings+=,$s
        $prev=$s
    }
    $settled=@($readings | Select-Object -Last 30)
    $m=[ordered]@{point=$id;pid=$proc.Id;count=$readings.Count;seconds=$t.Elapsed.TotalSeconds;
                  wallCpuPct=100*($s.cpuMs-$readings[0].cpuMs)/($s.ms-$readings[0].ms);
                  medianCpuPct=(Mid @($readings|Select-Object -Skip 1|ForEach-Object {$_.cpuPct}));
                  readBytes=$s.readBytes-$readings[0].readBytes;writeBytes=$s.writeBytes-$readings[0].writeBytes}
    foreach($k in @('handles','user','gdi','threads','private','working')){
        $m[$k]=Mid @($settled|ForEach-Object {$_[$k]})
    }
    Write-Observation settled $m
    Write-Host ('SETTLED '+($m|ConvertTo-Json -Compress))
    return $m
}
function Run-Settled {
    Guard
    $fs=([IO.DriveInfo]::new([IO.Path]::GetPathRoot($note))).DriveFormat
    Write-Host "HOST image=$env:ImageVersion fs=$fs role=$env:TRACK"
    if($env:TRACK -match 'external' -and $fs -ine 'exfat'){throw 'Expected exFAT note'}
    if($env:TRACK -notmatch 'external' -and $fs -ine 'ntfs'){throw 'Expected NTFS note'}
    Seed-Session
    Launch
    Match-Text $first
    Send-Keys '^{HOME}'
    Save-Frame 'ready'
    if($case -eq 'quiet'){
        $discard=Rest 'initial' 120
        $before=Get-Item -LiteralPath $note,$session
        $snap=Rest 'idle' 600
        $after=Get-Item -LiteralPath $note,$session
        foreach($i in 0,1){if($before[$i].LastWriteTimeUtc -ne $after[$i].LastWriteTimeUtc){throw 'Unexpected file update during idle'}}
        if($snap.medianCpuPct -gt 1){throw 'Idle CPU gate'}
    } else {
        $now=$loose
        for($n=1;$n -le 60;$n++){
            Guard
            Path-Field $unicode
            Match-Text $now
            $now=$loose+" "+$n
            Paste $now
            Send-Keys '^s'
            Bytes $unicode $now
            Send-Keys '^w'
            Match-Text $first
            Send-Keys '^{HOME}'
            Write-Observation cycle @{n=$n;elapsed=$clock.Elapsed.TotalMilliseconds}
            if($n%10 -eq 0){
                $at=$n-10
                $snap=Rest "close-$at" 120
                Census "close-$at"
                Check-Session "close-$at"
                Assert-Idle
                if(@(Get-ChildItem -LiteralPath $outside -Force).Count -ne 3){throw 'Unexpected file in standalone folder'}
                if($n -eq 10){$warm=$snap}
                $flags=@()
                foreach($limit in @{handles=8;threads=2;user=4;gdi=4}.GetEnumerator()){
                    $k=$limit.Key
                    if($snap[$k]-$warm[$k] -ge $limit.Value){$flags+=$k}
                }
                $delta=$snap.private-$warm.private
                $rss=$snap.working-$warm.working
                if($rss -gt [math]::Max([double](32MB),0.20*$warm.working)){$flags+='working'}
                Write-Host "MONITOR after=$at privateDelta=$delta workingDelta=$rss flags=$flags"
                if($delta -gt [math]::Max([double](16MB),0.10*$warm.private)){throw 'W2 settled private growth'}
            }
        }
        Bytes $unicode $now
    }
    Save-Frame 'settled'
    Stop-NativeApp
    Check-Session 'after exit'
    Assert-Idle
    Bytes $note $first
}