# Run in the foreground nxmd test window. Send physical letter keys through the
# installed Japanese IME. Record persistence independently of editor events.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ImeProbe {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string name, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint tid);
    [DllImport("imm32.dll")] public static extern IntPtr ImmGetDefaultIMEWnd(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr hwnd,uint msg,IntPtr wp,IntPtr lp);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte scan,uint flags,UIntPtr extra);
    public static void Key(byte vk) {
        keybd_event(vk,0,0,UIntPtr.Zero);
        keybd_event(vk,0,2,UIntPtr.Zero);
    }
}
// Observer lives in pwsh and never opens any target files.
public sealed class TimingRecord {
    public long Qpc;
    public string Kind;
    public string Before;
    public string After;
}
public static class IMENames {
    static System.IO.FileSystemWatcher monitor;
    static System.Collections.Concurrent.ConcurrentQueue<TimingRecord> changes = new System.Collections.Concurrent.ConcurrentQueue<TimingRecord>();
    public static long Mark() => System.Diagnostics.Stopwatch.GetTimestamp();
    static void Notice(object src, System.IO.FileSystemEventArgs e) {
        long tick=Mark();
        var r=e as System.IO.RenamedEventArgs;
        changes.Enqueue(new TimingRecord { Qpc=tick, Kind=e.ChangeType.ToString(), Before=r==null ? "" : r.OldName, After=e.Name });
    }
    public static void Start(string path) {
        monitor=new System.IO.FileSystemWatcher(path) {
            IncludeSubdirectories=true, InternalBufferSize=32768,
            NotifyFilter=System.IO.NotifyFilters.DirectoryName|System.IO.NotifyFilters.FileName
        };
        monitor.Created+=Notice;
        monitor.Deleted+=Notice;
        monitor.Renamed+=Notice;
        monitor.Error+=(s,e)=>changes.Enqueue(new TimingRecord {Qpc=Mark(), Kind="ERROR", After=e.GetException().Message});
        monitor.EnableRaisingEvents=true;
    }
    public static TimingRecord[] Stop() {
        monitor.Dispose();
        return changes.ToArray();
    }
}

