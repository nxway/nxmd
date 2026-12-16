param([ValidateSet('large','small','shell')][string]$Mode='large')
# Disposable Windows runner only. Preserve the existing F4 15 second oracles.
$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Only disposable Windows'}
. "$PSScriptRoot/../../scripts/audit/f4-lab.ps1"
. "$PSScriptRoot/../../scripts/audit/f4-interaction.ps1"
Add-Type -Path "$PSScriptRoot/Clocks.cs"
$env:NXMD_DIAGNOSTICS='verbose'
function Frame([string]$name) {
    $bounds=[Windows.Forms.Screen]::PrimaryScreen.Bounds
    $b=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $g=[Drawing.Graphics]::FromImage($b)
    try{
       $g.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$bounds.Size)
       $b.Save("$results/$name.png",[Drawing.Imaging.ImageFormat]::Png)
    }finally{$g.Dispose();$b.Dispose()}
}
function Log-Text {
    if(!$script:trace){
        $script:trace=(Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log").FullName
    }
    if($trace){return (Read-SmokeSnapshot $trace)}
    return ''
}
function Touch-Row([int]$index,[int]$rows,[string]$state='true'){
    $prior=[regex]::Matches((Log-Text),'explorer toggle:').Count
    $clockToggle=[Diagnostics.Stopwatch]::StartNew()
    [NativeSmoke]::Click($app.MainWindowHandle,100,(119+30*$index))
    $sent=$clockToggle.Elapsed.TotalMilliseconds
    do{
        $lines=[regex]::Matches((Log-Text),'explorer toggle: [^\r\n]+')
        if($lines.Count -gt $prior){break}
        Start-Sleep -Milliseconds 4
    }while($clockToggle.ElapsedMilliseconds -lt 15000)
    $elapsed=$clockToggle.Elapsed.TotalMilliseconds
    $line=$lines[$prior].Value
    Event 'toggle' @{pid=$app.Id;line=$line;row=$index;sent_ms=$sent;observed_ms=$elapsed}
    if($lines.Count -ne ($prior+1) -or $line -notmatch "rows=$rows elapsed_us=\d+" -or ($state -and $line -notmatch "ready=$state\b")){throw "wrong toggle at row $index expected $rows $state, got $line"}
}
function Fresh-Tree($dir){
    New-Item -ItemType Directory -Force "$dir/Parent/Child"|Out-Null
    [IO.File]::WriteAllText("$dir/Parent/Child/hidden.md", "Ω $dir")
    [IO.File]::WriteAllText("$dir/Probe.md", "top $dir")
}
function Check-Bytes {
    foreach($dir in @($va,$vb)){
        foreach($sample in @(@{file="$dir/Parent/Child/hidden.md";body="Ω $dir"},@{file="$dir/Probe.md";body="top $dir"})){
            $expected=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($sample.body)))
            if((Get-FileHash $sample.file).Hash -cne $expected){throw 'source bytes'}
            Event 'exact' @{file=$sample.file;sha256=$expected}
        }
        if([IO.File]::ReadAllText("$dir/Parent/Child/hidden.md") -cne "Ω $dir" -or [IO.File]::ReadAllText("$dir/Probe.md") -cne "top $dir"){throw 'note change'}
    }
    $records=@(Get-ChildItem "$profile/recovery-v1" -File -Recurse)
    if($records.Count){throw 'unexpected recovery or lease record'}
    Event 'intact' @{hiddenA=(Get-FileHash "$va/Parent/Child/hidden.md").Hash;hiddenB=(Get-FileHash "$vb/Parent/Child/hidden.md").Hash;recoveryFiles=$records.Count}
}

