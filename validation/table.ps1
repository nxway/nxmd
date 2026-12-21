param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [ValidateSet("LF","CRLF")][string]$SelectionEnding,
    [switch]$SpaceControl,
    [switch]$TypedBreak,
    [switch]$LocalLinks,
    [ValidateSet("wiki","markdown")][string]$LocalFragment,
    [switch]$ImeProbe,
    [ValidateSet("table","marker")][string]$FindReveal,
    [ValidateSet(10,100,1024,4096)][int]$FindKiB,
    [ValidateSet(250,1000,10000)][int]$QuickOpenFiles,
    [ValidateSet(250,1000,10000)][int]$VaultSearchFiles,
    [ValidateSet("exercise","oversized","span-control","span","rtl","desktop","desktop-overflow")][string]$TableFixture,
    [ValidateSet("paired","serial","keyboard")][string]$VaultActivation,
    [switch]$WrappedMarkdown,
    [string]$ResultDirectory = "smoke-results"
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../scripts/windows-portable-copy.ps1"
$sourceExe = (Resolve-Path $Executable).Path
$resultDir = New-Item -ItemType Directory -Force $ResultDirectory
$root = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString('N'))
$vault = New-Item -ItemType Directory -Path (Join-Path $root 'vault') -Force
$installation = Join-Path $root 'portable 東京'
$exe = Copy-PortableExecutable $sourceExe $installation
$pin=Get-Content validation/pin.json -Raw | ConvertFrom-Json
if ((Get-FileHash $exe).Hash -ne $pin.exe) {throw 'Isolated image does not match package'}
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
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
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
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    do {
        Start-Sleep -Milliseconds 500
        $process.Refresh()
        if ($process.HasExited) { throw "Native app exited before opening a window; exit code $($process.ExitCode)" }
    } until ($process.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
    if ($process.MainWindowHandle -eq 0) { throw 'No native top-level window appeared within 45 seconds' }
    if ($process.MainWindowTitle -cne 'NXMD') { throw "Unexpected window title: $($process.MainWindowTitle)" }
    Start-Sleep -Seconds 3
    $process.Refresh()
    if ($process.HasExited) { throw 'Native application terminated during startup smoke test' }
    if (!$process.Responding) { throw 'Native window is not responding to Windows messages' }
    if ((Get-FileHash $note -Algorithm SHA256).Hash -ne $before) { throw 'Opening a note changed its bytes' }
    $mainWindow=$process.MainWindowHandle
    if ($process.MainModule.FileName -ine $exe -or (Get-FileHash $process.MainModule.FileName).Hash -ne $pin.exe) {throw 'Wrong running image'}
$editorVault=New-Item -ItemType Directory -Force (Join-Path $root 'editor-vault')
$preview="Start **bold**normal and ***both***.`n`n7. First item`n8. Second item`n   4. Nested item`n   5. Another nested item`n9. Third item`n`n**bold with *nested italic* inside**`n*italic with **bold** inside*`n~~strikethrough~~ and ``**literal**```n`n> Quote`n`n- [x] Done`n- [ ] Pending`n`nEnd."
$table='| Name | Details | Right |' + "`n" + '| :--- | :---: | ---: |' + "`n" + '| **Bold** | A longer sentence with ordinary words that should wrap naturally when the window is narrow. | Café |' + "`n" + '| *Italic* | [Link](https://example.com) and `code` | 日本語 🙂 |' + "`n" + '| Escaped \| pipe | Привет | Last |' + "`n`nEnd."
$preserved="---`r`ntitle: 'Keep  spaces'`r`nunknown: [a, b]`r`n---`r`n`r`n07) Original  `r`n9) Ordinal`r`n`r`n" + $table.Replace("`n","`r`n") + "`r`n![[missing.png|80]]`r`n[^unsupported]: untouched`r`n"
$previewPath=Join-Path $editorVault '01 Preview.md'
$tablePath=Join-Path $editorVault '02 Table.md'
$preservedPath=Join-Path $editorVault '04 Preserved.md'
[IO.File]::WriteAllText($previewPath,$preview,[Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText($tablePath,$table,[Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText((Join-Path $editorVault '03 Other.md'),'Other tab',[Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText($preservedPath,$preserved,[Text.UTF8Encoding]::new($true))
$wrappedList='7. '+('A long list item with ordinary words and **formatting** to exercise wrapped navigation. '*10)+"`n8. Second item`n`nAfter."
$wrappedListPath=Join-Path $editorVault '05 Wrapped.md'
[IO.File]::WriteAllText($wrappedListPath,$wrappedList,[Text.UTF8Encoding]::new($false))
$mixedEnds = "one`r`ntwo`n" + 'a$x$b'
$mixedPath = Join-Path $editorVault '06 Mixed.md'
[IO.File]::WriteAllText($mixedPath,$mixedEnds,[Text.UTF8Encoding]::new($false))
$preservedHash=(Get-FileHash $preservedPath).Hash
function Check-EditorSource([string]$Expected,[string]$Path,[string]$Message) {
    [System.Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
    Assert-EditorText $Expected
    [System.Windows.Forms.SendKeys]::SendWait('^s')
    Wait-SavedText $Path $Expected $Message
}
Open-Dialog '^o'; Select-Path $editorVault.FullName $true
Open-EditorFixture 1 '02 Table.md'
Check-EditorSource $table $tablePath 'Table copy/save must preserve pipes and markers'
[System.Windows.Forms.SendKeys]::SendWait('^{HOME}{DOWN}{RIGHT 2}X')
$tableEdit=$table.Replace('**Bold**','**XBold**')
Check-EditorSource $tableEdit $tablePath 'Table caret mapping inserted in the wrong cell/source position'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Check-EditorSource $table $tablePath 'Table edit undo changed unrelated source'
# A byte column of two in Latin text would land inside the first Japanese
# character without UTF-8 clamping when moving to the next row.
[System.Windows.Forms.SendKeys]::SendWait('^{HOME}{DOWN}{TAB}{TAB}{RIGHT 2}{DOWN}Q')
Check-EditorSource ($table.Replace('日本語 🙂','Q日本語 🙂')) $tablePath 'Cross-cell vertical movement split Unicode'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Check-EditorSource $table $tablePath 'Unicode table navigation edit undo'
# Tab is cell navigation. Repeated vertical movement must not split Unicode.
[System.Windows.Forms.SendKeys]::SendWait('^{HOME}{DOWN}{TAB}{TAB}{DOWN}{LEFT}{UP}{DOWN}')
Check-EditorSource $table $tablePath 'Table navigation changed source or failed on Unicode'
[System.Windows.Forms.SendKeys]::SendWait('^{HOME}')
$shot=Capture-Images 'editor-table-wide.png';$shot.Dispose()
# Hover the first body row in the established wide fixture. Locate the painted
# Graphite red vertical +/- control rather than clicking before its hitbox is published.
$origin = [NativeSmoke]::ScreenPoint($mainWindow,0,0)
$hover = [NativeSmoke]::ScreenPoint($mainWindow,380,209)
[System.Windows.Forms.Cursor]::Position = [Drawing.Point]::new($hover[0],$hover[1])
$deletePoint = [int[]]@(0,0)
Wait-ImageCondition {
    $frame = Capture-Images ''
    try {
        $accent = [Drawing.Color]::FromArgb(255,192,47,54).ToArgb()
        for ($y=$hover[1]-28; $y -lt $hover[1]+30; $y+=2) {
            for ($x=$origin[0]+278; $x -lt $hover[0]; $x+=2) {
                # A 7 px wide vertical stroke, 25 px tall, identifies the pill.
                if ($frame.GetPixel($x,$y).ToArgb() -eq $accent -and
                    $frame.GetPixel($x+6,$y).ToArgb() -eq $accent -and
                    $frame.GetPixel($x,$y+24).ToArgb() -eq $accent -and
                    $frame.GetPixel($x+6,$y+24).ToArgb() -eq $accent) {
                    $deletePoint[0]=$x+3-$origin[0]; $deletePoint[1]=$y+24-$origin[1]
                    return $true
                }
            }
        }
        return $false
    } finally { $frame.Dispose() }
} 'First body row did not expose its delete handle'
[NativeSmoke]::Click($mainWindow,$deletePoint[0],$deletePoint[1])
$tableWithoutRow = (($table -split "`n" | Where-Object { !$_.StartsWith('| **Bold**') }) -join "`n")
Wait-SavedText $tablePath $tableWithoutRow 'Delete Row autosaved the exact remaining Markdown'
[System.Windows.Forms.SendKeys]::SendWait('^z')
Wait-SavedText $tablePath $table 'Undo restored the deleted row'
[System.Windows.Forms.SendKeys]::SendWait('^+z')
Wait-SavedText $tablePath $tableWithoutRow 'Redo removed just the same row'
[System.Windows.Forms.SendKeys]::SendWait('^w')
Wait-ImageCondition { (Active-ImagePath) -ne '02 Table.md' } 'Edited table did not close'
Open-EditorFixture 1 '02 Table.md'
[System.Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
Assert-EditorText $tableWithoutRow
# Restore the disposable fixture for the following narrow-layout scenarios.

$expected=[Text.UTF8Encoding]::new($false).GetBytes($table)
$started=[Diagnostics.Stopwatch]::StartNew()
$events=[Collections.Generic.List[object]]::new()
function Checkpoint($step) {
    $events.Add([ordered]@{step=$step;time=[datetime]::UtcNow.ToString('o');ms=$started.Elapsed.TotalMilliseconds
        sequence=[NativeSmoke]::GetClipboardSequenceNumber(); lock=[string][NativeSmoke]::GetOpenClipboardWindow()
        foreground=[string][NativeSmoke]::GetForegroundWindow();window=[string]$mainWindow})
}
try {
    Checkpoint 'shortened table copied'
    [System.Windows.Forms.Clipboard]::SetText($table)
    # Verify the full payload before dispatch. No further read until saved bytes are observed.
    if ([System.Windows.Forms.Clipboard]::GetText() -cne $table) {throw 'Expected clipboard payload unavailable'}
    $sequence=[NativeSmoke]::GetClipboardSequenceNumber()
    Checkpoint 'payload verified'
[System.Windows.Forms.SendKeys]::SendWait('^a')
[System.Windows.Forms.SendKeys]::SendWait('^v')
    Checkpoint 'single paste dispatched'
    Wait-SavedText $tablePath $table 'Table fixture restored after reopen check'
    Checkpoint 'verified autosave'
    if ($sequence -ne [NativeSmoke]::GetClipboardSequenceNumber()) {throw 'Clipboard changed across paste'}
    $actual=[IO.File]::ReadAllBytes($tablePath)
    if([Convert]::ToHexString($actual) -cne [Convert]::ToHexString($expected)){throw 'Exact UTF-8 bytes differ'}
    (Capture-Images 'restored.png').Dispose()
    if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000) -or $process.ExitCode -ne 0){throw 'Exit failure'}
    if (Get-ChildItem "$logDir/*.log" | Select-String 'Failed to open clipboard'){throw 'Clipboard access error'}
} finally {
    Checkpoint 'finish'
    $events | ConvertTo-Json | Set-Content "$resultDir/events.json"
    Copy-Item $tablePath "$resultDir/final.md"
    [IO.File]::WriteAllBytes("$resultDir/expected.md",$expected)
}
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