'@
$record = [ordered]@{ languages=@((Get-WinUserLanguageList).LanguageTag); status='BLOCKED'; reason='Japanese IME activation unverified' }
function Record-Ime {
    $record | ConvertTo-Json -Depth 5 | Tee-Object (Join-Path $resultDir 'ime-observation.json')
}
function Read-ImeEvidence {
    $drafts = @(Get-ChildItem (Join-Path $config 'recovery-v1') -Filter draft.json -Recurse -ErrorAction SilentlyContinue |
        ForEach-Object { (Get-Content $_ -Raw | ConvertFrom-Json).draft.text })
    @{ disk = [IO.File]::ReadAllText($note); drafts = $drafts }
}
function Enable-JapaneseInput {
    Wait-SmokeForeground $mainWindow
    [uint32]$owner = 0
    $tid = [NativeSmoke]::GetWindowThreadProcessId($mainWindow,[ref]$owner)
    $ime = [ImeProbe]::ImmGetDefaultIMEWnd($mainWindow)
    $layouts = @(Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts' |
        Where-Object { $_.PSChildName -match '0411$' -and $_.GetValue('Ime File') } | ForEach-Object PSChildName)
    foreach ($layout in @($layouts) + @('00000411')) {
        $hkl = [ImeProbe]::LoadKeyboardLayout($layout,0)
        if ($hkl -eq [IntPtr]::Zero) { continue }
        [void][ImeProbe]::SendMessage($mainWindow,0x50,[IntPtr]::Zero,$hkl)
        if (([ImeProbe]::GetKeyboardLayout($tid).ToInt64() -band 0xffff) -eq 0x411) { break }
    }
    $record.keyboardLayout = [ImeProbe]::GetKeyboardLayout($tid).ToInt64()
    if (($record.keyboardLayout -band 0xffff) -ne 0x411 -or $ime -eq [IntPtr]::Zero) {
        Record-Ime
        throw 'Japanese input profile unavailable on this runner'
    }
    [void][ImeProbe]::SendMessage($ime,0x283,[IntPtr]6,[IntPtr]1)
    [void][ImeProbe]::SendMessage($ime,0x283,[IntPtr]2,[IntPtr]25)
    $record.openStatus = [ImeProbe]::SendMessage($ime,0x283,[IntPtr]5,[IntPtr]::Zero).ToInt64()
}
function Assert-ImeSelection([string]$expected) {
    [System.Windows.Forms.Clipboard]::SetText([guid]::NewGuid().ToString())
    [System.Windows.Forms.SendKeys]::SendWait('^c')
    Wait-ImageCondition { [System.Windows.Forms.Clipboard]::GetText() -ceq $expected } 'IME selection differs from the original selection'
}
function Select-ImeFixture([string]$expected) {
    [System.Windows.Forms.SendKeys]::SendWait('^a')
    Assert-ImeSelection $expected
}
function Type-Ka {
    [ImeProbe]::Key(0x4b)
    Start-Sleep -Milliseconds 200
    [ImeProbe]::Key(0x41)
    Start-Sleep -Milliseconds 1800
}
function Restart-ImeApp {
    $script:process = Start-Process -FilePath $exe -ArgumentList "`"$($vault.FullName)`"" -PassThru
    Wait-ImageCondition { $process.Refresh(); $process.MainWindowTitle -ceq 'NXMD' } 'IME fixture did not reopen'
    $script:mainWindow = $process.MainWindowHandle
    Enable-JapaneseInput
}
function Check-ImeDisk([string]$expected,[string]$stage) {
    $snapshot = Read-ImeEvidence
    $record[$stage] = $snapshot
    Record-Ime
    if ($snapshot.disk -cne $expected -or $snapshot.drafts.Count -gt 0) {
        throw "IME persistence mismatch at $stage"
    }
}

[IMENames]::Start($root)
Enable-JapaneseInput
Select-ImeFixture $text
Type-Ka
$record.paused = Read-ImeEvidence
$frame = Capture-Images 'ime-before-commit.png'; $frame.Dispose()
$fg=[NativeSmoke]::GetForegroundWindow()
$origin=[datetime]::UtcNow
$clock=[Diagnostics.Stopwatch]::StartNew()
$startTicks=[IMENames]::Mark()
[ImeProbe]::Key(0x0d)
$returnTicks=[IMENames]::Mark()
Start-Sleep -Milliseconds 1800
$readTicks=[IMENames]::Mark()
$record.committed = Read-ImeEvidence
$record.sampleMs=$clock.Elapsed.TotalMilliseconds
$record.writeMs=([IO.File]::GetLastWriteTimeUtc($note)-$origin).TotalMilliseconds
$record.foreground=@($fg -eq $mainWindow;[NativeSmoke]::GetForegroundWindow() -eq $mainWindow)
$record.originalEnter=$origin
$record.processId=$process.Id
$record.exe=(Get-FileHash $exe).Hash
$record.draftTimes=@(Get-ChildItem (Join-Path $config 'recovery-v1') -Filter draft.json -Recurse -ErrorAction SilentlyContinue|ForEach-Object {($_.LastWriteTimeUtc-$origin).TotalMilliseconds})
Record-Ime
if ($record.committed.disk -cne 'か') {
    $record.after=@()
    foreach ($t in 2300,3000,5000,10000) {
        while ($clock.ElapsedMilliseconds -lt $t) {Start-Sleep -Milliseconds 20}
        $record.after+=@{ms=$clock.ElapsedMilliseconds;state=Read-ImeEvidence;lastWrite=([IO.File]::GetLastWriteTimeUtc($note)-$origin).TotalMilliseconds;alive=$process.Responding}
        Record-Ime
    }
$stamp=[IMENames]::Mark()
$events=[IMENames]::Stop()
@{start=$startTicks;returned=$returnTicks;read=$readTicks;end=$stamp;frequency=[Diagnostics.Stopwatch]::Frequency;events=$events}|ConvertTo-Json -Depth 6 |Set-Content (Join-Path $resultDir 'names.json')
    throw 'Physical keys and Enter did not commit exactly one Japanese result'
}
$record.status = 'UNRESOLVED'
$record.reason = 'Native composition verified; checking persistence, history and recovery'
Record-Ime
if ($record.paused.disk -cne $text -or $record.paused.drafts.Count -gt 0) {
    throw 'Preedit reached disk or recovery before Enter'
}

$record.status='PREFIX_ONLY'
$record.reason='First original commit deadline only'
Record-Ime
$stamp=[IMENames]::Mark()
$events=[IMENames]::Stop()
@{start=$startTicks;returned=$returnTicks;read=$readTicks;end=$stamp;frequency=[Diagnostics.Stopwatch]::Frequency;events=$events}|ConvertTo-Json -Depth 6 |Set-Content (Join-Path $resultDir 'names.json')