function Ink([int]$row, [int]$from, [int]$width){
    $point=[NativeSmoke]::ScreenPoint($h,$from,112+30*$row)
    $img=[Drawing.Bitmap]::new($width,15)
    $g=[Drawing.Graphics]::FromImage($img)
    try{
        $g.CopyFromScreen($point[0],$point[1],0,0,$img.Size)
        $n=0
        for($x=0;$x -lt $width;$x+=2){
            for($y=0;$y -lt 15;$y++){
                $v=$img.GetPixel($x,$y)
                if($v.R -gt 100 -and $v.G -gt 110 -and $v.B -gt 90){$n++}
            }
        }
        return $n
    }finally{$g.Dispose();$img.Dispose()}
}
function Expected([string]$path,[string[]]$recent,[bool]$visible){
    $state=[ordered]@{vault=$path;recent=@($recent);tabs=@();active=0;sidebar_width=256.0;sidebar_visible=$visible}
    if($variant -eq 'E'){
        $state.version=switch($build){'V'{4} 'C'{5} default{throw 'unknown schema'}}
        $state.window=$null;$state.carets=@()
        $folders=@()
        if($identity){$folders+=@{root=$va;identity=$identity;expanded=@('Parent','Parent\Child')}}
        $state.vault=@{current=$path;explorer=$folders}
    }
    return ($state|ConvertTo-Json -Depth 7 -Compress)
}
function Verify([string]$stage,[string]$want) {
    $observed=Read-SmokeSnapshot $session
    Event 'session' @{stage=$stage;actual=$observed;expected=$want}
    if(!$observed -or ![Text.Json.Nodes.JsonNode]::DeepEquals([Text.Json.Nodes.JsonNode]::Parse($want),[Text.Json.Nodes.JsonNode]::Parse($observed))){throw "Wrong full session $stage"}
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class B13Native {
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [StructLayout(LayoutKind.Sequential)] struct Info { public int size,flags; public IntPtr active,focus,capture,menu,move,caret;public int l,t,r,b; }
 [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid,ref Info info);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint msg,IntPtr n,StringBuilder text,uint flags,uint ms,out IntPtr count);
 public static string FocusText(IntPtr dialog){
  uint p;var i=new Info();i.size=Marshal.SizeOf(i);if(!GetGUIThreadInfo(GetWindowThreadProcessId(dialog,out p),ref i)||i.focus==IntPtr.Zero)return "";
  var text=new StringBuilder(2048);IntPtr copied;SendMessageTimeout(i.focus,13,(IntPtr)text.Capacity,text,2,200,out copied);return text.ToString();
 }
 [StructLayout(LayoutKind.Sequential)] struct RECT {public int left,top,right,bottom;}
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,int which);
 [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(long pt);
 // Hosted 96 DPI picker, Folder edit centred just above Open vault.
 // Qualify the hit inside the dialog and require a second independent readback.
 public static void Folder(IntPtr dialog, IntPtr button) {
   RECT r;
   if(GetForegroundWindow()!=dialog || !GetWindowRect(button,out r))throw new InvalidOperationException("picker focus");
   int x=r.left+16,y=r.top-16;
   if(GetAncestor(WindowFromPoint(((long)y<<32)|(uint)x),2)!=dialog || !SetCursorPos(x,y))throw new InvalidOperationException("Folder hit");
   mouse_event(2,0,0,0,UIntPtr.Zero);
   mouse_event(4,0,0,0,UIntPtr.Zero);
 }

 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr hProcess, uint uiFlags);
}
'@
function Sample-B([int]$cycle,[int]$epoch,[int]$idle){
    if($build -ne 'M'){
        Wait-Until { [regex]::Matches((Log-Text),'catalog \d+ retired').Count -eq ($epoch-1) } 'all previous catalog jobs retired'
    }
    Start-Sleep -Milliseconds $idle
    $app.Refresh()
    $log=Log-Text
    $live=[regex]::Matches($log,'catalog \d+ initial').Count - [regex]::Matches($log,'catalog \d+ retired').Count
    $jobs=if($build -ne 'M'){$live}else{$null}
    $sample.Mark("settled-$cycle")
    Event 'settled' @{cycle=$cycle;epoch=$epoch;idle_ms=$idle;handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;user=[B13Native]::GetGuiResources($app.Handle,1);gdi=[B13Native]::GetGuiResources($app.Handle,0);jobs=$jobs}
    & "$PSScriptRoot/../../scripts/audit/lc02-correction/census.exe" $app.Id names-and-stacks | Set-Content "$results/objects-$cycle.txt"
    if($LASTEXITCODE -or !(Select-String -Quiet -Pattern '^OBJECT ' -Path "$results/objects-$cycle.txt")){throw 'census'}
    $sample.Mark("census-$cycle")
    $app.Threads | Select-Object Id,ThreadState,StartTime | Export-Csv "$results/threads-$cycle.csv" -NoTypeInformation
    if($build -ne 'M' -and ($live -ne 1 -or $log -notmatch "catalog $epoch ready")){throw 'retirement count'}
}
function Observe([string]$label,[string]$path,[string[]]$recent,[string]$suffix=''){
    $watch=[SwitchClock]::new($h,$session,"$results/$label$suffix.csv")
    try{
        $target=Expected $path $recent $true
        $hidden=Expected $path $recent $false
        $before=[regex]::Matches((Log-Text),'dialog open-vault completed').Count
        $epoch=$before+2
        $op=$label+$suffix
        $sample.Mark($op+'-before')
        $watch.Mark('ctrl-o')
        Key '^o'
        Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'folder picker'
        $dlg=[NativeSmoke]::Dialog($app.Id)
        [void][NativeSmoke]::SetForegroundWindow($dlg)
        Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
        $sample.Mark($op+'-opened')
        Key '^l'
        [Windows.Forms.Clipboard]::SetText($path);Key '^v';Key '{ENTER}'
        Start-Sleep -Milliseconds 800
        [Windows.Forms.Clipboard]::SetText('sentinel')
        Key '^l';Key '^a';Key '^c'
        Wait-Until {Test-ClipboardText $path} 'folder readback'
        Event 'requested-and-selected' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
        $btn=[NativeSmoke]::GetDlgItem($dlg,1)
        $text=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$text,256)
        if($text.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
        [B13Native]::Folder($dlg,$btn)
        [Windows.Forms.Clipboard]::SetText($path)
        Key '^a';Key '^v'
        Wait-Until {[B13Native]::FocusText($dlg) -ceq $path} 'Folder edit value'
        [Windows.Forms.Clipboard]::SetText('sentinel-folder')
        Key '^a';Key '^c'
        Wait-Until {Test-ClipboardText $path} 'absolute Folder field readback'
        Event 'folder' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
        $sample.Mark($op+'-navigated')
        if($watch.Count){throw 'unexpected prior session mutation'}
        $elapsed=[Diagnostics.Stopwatch]::StartNew()
        $watch.Mark('accept')
        if(![F4Window]::PostMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'confirmation failed'}
        Wait-Until {[regex]::Matches((Log-Text),'dialog open-vault completed').Count -eq ($before+1) -and [F4Window]::GetForegroundWindow() -eq $h -and [NativeSmoke]::IsWindowEnabled($h)} 'callback and foreground'
        $watch.Mark('callback-seen')
        $sample.Mark($op+'-callback-seen')
        if($label -eq 'to-large'){
            Wait-Until {$watch.Count -ge 1} 'published large'
            Verify "to-large$suffix" $target
            $watch.Mark('payload')
            Wait-Until {(Ink 2 54 68) -ge 9} 'Probe row A'
            $watch.Mark('large-first-tree')
            $sample.Mark($op+'-partial')
            if($variant -eq 'E'){Wait-Until {(Log-Text) -match "VaultId\($epoch\).*ready=false"} 'first A snapshot after B'}
            if($elapsed.ElapsedMilliseconds -gt 15000){throw 'switch watchdog'}
            return
        }
        Start-Sleep -Milliseconds 90
        $watch.SendShortcut()
        Wait-Until {$watch.Count -ge 2} 'switch and keyboard session publications'
        if($elapsed.ElapsedMilliseconds -gt 15000){throw 'switch watchdog'}
        Verify "$label$suffix-hidden" $hidden
        $watch.Mark('hidden-verified')
        $sample.Mark($op+'-hidden')
        Wait-Until {(Ink 0 56 50) -lt 5} 'sidebar hidden paint'
        $watch.Mark('hidden')
        Frame "$label$suffix-hidden"
        Start-Sleep -Milliseconds 300
        $watch.SendShortcut()
        Wait-Until {$watch.Count -ge 3} 'idle keyboard publication'
        Verify "$label$suffix-shown" $target
        Wait-Until {(Ink 0 56 50) -ge 9 -and (Ink 2 54 68) -lt 5} 'B has only two visible root rows'
        $watch.Mark('visible')
        Frame "$label$suffix-shown"
        if($watch.Count -ne 3){throw "unexpected publication count $($watch.Count)"}
        if($label -eq 'pending' -and (Log-Text) -match "(?s)VaultId\($epoch\).*VaultId\($($epoch-1)\)"){throw 'stale epoch'}
        if($variant -eq 'E'){Wait-Until {(Log-Text) -match "VaultId\($epoch\).*ready=true unreadable=0 rows=2 expanded=0"} 'small catalog ready'}
        if($label -eq 'pending' -and (Log-Text) -match '(?s)VaultId\(4\).*VaultId\(3\)'){throw 'stale catalog'}
        $sample.Mark($op+'-visible')
        Event 'confirmed' @{stage=$label;ms=$elapsed.Elapsed.TotalMilliseconds;pid=$app.Id}
    }finally{$watch.Dispose()}
}
function Check-Bulk {
    $n=0
    foreach($entry in [IO.DirectoryInfo]::new($bulk).EnumerateFiles()){
        if($entry.Length -ne 0 -or $entry.Name -cnotmatch '^n(0|[1-9][0-9]*)\.md$' -or [int]$Matches[1] -ge 86000){throw "bulk contents changed $($entry.Name)"}
        $n++
    }
    if($n -ne 86000){throw "bulk inventory $n"}
    Event 'bulk' $n
}
$observer=(Get-Content "$PSScriptRoot/../Resource.cs" -Raw).Replace('DLLPATH',(Resolve-Path './gdi.dll').Path)
Add-Type -TypeDefinition $observer
$sample=$null
if($Mode -ne 'large'){
    . "$PSScriptRoot/../isolate.ps1"
    return
}
$va=Join-Path $root 'A'
$vb=Join-Path $root 'B'
$baseResults=$results
Event 'host' @{
    os=(Get-CimInstance Win32_OperatingSystem|Select-Object Caption, Version, BuildNumber)
    cpu=(Get-CimInstance Win32_Processor|Select-Object Name, NumberOfLogicalProcessors)
    locale=[System.Globalization.CultureInfo]::CurrentCulture.Name
    dpi=[Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString()
}
$disk=Get-Volume -DriveLetter $root.Substring(0,1)
if($disk.FileSystem -ne 'NTFS'){throw 'NTFS required'}
Event 'volume' ($disk | Select-Object DriveLetter,FileSystem,DriveType)
Guard
Fresh-Tree $va
Fresh-Tree $vb
$bulk=(mkdir "$va/Z").FullName
for($i=0;$i -lt 86000;$i++){[IO.File]::WriteAllText("$bulk/n$i.md",'')}
Check-Bulk
$failures=@()
$group=Get-Content 'probes.json' -Raw | ConvertFrom-Json
foreach($role in $group.order){
    $variant='E'
    $build=$role.Split('-')[1]
    $diag=$false
    $results=(mkdir "$baseResults/$role").FullName
    Guard
    $appDir=(mkdir "$root/$role").FullName
    $expected=$group.$build
    $expectedHash=$expected.exe
    $file="$build/nxmd.exe"
    $exe=(Copy-Item $file "$appDir/nxmd.exe" -PassThru).FullName
    $profile=Join-Path $appDir 'data/profile'
    $session=Join-Path $profile 'session.json'
    $env:LOCALAPPDATA=(mkdir "$appDir/isolated-local").FullName
    if((Get-FileHash $exe).Hash -ne $expectedHash -or (Test-Path $session)){throw 'wrong executable or reused session'}
    $trace=$null;$identity=$null;$app=$null
    try{
        $app=Start-Process $exe -ArgumentList $va -WorkingDirectory $root -PassThru
        Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'main window'
        $h=$app.MainWindowHandle
        [void][F4Window]::SetForegroundWindow($h)
        Wait-Until {[F4Window]::GetForegroundWindow() -eq $h} 'foreground'
        Event 'started' @{pid=$app.Id;hwnd=$h.ToInt64();role=$role;exe=$expectedHash;version=$variant;instrumented=$diag;driver=$env:GITHUB_SHA}
        # The previous bright-pixel test fired before Explorer epoch 1 was
        # published. Require both the light labels and empty adjacent row.
        if($variant -eq 'E'){Wait-Until {(Log-Text) -match 'Explorer catalog epoch=VaultId\(1\).*ready=false unreadable=0 rows=3 expanded=0'} 'initial partial catalog'}
        Wait-Until {(Ink 0 56 50) -ge 9 -and (Ink 2 54 68) -ge 9 -and (Ink 3 54 68) -lt 5} 'Parent and Probe rows with blank below'
        Event 'partial' ([SwitchClock]::Now())
        Frame 'partial'
        Verify 'initial' (Expected $va @() $true)
        if($diag -and (Log-Text) -notmatch "SW $variant "){throw 'wrong diagnostic markers'}
        $early=if($variant -eq 'E'){'false'}else{''}
        Touch-Row 0 3 $early
        Wait-Until {(Ink 1 70 40) -ge 9} 'Child appeared after catalog'
        Event 'first-child' ([SwitchClock]::Now())
        $late=if($variant -eq 'E'){'true'}else{''}
        Touch-Row 1 5 $late
        if($variant -eq 'E'){
            $identity=(Current).vault.explorer[0].identity
            if($identity -cnotmatch '^[a-f0-9]{64}$'){throw 'missing identity'}
        }
        Verify 'before-switch' (Expected $va @() $true)
        $sample=[Resource]::new($app.Id,$h,"$results/res")
        $sample.Mark('before-first-dialog')
        Observe 'after-ready' $vb @($vb)
        Observe 'to-large' $va @($va,$vb)
        Observe 'pending' $vb @($vb,$va)
        Sample-B 0 4 1500
        for($i=1;$i -le $group.repeat;$i++){
            Observe 'to-large' $va @($va,$vb) "-$i"
            Observe 'pending' $vb @($vb,$va) "-$i"
            Sample-B $i (4+2*$i) 1500
        }
        Sample-B ($group.repeat+1) (4+2*$group.repeat) 6000
        $sample.Dispose();$sample=$null
        Close-App
        Verify 'exit' (Expected $vb @($vb,$va) $true)
        Check-Bytes
        Check-Bulk
        Event 'pass' $role
    }catch{
        $failures+=$role
        Event 'failure' @{message=($_|Out-String);stack=$_.ScriptStackTrace}
        Frame 'fault'
    }finally{
        if($sample){$sample.Dispose();$sample=$null}
        if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
        if(Test-Path $session){Copy-Item $session "$results/final.json"}
        Copy-Item "$appDir/data/logs/*.log" $results -Force -ErrorAction Continue
    }
    if($failures.Count -ge 2){break}
}
if($failures.Count){throw "incomplete probes $failures"}
