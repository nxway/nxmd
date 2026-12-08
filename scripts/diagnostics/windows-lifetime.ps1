# Disposable standard smoke workspace only. Keep the same process and return to one original tab.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class TortureWindow {
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window,int state);
 [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr process,uint flag);
}
'@
$second=(New-Item -ItemType Directory (Join-Path $root 'second')).FullName
[IO.File]::WriteAllText((Join-Path $second 'Smoke.md'),'different vault')
$tool=Get-Command handle64.exe -ErrorAction SilentlyContinue
if (!$tool) {
    $bin=Join-Path $root 'handle64.exe'
    try {
        Invoke-WebRequest 'https://live.sysinternals.com/handle64.exe' -OutFile $bin -TimeoutSec 20
        $signature=Get-AuthenticodeSignature $bin
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {throw 'Signature unavailable'}
        $tool=Get-Command $bin
    } catch { $_.Exception.Message | Set-Content (Join-Path $resultDir 'handle-tool-unavailable.txt') }
}
function Sample-State($tag) {
    $process.Refresh()
    $s=(Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
    if ($s.vault -ine $vault.FullName -or $s.tabs.Count -ne 1 -or $s.tabs[$s.active] -cne 'Smoke.md' -or
        (Get-FileHash $note).Hash -cne $before -or @(Get-ChildItem (Join-Path $config 'recovery-v1') -Recurse -Filter draft.json).Count) {throw "Unmatched state $tag"}
    @{stage=$tag;utc=[DateTime]::UtcNow;pid=$process.Id;cpu_ms=$process.TotalProcessorTime.TotalMilliseconds;handles=$process.HandleCount;threads=$process.Threads.Count;private=$process.PrivateMemorySize64;working=$process.WorkingSet64;user=[TortureWindow]::GetGuiResources($process.Handle,1);gdi=[TortureWindow]::GetGuiResources($process.Handle,0)} | ConvertTo-Json -Compress >> (Join-Path $resultDir 'plateaus.jsonl')
    if ($tool) { & $tool.Source -accepteula -nobanner -s -p $process.Id *> (Join-Path $resultDir "handle-$tag.txt") }
}
function Copy-OrFail($expected) {
    [Windows.Forms.Clipboard]::SetText('identity-sentinel')
    Assert-EditorText $expected
}
Wait-SmokeForeground $mainWindow
Copy-OrFail $text
Sample-State 'warm'
foreach ($cycle in 1..8) {
    foreach ($v in @($second,$vault.FullName)) {
        Open-Dialog '^o'; Select-Path $v $true
        Open-EditorFixture 0 'Smoke.md'
        $expected=if ($v -ceq $second) {'different vault'} else {$text}
        Copy-OrFail $expected
    }
    [void][TortureWindow]::ShowWindow($mainWindow,6)
    Wait-ImageCondition { [TortureWindow]::IsIconic($mainWindow) } 'Minimize not acknowledged'
    [void][TortureWindow]::ShowWindow($mainWindow,9)
    Wait-SmokeForeground $mainWindow
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $white=@()
    do {
        $bmp=Capture-Images ''
        try {
            $bright=0
            foreach($x in 80,180,360,470) {foreach($y in 85,125,190,255) {
                $p=[NativeSmoke]::ScreenPoint($mainWindow,$x,$y)
                $c=$bmp.GetPixel($p[0],$p[1]); if ($c.R -gt 238 -and $c.G -gt 238 -and $c.B -gt 238) {$bright++}
            }}
            $white+=@{ms=$watch.ElapsedMilliseconds;bright=$bright}
            if($bright -eq 16){$bmp.Save((Join-Path $resultDir "white-$cycle.png"))}
        } finally {$bmp.Dispose()}
        if($bright -lt 16){break}
        Start-Sleep -Milliseconds 50
    }while($watch.Elapsed.TotalSeconds -lt 5)
    @{cycle=$cycle; samples=$white} | ConvertTo-Json -Compress >> (Join-Path $resultDir 'restore-frames.jsonl')
    if ($bright -eq 16){throw 'Persistent all-white client sample after restore'}
    Copy-OrFail $text
    Start-Sleep -Seconds 4
    Sample-State "closed-$cycle"
}
Start-Sleep -Seconds 25
Sample-State 'idle'
