# Independent Windows challenge on a disposable disk prepared by filesystems.ps1
param([Parameter(Mandatory)][string]$Package,[Parameter(Mandatory)][string]$Base,[Parameter(Mandatory)][string]$Report)
$ErrorActionPreference='Stop'
if(!$IsWindows -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
   [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Only for hosted Windows STA'}
if((Test-Path -LiteralPath $Base) -or (Test-Path -LiteralPath $Report)){throw 'Must use new disposable folders'}
. "$PSScriptRoot/desktop.ps1"
Add-Type @'
using System;
using System.IO;
using System.Text;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.ComponentModel;
public static class Challenge {
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true,ExactSpelling=true)] public static extern IntPtr LoadLibraryExW(string file, IntPtr reserved, uint flags);
    [DllImport("kernel32.dll")] public static extern bool FreeLibrary(IntPtr module);
    [DllImport("kernel32.dll",SetLastError=true,ExactSpelling=true)] static extern IntPtr FindResourceW(IntPtr m, IntPtr name, IntPtr type);
    [DllImport("kernel32.dll",SetLastError=true,ExactSpelling=true)] static extern IntPtr LoadResource(IntPtr m, IntPtr r);
    [DllImport("kernel32.dll",SetLastError=true,ExactSpelling=true)] static extern uint SizeofResource(IntPtr m, IntPtr r);
    [DllImport("kernel32.dll",SetLastError=true,ExactSpelling=true)] static extern IntPtr LockResource(IntPtr resource);
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true,ExactSpelling=true)] static extern uint GetShortPathNameW(string p, StringBuilder buffer, uint size);
    [DllImport("user32.dll",SetLastError=true,ExactSpelling=true)] public static extern IntPtr GetClassLongPtrW(IntPtr hwnd, int index);
    [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true,ExactSpelling=true)] static extern uint PrivateExtractIconsW(string file, int index, int cx, int cy, out IntPtr icon, out uint id, uint count, uint flags);
    [DllImport("user32.dll")] public static extern bool DrawIconEx(IntPtr dc,int x,int y,IntPtr icon,int w,int h,uint step,IntPtr brush,uint flags);
    [DllImport("user32.dll")] public static extern bool DestroyIcon(IntPtr icon);
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true,ExactSpelling=true)]
    static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(string path, uint access, uint share, IntPtr sec, uint creation, uint flags, IntPtr template);
    [DllImport("kernel32.dll",SetLastError=true,ExactSpelling=true)] static extern bool GetFileInformationByHandle(Microsoft.Win32.SafeHandles.SafeFileHandle file, [Out] byte[] info);
    public static string Key(string path) {
        using (var file=CreateFileW(path,128,7,IntPtr.Zero,3,0x02000000,IntPtr.Zero)) {
            var info=new byte[52];
            if(file.IsInvalid||!GetFileInformationByHandle(file,info))throw new Win32Exception();
            return string.Format("{0:x8}/{1:x8}{2:x8}/{3:x16}",BitConverter.ToUInt32(info,28),BitConverter.ToUInt32(info,44),BitConverter.ToUInt32(info,48),BitConverter.ToUInt64(info,4));
        }
    }
    static byte[] Raw(IntPtr module, int name, int type) {
        var res=FindResourceW(module,(IntPtr)name,(IntPtr)type);
        if(res==IntPtr.Zero) throw new Win32Exception();
        var data=LockResource(LoadResource(module,res));
        if(data==IntPtr.Zero) throw new Win32Exception();
        var size=checked((int)SizeofResource(module,res));
        if(size<=0||size>1024*1024)throw new Exception("Invalid icon payload length");
        byte[] raw=new byte[size]; Marshal.Copy(data,raw,0,size); return raw;
    }
    public static byte[] Frame(byte[] ico, int px) {
        int n=BitConverter.ToUInt16(ico,4);
        for(int i=0;i<n;++i) {
            var j=6+16*i;
            if((ico[j]==0?256:ico[j])!=px)continue;
            if(ico[j]!=ico[j+1])throw new Exception("Non-square icon");
            var size=BitConverter.ToInt32(ico,j+8);
            var dst=new byte[size]; Buffer.BlockCopy(ico,BitConverter.ToInt32(ico,j+12),dst,0,size);return dst;
        }
        throw new Exception("Missing frame "+px);
    }
    public static int[] Verify(string exe, string approved) {
        var ico=File.ReadAllBytes(approved);
        var module=LoadLibraryExW(exe,IntPtr.Zero,0x22);
        if(module==IntPtr.Zero)throw new Win32Exception();
        try {
            var group=Raw(module,1,14);
            int n=BitConverter.ToUInt16(group,4);
            var sizes=new List<int>();
            if(n!=BitConverter.ToUInt16(ico,4)||group.Length!=6+n*14)throw new Exception("Group size mismatch");
            for(int i=0;i<n;++i) {
                var j=6+i*14;
                int px=group[j]==0?256:group[j];
                if(group[j]!=group[j+1]||sizes.Contains(px))throw new Exception("Invalid size");
                var wanted=Frame(ico,px);
                var got=Raw(module,BitConverter.ToUInt16(group,j+12),3);
                if(wanted.Length!=got.Length)throw new Exception("Size mismatch "+px);
                for(int k=0;k<wanted.Length;++k) if(wanted[k]!=got[k])throw new Exception("Wrong icon "+px);
                sizes.Add(px);
            }
            return sizes.ToArray();
        } finally { FreeLibrary(module); }
    }
    public static IntPtr Extract(string exe,int size) {
        IntPtr icon; uint index;
        var count=PrivateExtractIconsW(exe,0,size,size,out icon,out index,1,0);
        if(count!=1||icon==IntPtr.Zero)throw new Win32Exception();
        return icon;
    }
    public static string ShortPath(string path) {
        var buffer=new StringBuilder(32768);
        var n=GetShortPathNameW(path,buffer,32768);
        return (n>0 && n<32768)?buffer.ToString():null;
    }
}
'@
$out=[IO.Directory]::CreateDirectory($Report).FullName
$Base=[IO.Directory]::CreateDirectory($Base).FullName
$scratch=[IO.Directory]::CreateDirectory((Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$case='independent'
$manifest=Get-Content -Raw -LiteralPath "$Package/package.json"|ConvertFrom-Json
$ExpectedHash=$manifest.executable_sha256
if($manifest.commit -cne ((Get-Content -LiteralPath "$Package/commit.txt" -Raw).Trim()) -or $ExpectedHash -ne (Get-FileHash "$Package/nxmd.exe").Hash){throw 'Wrong executable'}
$binary="$Package/nxmd.exe"
$icon="$PSScriptRoot/accepted.ico"
$frames=[Challenge]::Verify($binary,$icon)
foreach($px in 16,24,32,48,64,256){if($px -notin $frames){throw "Missing $px frame"}}
Write-Observation verified @{hash=$ExpectedHash;source=$manifest.commit;approvedIco=(Get-FileHash $icon).Hash;sizes=$frames;os=[Environment]::OSVersion.Version.ToString();base=$Base}
function Capture-Icon([IntPtr]$iconHandle,[string]$label,[int]$size){
    if($iconHandle -eq [IntPtr]::Zero){throw "No HICON for $label"}
    $bmp=[Drawing.Bitmap]::new($size*2,$size,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try{
        $g.Clear([Drawing.Color]::White)
        $g.FillRectangle([Drawing.Brushes]::Black,$size,0,$size,$size)
        $dc=$g.GetHdc()
        try {
            foreach($x in @(0,$size)){
                if(![Challenge]::DrawIconEx($dc,$x,0,$iconHandle,$size,$size,0,[IntPtr]::Zero,3)){throw "DrawIconEx failed $label"}
            }
        }finally{$g.ReleaseHdc($dc)}
        $g.Flush()
        $path="$out/icon-$label.png"
        $bmp.Save($path,[Drawing.Imaging.ImageFormat]::Png)
        $ink=0;$tile=0
        for($x=0;$x -lt $size;$x++){
            for($y=0;$y -lt $size;$y++){
                $c=$bmp.GetPixel($x,$y)
                if($c.R -gt $c.G+45){$ink++}
                if($c.R -lt 65 -and $c.G -lt 65 -and $c.B -lt 65){$tile++}
            }
        }
        $digest=(Get-FileHash $path).Hash
        Write-Observation rendered @{label=$label;px=$size;red=$ink;dark=$tile;sha256=$digest}
        if(!$ink -or !$tile){throw "No red ink or dark tile on light at $label"}
        return $digest
    }finally{$g.Dispose();$bmp.Dispose()}
}
$extract=@{}
foreach($px in (16,20,24,28,32,36,40,48,64,96,128,256)){
    $ico=[Challenge]::Extract($binary,$px)
    try{$extract[$px]=Capture-Icon $ico "native-$px" $px}finally{[void][Challenge]::DestroyIcon($ico)}
}
function Fingerprint([string]$txt) {
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($txt)))
}
function Start-ProcessTrial([string]$argument=''){
    if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'Installation changed'}
    $argsExec=@{FilePath=$binary;WorkingDirectory=$scratch;PassThru=$true}
    if($argument){$argsExec.ArgumentList='"'+$argument+'"'}
    $script:proc=Start-Process @argsExec
    Wait-Check 'main editor' {$proc.Refresh(); $proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -eq 'nxmd'} 25
    $script:hwnd=$proc.MainWindowHandle
    $actual=(Get-FileHash -LiteralPath $proc.MainModule.FileName).Hash
    if($proc.MainModule.FileName -ne $binary -or $actual -ne $ExpectedHash){throw 'Wrong process'}
    Write-Observation launch @{pid=$proc.Id;sha256=$actual;argument=$argument}
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Set-WindowSize
    Assert-Focus
}
function Require-Text([string]$expected){
    Send-Keys '^a'
    if(![string]::Equals((Get-Selection),$expected,[StringComparison]::Ordinal)){throw 'Wrong active text'}
    Write-Observation text @{sha=(Fingerprint $expected)}
}
function Require-Disk([string]$path,[string]$expected){
    $hash=Fingerprint $expected
    Wait-Check "file content $path" {(Read-SmokeSnapshot $path -Hash) -ceq $hash} 8
    Write-Observation bytes @{path=$path;sha=$hash}
}
function Draft-Now([string]$name,[string]$content,[string]$expected){
    $list=@(Get-ChildItem -Path "$privateProfile/recovery-v1/doc-*/draft.json" -ErrorAction SilentlyContinue)
    if($list.Count -ne 1){return $null}
    $raw=Read-SmokeSnapshot $list[0].FullName
    if(!$raw){return $null}
    $d=$raw|ConvertFrom-Json
    if((Join-Path $d.draft.vault $d.draft.note) -ine $name -or
        $d.draft.text -cne $content -or $d.draft.baseline -ine (Fingerprint $expected) -or
        $d.text_sha256 -ine (Fingerprint $content) -or $d.draft.generation -lt 1 -or
        !(Test-Path -LiteralPath (Join-Path $list[0].Directory 'lease'))){return $null}
    return $list[0].FullName
}
function Require-Conflict([string]$old,[string]$current,[string]$expected){
    Send-Keys '^{END}';Send-Keys 'x';Send-Keys '^s'
    $ed=$expected+'x'
    Require-Text $ed
    Wait-Check 'correct draft' { Draft-Now $current $ed $expected }
    Save-Frame "$case-conflict"
    Require-Disk $old $expected
    Require-Disk $current $expected
    Send-Close
    Start-Sleep -Milliseconds 800
    if($proc.HasExited){throw "Close discarded a conflict"}
    Save-Frame "$case-veto"
    $pending=Draft-Now $current $ed $expected
    if(!$pending){throw 'Close lost draft'}
    Write-Observation pending @{draft=$pending;sha=(Get-FileHash $pending).Hash}
    Require-Disk $old $expected
    Require-Disk $current $expected
    $proc.Kill()
    if(!$proc.WaitForExit(8000) -or !(Draft-Now $current $ed $expected)){throw 'Checkpoint not preserved after termination'}
    Write-Observation forced @{pid=$proc.Id;sha=(Get-FileHash $pending).Hash}
}
$env:NXMD_DIAGNOSTICS='verbose'
function Count-CatalogReceipts{
    $log=Get-ChildItem -Path "$install/data/logs/nxmd-*-$($proc.Id).log"
    if(!$log){return -1}
    $lit=Read-SmokeSnapshot $log.FullName
    if(!$lit){return -1}
    $ui=[regex]::Matches($lit,'Explorer catalog [^\r\n]*')
    if(!$ui.Count -or $ui[$ui.Count-1].Value -notmatch ' ready=true unreadable=0 rows=1 expanded=0\b'){return -1}
    # A same-name swap prompts a real worker scan but no new UI revision
    # when the visible rows did not change. Check completion separately.
    return [regex]::Matches($lit,'catalog \d+ refreshed\b').Count
}
function Replace-Note{
    $created=[IO.File]::GetCreationTimeUtc($file)
    $key=[Challenge]::Key($file)
    [IO.File]::Move($file,$shadow)
    [IO.File]::WriteAllText($file,$first)
    [IO.File]::SetCreationTimeUtc($file,$created)
    $now=[Challenge]::Key($file)
    $other=[Challenge]::Key($shadow)
    Write-Observation replaced @{old=$shadow;new=$file;beforeKey=$key;oldKey=$other;newKey=$now;birth=$created;newBirth=[IO.File]::GetCreationTimeUtc($file);recycled=($key -ceq $now)}
    if($now -ceq $other -or (Get-Item -LiteralPath $file).CreationTimeUtc -ne $created){throw 'Wrong identity setup'}
    if($case -eq 'move' -and [IO.DriveInfo]::new([IO.Path]::GetPathRoot($file)).DriveFormat -ieq 'exFAT' -and $key -cne $now){throw 'Recycled exFAT identity control did not materialize'}
    Require-Disk $shadow $first
    Require-Disk $file $first
}
$failed=@()
foreach($case in @('root','single','move','locked')){
    $proc=$null
    $install=Join-Path $scratch $case
    Copy-Item -Recurse -LiteralPath $Package -Destination $install
    if(Test-Path "$install/data"){throw 'Unexpected portable data'}
    $binary=(Get-Item "$install/nxmd.exe").FullName
    $privateProfile=[IO.Directory]::CreateDirectory("$install/data/profile").FullName
    $workspace=[IO.Directory]::CreateDirectory("$Base/$case").FullName
    $vault=[IO.Directory]::CreateDirectory("$workspace/Field recording notes").FullName
    $note=if($case -eq 'single'){'Live field recording.md'}else{'Mix.md'}
    $file=Join-Path $vault $note
    $shadow=Join-Path $workspace 'retained.md'
    $first='Archive café 東京'
    [IO.File]::WriteAllText($file,$first)
    # On the 256 MiB exFAT VHD the probe shows 96-byte short entries
    # allocated sequentially. Leave no spare 96-byte entry in that first
    # 4096 byte cluster before displacing Mix.md. Record actual reuse.
    if($case -eq 'move' -and [IO.DriveInfo]::new([IO.Path]::GetPathRoot($file)).DriveFormat -ieq 'exFAT'){
        for($index=1;$index -le 41;$index++){
            [IO.File]::WriteAllBytes((Join-Path $vault "$index.bin"),[byte[]]@())
        }
        Write-Observation seeded @{ignored=41;first=[Challenge]::Key($file);last=[Challenge]::Key((Join-Path $vault '41.bin'))}
    }
    $witness=[Challenge]::ShortPath($file)
    Write-Observation alternate @{long=$file;short=$witness;different=($file -ine $witness)}
    try {
        if($case -in 'root','move'){
            $seed=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($note)
                active=0;sidebar_width=238.0;sidebar_visible=$true;window=$null;carets=@()}
            [IO.File]::WriteAllText("$privateProfile/session.json",($seed|ConvertTo-Json -Depth 7))
            Start-ProcessTrial
            Require-Text $first
            if($case -eq 'move'){
                Wait-Check 'first catalog' { (Count-CatalogReceipts) -ge 0 }
                Send-Keys '^+e';Send-Keys '{HOME}';Send-Keys '{F2}'
                Require-Text 'Mix'
                Save-Frame 'move-eligible'
                Send-Keys '{ESC}'
                $before=Count-CatalogReceipts
                if($before -lt 0){throw 'Wrong catalog before replacement'}
                Replace-Note
                Wait-Check 'refreshed catalog' { (Count-CatalogReceipts) -gt $before }
                Write-Observation refreshed @{before=$before;completed=Count-CatalogReceipts}
                Send-Keys '^+e';Send-Keys '{HOME}';Send-Keys '{F2}'
                Save-Frame 'move-refused'
                Require-Text $first
                Require-Conflict $shadow $file $first
                Write-Observation end 'PASS'
                continue
            }
            $hicon=[Challenge]::GetClassLongPtrW($hwnd,-14)
            $actual=Capture-Icon $hicon 'gpui-class' 32
            if($actual -ne $extract[32]){throw 'Window-class HICON differs from 32 px PE raster at 96 DPI'}
            Save-Frame 'vault-original'
            $holder=[IO.Directory]::CreateDirectory((Join-Path $workspace 'holder')).FullName
            $shadow=Join-Path $holder 'retained'
            $created=[IO.Directory]::GetCreationTimeUtc($vault)
            $key=[Challenge]::Key($vault)
            try {
                [IO.Directory]::Move($vault,$shadow)
            } catch {
                $err=$_.Exception.GetBaseException().HResult -band 0xffff
                Write-Observation denied @{code=$err;cause=$_.Exception.Message}
                if($err -notin 5,32,33){throw}
                Require-Disk $file $first
                Stop-NativeApp
                [IO.Directory]::Move($vault,$shadow)
                if((Get-FileHash (Join-Path $shadow $note)).Hash -cne (Fingerprint $first)){throw 'Wrong retired note'}
                Write-Observation end 'MOVE_REFUSED_LIVE_SUCCEEDED_ON_EXIT'
                continue
            }
            $null=[IO.Directory]::CreateDirectory($vault)
            [IO.Directory]::SetCreationTimeUtc($vault,$created)
            [IO.File]::WriteAllText($file,$first)
            Write-Observation replaced @{old=$shadow;new=$vault;beforeKey=$key;oldKey=[Challenge]::Key($shadow);newKey=[Challenge]::Key($vault);birth=$created;newBirth=[IO.Directory]::GetCreationTimeUtc($vault)}
            Require-Conflict (Join-Path $shadow $note) $file $first
        }elseif($case -eq 'locked'){
            Start-ProcessTrial $file
            Require-Text $first
            $held=[IO.File]::Open($file,'Open','Read',[IO.FileShare]::ReadWrite)
            $ed=$first+'k'
            try{
                Write-Observation held @{share='ReadWrite';key=[Challenge]::Key($file)}
                Send-Keys '^{END}';Send-Keys 'k';Send-Keys '^s'
                Wait-Check 'denied save protects draft' { Draft-Now $file $ed $first }
                Require-Text $ed
                Save-Frame 'locked-held'
                Require-Disk $file $first
                $pending=Draft-Now $file $ed $first
                if(!$pending){throw 'Denied save lost draft'}
                Write-Observation deniedSave @{draft=$pending;sha=(Get-FileHash $pending).Hash}
                if(@(Get-ChildItem -LiteralPath $vault -Force).Count -ne 1){throw 'Journal retained under the controlled sharing denial, inspect log and files'}
            }finally{
                $held.Dispose()
                Write-Observation released @{file=$file}
            }
            Send-Keys '^s'
            Require-Disk $file $ed
            Require-Text $ed
            Save-Frame 'locked-released'
            Stop-NativeApp
            if(@(Get-ChildItem -Path "$privateProfile/recovery-v1/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Unretired draft after retry'}
            if(@(Get-ChildItem -LiteralPath $vault -Force).Count -ne 1){throw 'Leaked scratch files after retry'}
        }else{
            if(!$witness -or $witness -inotmatch '\.md$'){$witness=$file}
            Start-ProcessTrial $witness
            Require-Text $first
            foreach($suffix in @('b','c')){
                Send-Keys '^{END}'; Send-Keys $suffix; Send-Keys '^s'
                $first+=$suffix
                Require-Disk $file $first
                Require-Text $first
            }
            Save-Frame 'single-saved'
            Stop-NativeApp
            if(@(Get-ChildItem -Path "$privateProfile/recovery-v1/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Pending state on successful save'}
            Start-ProcessTrial $file
            Require-Text $first
            Replace-Note
            Require-Conflict $shadow $file $first
        }
        Write-Observation end 'PASS'
    }catch{
        $failed+=$case
        Write-Observation failure @{message=$_.Exception.Message;stack=$_.ScriptStackTrace}
        try{if($proc -and !$proc.HasExited){Save-Frame "$case-failed"}}catch{Write-Observation screenshotFailure $_.Exception.Message}
    }finally{
        if($proc -and !$proc.HasExited){$proc.Kill();[void]$proc.WaitForExit(8000)}
        Copy-Item -Recurse -LiteralPath "$install/data" -Destination "$out/$case-profile"
        $listing=@(Get-ChildItem -LiteralPath $workspace -Force -Recurse|ForEach-Object{
             @{relative=$_.FullName.Substring($workspace.Length);directory=$_.PSIsContainer;digest=$(if(!$_.PSIsContainer){(Get-FileHash -LiteralPath $_.FullName).Hash})}
        })
        Write-Observation listing $listing
    }
}
if($failed.Count){throw "Failed independent controls $failed"}

