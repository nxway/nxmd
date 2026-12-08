param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [ValidateSet("LF","CRLF")][string]$SelectionEnding,
    [switch]$SpaceControl,
    [switch]$TypedBreak,
    [switch]$LocalLinks,
    [switch]$SystemMix,
    [switch]$SystemLifetime,
    [switch]$SystemImports,
    [ValidateSet("wiki","markdown")][string]$LocalFragment,
    [switch]$ImeProbe,
    [ValidateSet("table","marker")][string]$FindReveal,
    [ValidateSet(10,100,1024,4096,6144)][int]$FindKiB,
    [ValidateSet(100,250,1000,10000,50000)][int]$QuickOpenFiles,
    [ValidateSet(100,250,1000,10000,50000)][int]$VaultSearchFiles,
    [ValidateSet("exercise","oversized","span-control","span","rtl","desktop","desktop-overflow")][string]$TableFixture,
    [ValidateSet("paired","serial","keyboard")][string]$VaultActivation,
    [switch]$WrappedMarkdown,
    [string]$ResultDirectory = "smoke-results"
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/windows-portable-copy.ps1"
$sourceExe = (Resolve-Path $Executable).Path
$resultDir = New-Item -ItemType Directory -Force $ResultDirectory
$root = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString('N'))
$vault = New-Item -ItemType Directory -Path (Join-Path $root 'vault') -Force
$installation = Join-Path $root 'portable 東京'
$exe = Copy-PortableExecutable $sourceExe $installation
$config = New-Item -ItemType Directory -Path (Join-Path $installation 'data/profile') -Force
$logDir = Join-Path $installation 'data/logs'
$note = Join-Path $vault 'Smoke.md'
$text = "# Windows smoke test`r`n`r`n**Native** Markdown with 日本語.`r`n"
if ($TableFixture -eq 'exercise') {
    $text = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '../tests/fixtures/responsive-exercise-tables.md'))
} elseif ($TableFixture -in 'span','span-control') {
    $word = 'W' * 24
    $last = if ($TableFixture -eq 'span') { $word } else { 'x' }
    $text = "| A | B | C | D |`r`n| --- | --- | --- | --- |`r`n| a | b | $word | d |`r`n| z | $last |"
} elseif ($TableFixture -in 'desktop','desktop-overflow') {
    $text = @('| Название | Количество | Цена |','| --- | --- | --- |','| Первый | 10 | 500 |','| Второй | 20 | 1000 |','| Третий | 30 | 1500 |') -join "`r`n"
    if ($TableFixture -eq 'desktop-overflow') { $text = "<!-- table:grid cols=105,124,703 -->`r`n$text" }
} elseif ($TableFixture -eq 'rtl') {
    $text = "<!-- table:grid cols=160,140 -->`r`n| שם | פריט |`r`n| --- | --- |`r`n| שלום | 東京 |"
} elseif ($TableFixture -eq 'oversized') {
    $rows = 1..32 | ForEach-Object { "| Row $_ | 10 | Жим | 中文 | 👩‍💻 | 60s | 20kg | Cable | https://example.com/abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz | Finish |" }
    $text = (@('| Exercise | Sets | Reps | Rest | Notes | Time | Load | Gear | Reference | Cue |',
        '| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |') + $rows) -join "`n"
}
if ($LocalLinks) {
    $text="[[東京 Notes#Deep|Forward]]`r`n`r`n**[Open destination](東京%20Notes.md#Deep)**`r`n`r`nplain"
    $linkTarget=Join-Path $vault '東京 Notes.md'
    $linkBody="[[Smoke|Return]]`r`n"+("ordinary paragraph`r`n"*120)+"# Deep"
    [IO.File]::WriteAllText($linkTarget,$linkBody)
}
if ($LocalFragment) {
    foreach ($d in 'Nested','Targets') { [void][IO.Directory]::CreateDirectory((Join-Path $vault $d)) }
    $note=Join-Path $vault 'Nested/Smoke.md'
    $link=if ($LocalFragment -eq 'wiki') {'[[#Here]]'} else {'[here](#Here)'}
    $text="$link`r`nsource home`r`n# Here"
    $linkTarget=Join-Path $vault 'Targets/Smoke.md'
    $linkBody="different document`r`n# Here"
    [IO.File]::WriteAllText($linkTarget,$linkBody)
}
if ($ImeProbe) {
    $text = 'Original 選択'
    $imeTarget = Join-Path $vault 'IME target.md'
    $imeTargetText = "Title`r`nCheckFocus 日本語"
    [IO.File]::WriteAllText($imeTarget, $imeTargetText)
}
if ($SelectionEnding) {
    $break = if ($SelectionEnding -eq 'LF') { "`n" } else { "`r`n" }
    $fixtureRows = @('ММММММММ', '', 'МММ', '', 'МММММММ')
    if ($WrappedMarkdown) { $fixtureRows[2] = '- **МММ** ' + ('ММММ ' * 16) + 'конец' }
    if ($SpaceControl) { $fixtureRows[3] = '  ' }
    $text = if ($TypedBreak) { $fixtureRows[0..2] -join $break } else { $fixtureRows -join $break }
}
if ($FindKiB) {
    $intro="S42Needle at the first line.`r`n"
    $para=('Local Markdown words with 東京 and Straße. ' * 10) + "`r`n"
    $block=($para * 15) + "| item | value |`r`n| --- | --- |`r`n| 大阪 | 12 |`r`n`r`n"
    $body=[Text.StringBuilder]::new()
    $bytes=[Text.Encoding]::UTF8.GetByteCount($block)
    $n=[Math]::Floor(($FindKiB*1024)/$bytes)
    [void]$body.Append($block*$n)
    $end="`r`n<!-- table:grid cols=180,180 -->`r`n| Item | Hit |`r`n| --- | --- |`r`n| second | S42Needle |`r`n"
    $padding=$FindKiB*1024-[Text.Encoding]::UTF8.GetByteCount($intro+$body.ToString()+$end)
    if($padding -gt 0){[void]$body.Append(('ordinary words. ' * [Math]::Ceiling($padding/16)).Substring(0,$padding))}
    $text=$intro+$body.ToString()+$end
}
if ($FindReveal -eq 'table') {
    $text=@('First FindAlpha here.', '', '<!-- table:grid cols=300,300,300 -->', '| left | middle | right |', '| --- | --- | --- |', '| one | two | FindAlpha |', '') -join "`r`n"
} elseif ($FindReveal -eq 'marker') {
    $text="start`r`n**Formatted**`r`nend"
}
if ($VaultActivation) { $VaultSearchFiles = 250 }
if ($VaultSearchFiles) {
    $sizes=[Collections.Generic.List[int]]::new()
    $sizes.Add([Text.Encoding]::UTF8.GetByteCount($text))
    foreach ($sub in 'A 東京','B café') {
        $base=[IO.Directory]::CreateDirectory((Join-Path $vault "$sub/Notes"))
        $body="Title`r`nStraße-43 in $sub"
        if ($VaultActivation -and $sub -ceq 'A 東京') {
            # Same 7.95 MB ordinary note used by the independent overlapping-click control.
            $body+="`r`n"+(('repeated prose for a bounded disk activation. ' * 128 + "`r`n")*1350)
        }
        [IO.File]::WriteAllText((Join-Path $base.FullName 'План.md'),$body)
        $sizes.Add([Text.Encoding]::UTF8.GetByteCount($body))
    }
    $denseTotal=0
    for ($i=0;$i -lt $VaultSearchFiles-3;$i++) {
        $base=[IO.Directory]::CreateDirectory((Join-Path $vault ('Group {0:D2}/Notes' -f ($i%32))))
        $path=Join-Path $base.FullName ('Meeting {0:D4}.md' -f [int][Math]::Floor($i/32))
        $repeat=if ($i -eq 0) {4096} elseif($i%20 -eq 0) {32} else {1}
        $body="# Meeting $i`r`n`r`n"+("Local prose **dense-key** · 東京 · café · Привет`r`n" * $repeat)
        if($i%5 -eq 0){$body+="| Key | Value |`r`n| --- | --- |`r`n| 👩‍💻 | 2 |`r`n"}
        [IO.File]::WriteAllText($path,$body)
        $sizes.Add([Text.Encoding]::UTF8.GetByteCount($body))
        $denseTotal+=$repeat
    }
}
if ($QuickOpenFiles) {
    # Two matching basenames, mixed scripts and repeated nested paths.
    foreach ($dir in 'Left 東京','Right café') {
        $base=[IO.Directory]::CreateDirectory((Join-Path $vault "$dir/Notes"))
        [IO.File]::WriteAllText((Join-Path $base.FullName 'План.md'), $dir)
    }
    for ($i=0; $i -lt $QuickOpenFiles-3; $i++) {
        $dir=[IO.Directory]::CreateDirectory((Join-Path $vault ('Group {0:D2}/東京' -f ($i%50))))
        $path=Join-Path $dir.FullName ('Meeting {0:D4}.md' -f [int][Math]::Floor($i/50))
        [IO.File]::WriteAllText($path,'disposable')
    }
}
[IO.File]::WriteAllText($note, $text, [Text.UTF8Encoding]::new($false))
$before = (Get-FileHash $note -Algorithm SHA256).Hash
$initialNote=if ($LocalFragment) {'Nested/Smoke.md'} else {'Smoke.md'}
@{vault=$vault.FullName; tabs=@($initialNote); active=0; recent=@()} | ConvertTo-Json | Set-Content (Join-Path $config 'session.json') -Encoding utf8NoBOM
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class NativeSmoke {
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
    [DllImport("user32.dll")] public static extern IntPtr GetOpenClipboardWindow();
    [DllImport("user32.dll")] public static extern bool OpenClipboard(IntPtr owner);
    [DllImport("user32.dll")] public static extern bool CloseClipboard();
    [StructLayout(LayoutKind.Sequential)] struct ClientPoint { public int X, Y; }
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h,ref ClientPoint p);
    public static int[] ScreenPoint(IntPtr h,int x,int y) {
        var p=new ClientPoint { X=x,Y=y };
        if(!ClientToScreen(h,ref p))throw new InvalidOperationException("Missing native client area");
        return new[]{p.X,p.Y};
    }
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode)] static extern uint GetLongPathName(string path,StringBuilder buffer,uint capacity);
    public static string LongPath(string path) {
        var buf=new StringBuilder(32768);
        uint n=GetLongPathName(path,buf,(uint)buf.Capacity);
        if(n==0 || n>=buf.Capacity)throw new InvalidOperationException("Cannot resolve selected vault");
        return buf.ToString();
    }
    public delegate bool EnumProc(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h, int id);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    public static IntPtr Dialog(int pid) {
        IntPtr found=IntPtr.Zero;
        EnumWindows((h,p)=> { uint id; GetWindowThreadProcessId(h,out id); var c=new StringBuilder(256); GetClassName(h,c,256);
            if(id==pid && IsWindowVisible(h) && c.ToString()=="#32770") {found=h; return false;} return true; },IntPtr.Zero);
        return found;
    }
    public static void RightClick(IntPtr h,int x,int y) { var p=new IntPtr((y<<16)|x); SendMessage(h,0x200,IntPtr.Zero,p); SendMessage(h,0x204,new IntPtr(2),p); SendMessage(h,0x205,IntPtr.Zero,p); }
    public static void MiddleClick(IntPtr h,int x,int y) {var p=new IntPtr((y<<16)|x); SendMessage(h,0x207,new IntPtr(16),p); SendMessage(h,0x208,IntPtr.Zero,p);}
    public static void Click(IntPtr h,int x,int y) { var p=new IntPtr((y<<16)|x); SendMessage(h,0x200,IntPtr.Zero,p); SendMessage(h,0x201,new IntPtr(1),p); SendMessage(h,0x202,IntPtr.Zero,p); }
}
'@
function Assert-Alive {
    $process.Refresh()
    if ($process.HasExited) { throw "App crashed during dialog test: $($process.ExitCode)" }
}
# SendWait uses SendInput on modern Windows: it can return before another
# process handles the queued input. Observe completion instead of assuming that
# 400 ms is enough on a hosted runner. Never resend typing or save commands.
. "$PSScriptRoot/windows-snapshot.ps1"
function Wait-ImageCondition([scriptblock]$Condition,[string]$Message) {
    $until=[DateTime]::UtcNow.AddSeconds(20)
    do { Assert-Alive; if (& $Condition) { return }; Start-Sleep -Milliseconds 100 } until ([DateTime]::UtcNow -gt $until)
    throw $Message
}
function Active-ImagePath {
    $s=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
    if ($s.tabs.Count -gt 0) { return $s.tabs[$s.active].Replace('\','/') }
    return ''
}
function Capture-Images([string]$Name) {
    $bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp=[System.Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $g=[System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)
    $g.Dispose()
    if ($Name) { $bmp.Save((Join-Path $resultDir.FullName $Name)) }
    return $bmp
}
function Open-EditorFixture([int]$Row,[string]$Name) {
    # The vault callback queues a catalog scan. A persisted vault path can
    # precede the first frame with explorer row hitboxes. Locate its label
    # ink before the single click, then verify the exact resulting path.
    $y=119+30*$Row
    $point=[NativeSmoke]::ScreenPoint($mainWindow,52,$y)
    Wait-ImageCondition {
        $frame=Capture-Images ''
        try {
            $ink=0
            for ($dy=-6;$dy -le 6;$dy+=2) {
                for ($dx=0;$dx -lt 100;$dx+=2) {
                    $c=$frame.GetPixel($point[0]+$dx,$point[1]+$dy)
                    if ($c.R -gt 100 -and $c.G -gt 110 -and $c.B -gt 90) {$ink++}
                }
            }
            $ink -ge 8
        } finally {$frame.Dispose()}
    } "Explorer row did not paint before opening $Name"
    [NativeSmoke]::Click($mainWindow,100,$y)
    Wait-ImageCondition { (Active-ImagePath) -eq $Name } "Editor fixture did not open: $Name"
}
function Wait-SavedInsertion([string]$Path,[string]$Marker) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-Alive
        $value=Read-SmokeSnapshot $Path
        if ($null -ne $value -and $value.Contains($Marker)) { return $value }
        Start-Sleep -Milliseconds 50
    } while ($timer.Elapsed.TotalSeconds -lt 10)
    throw "Saved insertion '$Marker' missing from $Path after 10 seconds"
}
function Wait-SavedText([string]$Path,[string]$Expected,[string]$Message) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    $actual=$null
    do {
        Assert-Alive
        $actual=Read-SmokeSnapshot $Path
        if ($null -ne $actual -and $actual -ceq $Expected) {
            "$Message verified after $($timer.ElapsedMilliseconds) ms" | Add-Content (Join-Path $resultDir 'input-sync.txt')
            return
        }
        Start-Sleep -Milliseconds 50
    } while ($timer.Elapsed.TotalSeconds -lt 10)
    throw "$Message; expected '$Expected', got '$actual'; foreground=$([NativeSmoke]::GetForegroundWindow()), owner=$mainWindow"
}
function Assert-EditorText([string]$Expected) {
    # An actual Ctrl+A/C round trip proves the editor consumed typing and owns
    # keyboard focus. Copy does not change the document or its undo history.
    # Do not replace clipboard data here: an earlier paste may still be queued.
    if ([System.Windows.Forms.Clipboard]::GetText() -ceq $Expected) { throw 'Copy checkpoint requires distinct initial clipboard contents' }
    $sequence=[NativeSmoke]::GetClipboardSequenceNumber()
    [System.Windows.Forms.SendKeys]::SendWait('^a')
    [System.Windows.Forms.SendKeys]::SendWait('^c')
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-Alive
        # Reading CF_UNICODETEXT holds an exclusive Windows clipboard lock.
        # Wait for a new publication before opening it to verify the bytes.
        if ([NativeSmoke]::GetClipboardSequenceNumber() -eq $sequence) {
            Start-Sleep -Milliseconds 20
            continue
        }
        $actual=[System.Windows.Forms.Clipboard]::GetText()
        if ($null -ne $actual -and $actual -ceq $Expected) {
            "Editor input/copy verified after $($timer.ElapsedMilliseconds) ms; foreground=$([NativeSmoke]::GetForegroundWindow()), owner=$mainWindow" | Add-Content (Join-Path $resultDir 'input-sync.txt')
            [System.Windows.Forms.SendKeys]::SendWait('^{END}')
            return
        }
        Start-Sleep -Milliseconds 50
    } while ($timer.Elapsed.TotalSeconds -lt 10)
    throw "Editor typing/copy failed; expected '$Expected', got '$actual'; foreground=$([NativeSmoke]::GetForegroundWindow()), owner=$mainWindow"
}
function Wait-Dialog {
    $until=[DateTime]::UtcNow.AddSeconds(20)
    do { Assert-Alive; $h=[NativeSmoke]::Dialog($process.Id); if ($h -ne [IntPtr]::Zero) { return $h }; Start-Sleep -Milliseconds 100 } until ([DateTime]::UtcNow -gt $until)
    throw 'Expected native dialog did not appear'
}
function Wait-SmokeForeground([IntPtr]$Window) {
    $until=[DateTime]::UtcNow.AddSeconds(10)
    do {
        Assert-Alive
        if ([NativeSmoke]::GetForegroundWindow() -eq $Window) {return}
        [void][NativeSmoke]::SetForegroundWindow($Window)
        Start-Sleep -Milliseconds 50
    } until ([DateTime]::UtcNow -gt $until)
    throw "Keyboard target never acquired foreground focus; target=$Window foreground=$([NativeSmoke]::GetForegroundWindow())"
}
function Wait-DialogClosed {
    $until=[DateTime]::UtcNow.AddSeconds(20)
    do {
        Assert-Alive
        if ([NativeSmoke]::Dialog($process.Id) -eq [IntPtr]::Zero -and [NativeSmoke]::IsWindowEnabled($mainWindow)) {
            # Closing the native dialog and clearing GPUI's dialog_busy flag
            # run on different queues. Observe the current process's callback
            # before sending a second shortcut to the owner.
            $logFile=Get-ChildItem $logDir -Filter "*-$($process.Id).log"
            $events=@($logFile | Select-String -Pattern ' INFO nxmd::ui:\d+ dialog .* (requested|completed)$')
            $pending=@($events | Where-Object {$_.Line.EndsWith(' requested')}).Count
            $finished=@($events | Where-Object {$_.Line.EndsWith(' completed')}).Count
            if ($finished -eq $pending) {
                Wait-SmokeForeground $mainWindow
                # Allow Windows to finish dismissing shell chrome before the next pointer input.
                Start-Sleep -Milliseconds 300
                return
            }
        }
        Start-Sleep -Milliseconds 75
    } until ([DateTime]::UtcNow -gt $until)
    throw "Dialog closure did not complete; owner=$mainWindow requested=$pending completed=$finished"
}
function Open-Dialog([string]$keys) {
    Wait-SmokeForeground $mainWindow
    [System.Windows.Forms.SendKeys]::SendWait($keys)
    $h=Wait-Dialog
    Wait-SmokeForeground $h
    # The shell initializes the dialog's child controls after showing its HWND.
    $until=[DateTime]::UtcNow.AddSeconds(10)
    while ([NativeSmoke]::GetDlgItem($h,1) -eq [IntPtr]::Zero) {
        Assert-Alive
        if ([DateTime]::UtcNow -gt $until) {throw 'Native dialog confirmation control did not initialize'}
        Start-Sleep -Milliseconds 50
    }
}
function Cancel-Dialog {
    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
    Wait-DialogClosed
}
function Invoke-DialogButton([string]$name) {
    $h=Wait-Dialog
    $button=[NativeSmoke]::GetDlgItem($h,1)
    if ($button -eq [IntPtr]::Zero) { throw 'Native dialog confirmation control missing' }
    $label=[Text.StringBuilder]::new(256)
    [void][NativeSmoke]::GetWindowText($button,$label,256)
    if ($label.ToString().Replace('&','') -ne $name) { throw "Unexpected confirmation label: $label (expected $name)" }
    [void][NativeSmoke]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)

}
function Submit-FolderPath([string]$path) {
    [System.Windows.Forms.SendKeys]::SendWait('^l')
    [System.Windows.Forms.SendKeys]::SendWait($path)
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    Start-Sleep -Milliseconds 800
    Invoke-DialogButton 'Open vault'
}
function Select-Path([string]$path, [bool]$folder=$false) {
    if ($folder) {
        Submit-FolderPath $path
    } else {
        [System.Windows.Forms.SendKeys]::SendWait('%n')
        [System.Windows.Forms.SendKeys]::SendWait('^a')
        [System.Windows.Forms.SendKeys]::SendWait($path)
        Invoke-DialogButton 'Save'
    }
    Wait-DialogClosed
    if ($folder) {
        $expectedVault=[NativeSmoke]::LongPath($path)
        $until=[DateTime]::UtcNow.AddSeconds(15)
        do {
            Assert-Alive
            $snapshot=Read-SmokeSnapshot (Join-Path $config 'session.json')
            if ($snapshot) {
                $sessionState=$snapshot | ConvertFrom-Json
                if ($sessionState.tabs.Count -eq 0 -and $sessionState.vault -and
                    [NativeSmoke]::LongPath($sessionState.vault) -ieq $expectedVault) {return}
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $until)
        throw "Vault switch did not persist the selected directory: $path"
    }
}
$previousDiagnostics=$env:NXMD_DIAGNOSTICS
$env:NXMD_DIAGNOSTICS='verbose'
$originalLocalAppData = $env:LOCALAPPDATA
$process = $null
try {
    $env:LOCALAPPDATA = (New-Item -ItemType Directory (Join-Path $root 'sandbox-profile')).FullName
    $process = Start-Process -FilePath $exe -ArgumentList "`"$($vault.FullName)`"" -PassThru -RedirectStandardOutput (Join-Path $resultDir 'stdout.txt') -RedirectStandardError (Join-Path $resultDir 'stderr.txt')
    if ($env:NXMD_STRESS_SAMPLE -eq '1') {
        $collector = Start-Process pwsh -PassThru -NoNewWindow -ArgumentList "-NoProfile -File `"$PSScriptRoot/audit/f4-sample.ps1`" -TargetPid $($process.Id) -Executable `"$exe`" -Csv `"$($resultDir.FullName)/resources.csv`" -Seconds 1200"
    }
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    do {
        Start-Sleep -Milliseconds 500
        $process.Refresh()
        if ($process.HasExited) { throw "Native app exited before opening a window; exit code $($process.ExitCode)" }
    } until ($process.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
    if ($process.MainWindowHandle -eq 0) { throw 'No native top-level window appeared within 45 seconds' }
    if ($process.MainWindowTitle -ne 'nxmd') { throw "Unexpected window title: $($process.MainWindowTitle)" }
    Start-Sleep -Seconds 3
    $process.Refresh()
    if ($process.HasExited) { throw 'Native application terminated during startup smoke test' }
    if (!$process.Responding) { throw 'Native window is not responding to Windows messages' }
    if ((Get-FileHash $note -Algorithm SHA256).Hash -ne $before) { throw 'Opening a note changed its bytes' }
    $mainWindow=$process.MainWindowHandle
    if ($LocalFragment) { . "$PSScriptRoot/windows-local-fragment.ps1"; return }
    if ($SystemImports) { . "$PSScriptRoot/diagnostics/windows-imports.ps1"; return }
    if ($SystemLifetime) { . "$PSScriptRoot/diagnostics/windows-lifetime.ps1"; return }
    if ($SystemMix) { . "$PSScriptRoot/diagnostics/windows-mix.ps1"; return }
    if ($LocalLinks) { . "$PSScriptRoot/windows-local-links.ps1"; return }
    if ($VaultSearchFiles) {
        . "$PSScriptRoot/windows-vault-search.ps1"
        return
    }
    if ($FindKiB -or $FindReveal) {
        . "$PSScriptRoot/windows-find.ps1"
        return
    }
    if ($QuickOpenFiles) {
        . "$PSScriptRoot/windows-quick-open.ps1"
        return
    }
    if ($TableFixture) {
        . "$PSScriptRoot/windows-table-layout.ps1"
        return
    }
    if ($ImeProbe) {
        . "$PSScriptRoot/windows-ime-probe.ps1"
        return
    }
    if ($SelectionEnding) {
        . "$PSScriptRoot/windows-plain-selection.ps1"
        return
    }
    # Exercise real native dialogs from GPUI event handlers, including cancel and accept.
    [void][NativeSmoke]::SetForegroundWindow($mainWindow)
    [NativeSmoke]::Click($mainWindow,226,32)
    $dialog=Wait-Dialog
    [void][NativeSmoke]::SetForegroundWindow($dialog)
    Cancel-Dialog
    Open-Dialog '^o'; Select-Path $vault.FullName $true
    # Selecting the installation's parent must visibly explain the refusal and
    # preserve the session that was just published for the valid vault.
    $sessionPath=Join-Path $config 'session.json'
    $acceptedSession=Read-SmokeSnapshot $sessionPath -Hash
    Open-Dialog '^o'; Submit-FolderPath $root
    Wait-ImageCondition {
        $h=[NativeSmoke]::Dialog($process.Id)
        if ($h -eq [IntPtr]::Zero) { return $false }
        $label=[Text.StringBuilder]::new(64)
        [void][NativeSmoke]::GetWindowText($h,$label,64)
        return $label.ToString() -ceq 'Warning'
    } 'Missing modal warning for rejected vault'
    $warning=[Windows.Automation.AutomationElement]::FromHandle((Wait-Dialog))
    $labels=($warning.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }) -join ' '
    if (!$labels.Contains('Cannot open the selected vault') -or !$labels.Contains("Choose a vault separate from nxmd's portable data directory")) {
        throw "Missing vault containment explanation: $labels"
    }
    # TaskDialog places its OK button inside a child container. Dismiss the
    # focused default button as a user would after verifying both labels.
    Wait-SmokeForeground ([IntPtr]$warning.Current.NativeWindowHandle)
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    Wait-DialogClosed
    if (!$acceptedSession -or (Read-SmokeSnapshot $sessionPath -Hash) -cne $acceptedSession) { throw 'Rejected vault changed the persisted workspace' }
    $labels | Set-Content (Join-Path $resultDir 'vault-restriction.txt')
    Open-Dialog '^n'; Cancel-Dialog
    [void][NativeSmoke]::SetForegroundWindow($mainWindow)
    [NativeSmoke]::Click($mainWindow,196,84)
    $dialog=Wait-Dialog
    [void][NativeSmoke]::SetForegroundWindow($dialog)
    Start-Sleep -Milliseconds 300
    Select-Path (Join-Path $vault 'Created.md')
    Wait-SavedText (Join-Path $vault 'Created.md') '' 'New note dialog did not create an empty file'
    # Edit and select Markdown, then verify undo/redo retain source bytes.
    $created=Join-Path $vault 'Created.md'
    $original='First **bold** note'
    [System.Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    [System.Windows.Forms.SendKeys]::SendWait($original)
    Assert-EditorText $original
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $created $original 'Markdown typing/save failed'
    [System.Windows.Forms.Clipboard]::SetText('Replacement')
    [System.Windows.Forms.SendKeys]::SendWait('^a')
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    Wait-SavedText $created 'Replacement' 'Paste before undo'
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    Assert-EditorText $original
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $created $original 'Selection undo failed'
    [System.Windows.Forms.SendKeys]::SendWait('^+z')
    Assert-EditorText 'Replacement'
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $created 'Replacement' 'Selection redo failed'
    # New folder toolbar button.
    [NativeSmoke]::Click($mainWindow,226,84)
    $dialog=Wait-Dialog; [void][NativeSmoke]::SetForegroundWindow($dialog); Cancel-Dialog
    # Context menus target Smoke.md (second row), even while Created.md is active.
    foreach ($action in @(0,1,2)) {
        [NativeSmoke]::Click($mainWindow,370,22)
        [NativeSmoke]::RightClick($mainWindow,80,149)
        Start-Sleep -Milliseconds 200
        [NativeSmoke]::Click($mainWindow,120,(202+32*$action))
        $dialog=Wait-Dialog; [void][NativeSmoke]::SetForegroundWindow($dialog)
        if ($action -eq 1) {
            # Verify the operation's actual payload, independently of session state.
            Start-Sleep -Milliseconds 300
            $copy=Join-Path $vault 'Z-copy.md'
            Select-Path $copy
            if ([IO.File]::ReadAllText($copy) -cne $text) { throw 'Save as copy used the wrong document contents' }
            if ([IO.File]::ReadAllText($created) -cne 'Replacement') { throw 'Context copy modified the unrelated active note' }
            [System.Windows.Forms.SendKeys]::SendWait('^w')
            Start-Sleep -Milliseconds 300
        } else {
            Cancel-Dialog
        }
        $sessionState=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
        if ($sessionState.tabs[$sessionState.active] -ne 'Smoke.md') {
            $sessionState | ConvertTo-Json | Set-Content (Join-Path $resultDir 'context-session.json')
            throw "Context action $action did not persist Smoke.md as active; session contains '$($sessionState.tabs[$sessionState.active])'"
        }
    }
    # Close inactive Created.md by its close icon: Smoke.md must stay active.
    [NativeSmoke]::Click($mainWindow,464,22)
    Start-Sleep -Milliseconds 300
    $sessionState=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
    if ($sessionState.tabs.Count -ne 1 -or $sessionState.tabs[0] -ne 'Smoke.md') { throw 'Inactive tab close changed the wrong tab' }
    # Open Created.md, edit, then introduce a conflicting external write.
    [NativeSmoke]::Click($mainWindow,100,119)
    [System.Windows.Forms.SendKeys]::SendWait('^{END}')
    [System.Windows.Forms.SendKeys]::SendWait('x')
    [IO.File]::WriteAllText($created,'External version',[Text.UTF8Encoding]::new($false))
    [System.Windows.Forms.SendKeys]::SendWait('^w')
    Start-Sleep -Milliseconds 300
    $sessionState=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
    if ($sessionState.tabs.Count -ne 2 -or [IO.File]::ReadAllText($created) -ne 'External version') { throw 'Failed-save close protection was bypassed' }
    # Restore the known baseline, then explicitly save and close this test document.
    [IO.File]::WriteAllText($created,'Replacement',[Text.UTF8Encoding]::new($false))
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    [NativeSmoke]::MiddleClick($mainWindow,550,22)
    Start-Sleep -Milliseconds 300
    $sessionState=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json
    if ($sessionState.tabs.Count -ne 1 -or $sessionState.tabs[0] -ne 'Smoke.md') { throw 'Middle-click tab close failed' }
    # Load a long mixed-Markdown note, move the caret and round-trip an edit/undo.
    $mixed = "# A quieter workspace`n`nA place to collect the things worth noticing. Just your words, with room to breathe.`n`n## Notes from the studio`n`nThe best ideas arrive between tasks. **Make a little space for them.**`n`n> Simplicity is the result of careful choices.`n`n- [x] Gather the research`n- [ ] Make time for the first draft`n- [ ] Read it aloud`n`n"
    $mixed += ('## Working notes' + "`n`n" + 'A paragraph with **bold**, *italic*, ~~strike~~, `inline code` and [a local link](Smoke.md).' + "`n`n" + "1. First thought`n2. Another thought`n`n" + '```rust' + "`nfn main() {}`n" + '```' + "`n`n" + "| Detail | Direction |`n| --- | --- |`n| Focus | Keep it simple |`n`n") * 60
    $longNote=Join-Path $vault 'Writing.md'
    [IO.File]::WriteAllText($longNote,$mixed,[Text.UTF8Encoding]::new($false))
    Open-Dialog '^o'; Select-Path $vault.FullName $true
    Open-EditorFixture 2 'Writing.md'
    [System.Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    Assert-EditorText $mixed
    [System.Windows.Forms.SendKeys]::SendWait('^{END}')
    [System.Windows.Forms.SendKeys]::SendWait('x')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $longNote ($mixed+'x') 'Long Markdown caret edit changed unrelated source'
    [System.Windows.Forms.SendKeys]::SendWait('^z')
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    [System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
    Wait-SavedText $longNote $mixed 'Long Markdown undo did not preserve source'
    . "$PSScriptRoot/windows-images-smoke.ps1"
    . "$PSScriptRoot/windows-editor-smoke.ps1"
    . "$PSScriptRoot/windows-selection-smoke.ps1"
    . "$PSScriptRoot/windows-gesture-smoke.ps1"
    # Save a screenshot of the actual native UI for visual review.
    $bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap=[System.Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $graphics=[System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)
    $bitmap.Save((Join-Path $resultDir.FullName 'ui.png')); $graphics.Dispose(); $bitmap.Dispose()
    if ((Get-FileHash $note -Algorithm SHA256).Hash -ne $before) { throw 'Dialog operations changed the existing note' }
    # Confirm completion callbacks ran, not merely that Windows closed the dialogs.
    $diagnostics=Get-ChildItem $logDir -Filter '*.log' | Get-Content | Out-String
    foreach ($operation in @('open-vault','Note','Folder','Copy','Move','trash')) {
        if (!$diagnostics.Contains("dialog $operation completed")) { throw "Missing dialog completion: $operation" }
    }
    if (!$process.CloseMainWindow()) { throw 'Native window did not accept a close request' }
    if (!$process.WaitForExit(15000)) { throw 'Native application did not exit after window close' }
    if ($process.ExitCode -ne 0) { throw "Native application exited with code $($process.ExitCode)" }
    if ((Get-FileHash $note -Algorithm SHA256).Hash -ne $before) { throw 'Closing an unedited note changed its bytes' }
    $probe=Start-Process -FilePath $exe -ArgumentList '--test-panic-log' -PassThru
    if (!$probe.WaitForExit(15000)) { Stop-Process -Id $probe.Id -Force; throw 'Panic logging probe hung' }
    if ($probe.ExitCode -eq 0) { throw 'Panic probe unexpectedly succeeded' }
    $panicLogs=Get-ChildItem $logDir -Filter '*.log' | Get-Content | Out-String
    if (!$panicLogs.Contains('nxmd diagnostic self-test') -or !$panicLogs.Contains('PANIC:')) { throw 'Persistent panic log was not written' }
    & { . "$PSScriptRoot/windows-log-smoke.ps1" }
    . "$PSScriptRoot/windows-recovery-smoke.ps1"
    'PASS: targeted context menus and accepted copy payload, mouse/middle tab close, selection undo/redo, long Markdown edit/undo and failed-save protection; native dialogs opened/cancelled; Open vault, New note and Save as copy accepted; all six dialog callbacks completed; note preserved; clean shutdown; persistent panic log verified.'  | Tee-Object (Join-Path $resultDir 'result.txt')
} catch {
    if ($process -and !$process.HasExited) {
        $h=[NativeSmoke]::Dialog($process.Id)
        if ($h -ne [IntPtr]::Zero) {
            $element=[System.Windows.Automation.AutomationElement]::FromHandle($h)
            $element.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object { "$($_.Current.ControlType.ProgrammaticName) id=$($_.Current.AutomationId) name=$($_.Current.Name)" } | Set-Content (Join-Path $resultDir 'dialog-controls.txt')
        }
        $bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap=[System.Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
        $graphics=[System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)
        $bitmap.Save((Join-Path $resultDir.FullName 'failure.png'))
        $graphics.Dispose(); $bitmap.Dispose()
    }
    "FAIL: $($_.Exception.Message)" | Tee-Object (Join-Path $resultDir 'result.txt')
    throw
} finally {
    $env:NXMD_DIAGNOSTICS=$previousDiagnostics
    $env:LOCALAPPDATA = $originalLocalAppData
    if ($process -and !$process.HasExited) {
        Stop-Process -Id $process.Id -Force
        if (!$process.WaitForExit(15000)) { throw 'Disposable editor still owns its executable during cleanup' }
    }
    if (Test-Path $logDir) { Copy-Item $logDir (Join-Path $resultDir 'logs') -Recurse -Force }
    Remove-Item -Recurse -Force $root
}
