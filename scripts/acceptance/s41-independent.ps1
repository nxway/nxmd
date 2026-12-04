# Runs against the pinned shipping ZIP inside a disposable windows-smoke process.
function Log($obj){$obj|ConvertTo-Json -Depth 7 -Compress | Add-Content (Join-Path $resultDir 'independent.jsonl')}
function Active([string]$path){Wait-ImageCondition {(Active-QuickPath) -ceq $path} "Expected active path $path"}
function Copy-Exact([string]$v){
    [Windows.Forms.Clipboard]::SetText('sentinel-'+[guid]::NewGuid().ToString())
    Assert-EditorText $v
}
function Pick([string]$q,[string]$path){
    Keys '^p'; $null=Await-Frame $true $true
    Paste-Query $q; $null=Await-Frame $true $true $true
    Keys '{ENTER}';Active $path
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Independent {
 [StructLayout(LayoutKind.Sequential)] struct INPUT {public int type; public UNION u;}
 [StructLayout(LayoutKind.Explicit)] struct UNION {[FieldOffset(0)] public KEY k; [FieldOffset(0)] public MOUSE m;}
 [StructLayout(LayoutKind.Sequential)] struct KEY {public ushort vk,scan; public uint flags,time; public UIntPtr extra;}
 [StructLayout(LayoutKind.Sequential)] struct MOUSE {public int x,y; public uint data,flags,time; public UIntPtr extra;}
 [DllImport("user32.dll",SetLastError=true)] static extern uint SendInput(uint count,INPUT[] p,int sz);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 public static void OpenAndType(IntPtr h){
    if(GetForegroundWindow()!=h)throw new Exception("Foreground mismatch");
    ushort[] v={17,80,80,17,81,81,88,88}; uint[] flags={0,0,2,2,0,2,0,2};
    var p=new INPUT[v.Length];for(int i=0;i<v.Length;i++){p[i].type=1;p[i].u.k.vk=v[i];p[i].u.k.flags=flags[i];}
    if(SendInput((uint)p.Length,p,Marshal.SizeOf(typeof(INPUT)))!=p.Length)throw new Exception("Short SendInput packet");
 }
 [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access,bool inherit,uint tid);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
 [DllImport("ntdll.dll")] static extern int NtQueryInformationThread(IntPtr t,int cls,out IntPtr addr,int len,IntPtr returned);
 [DllImport("psapi.dll",CharSet=CharSet.Unicode)] static extern uint GetMappedFileName(IntPtr process,IntPtr addr,StringBuilder file,uint sz);
 [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr h,uint flag);
 [UnmanagedFunctionPointer(CallingConvention.Winapi)] delegate void Callback(IntPtr instance,IntPtr ctx,IntPtr work);
 [DllImport("kernel32.dll")] static extern IntPtr CreateThreadpoolWork(Callback fn,IntPtr ctx,IntPtr env);
 [DllImport("kernel32.dll")] static extern void SubmitThreadpoolWork(IntPtr work);
 [DllImport("kernel32.dll")] static extern void WaitForThreadpoolWorkCallbacks(IntPtr work,bool cancel);
 [DllImport("kernel32.dll")] static extern void CloseThreadpoolWork(IntPtr work);
 [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
 [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
 public static string ReferenceWorker(){
    string result=null;
    Callback fn=(i,c,w)=>{result=Start(GetCurrentProcess(),GetCurrentThreadId());};
    var work=CreateThreadpoolWork(fn,IntPtr.Zero,IntPtr.Zero);
    if(work==IntPtr.Zero)throw new Exception("CreateThreadpoolWork failed");
    try {SubmitThreadpoolWork(work);WaitForThreadpoolWorkCallbacks(work,false);}finally{CloseThreadpoolWork(work);GC.KeepAlive(fn);}
    return result;
 }
 public static string Start(IntPtr p,uint tid) {
    var t=OpenThread(0x40,false,tid); if(t==IntPtr.Zero)return "unavailable";
    try {IntPtr a; if(NtQueryInformationThread(t,9,out a,IntPtr.Size,IntPtr.Zero)!=0)return "unavailable";
    var s=new StringBuilder(512);GetMappedFileName(p,a,s,512);return s.ToString()+"@"+a.ToString("X");}finally{CloseHandle(t);}
 }
}
'@
function Census([string]$stage){
    $process.Refresh()
    $ts=@(foreach($t in $process.Threads){@{tid=$t.Id;start=[Independent]::Start($process.Handle,[uint32]$t.Id)}})
    Log @{stage=$stage;handles=$process.HandleCount;threads=$ts;user=[Independent]::GetGuiResources($process.Handle,1);gdi=[Independent]::GetGuiResources($process.Handle,0);private=$process.PrivateMemorySize64;working=$process.WorkingSet64}
}
switch -Wildcard ($env:ACCEPT_MODE){
 'rapid' {
    for ($i=0;$i -lt 12;$i++) {
      [Independent]::OpenAndType($mainWindow)
      Start-Sleep -Milliseconds 350
      Keys '^a';[Windows.Forms.Clipboard]::SetText('sentinel');Keys '^c'
      Start-Sleep -Milliseconds 400
      $actual=[Windows.Forms.Clipboard]::GetText()
      $frame=Frame
      Keys '{ESC}';Start-Sleep -Milliseconds 1600
      $disk=Read-SmokeSnapshot $note
      Log @{cycle=$i;clipboard=$actual;frame=$frame;disk=$disk;original=$text}
      if($actual -cne 'qx' -or $disk -cne $text){ throw 'Rapid Ctrl+P lost or redirected input' }
    }
 }
 'interactions' {
    [void][QuickFrame]::MoveWindow($mainWindow,0,0,440,575,$true)
    $origin=[NativeSmoke]::ScreenPoint($mainWindow,0,0)
    Keys '^p';$null=Await-Frame $true $true
    Paste-Query 'ПЛАН.MD';$null=Await-Frame $true $true $true
    Keys '{DOWN}';Keys '{UP}';Keys '{ENTER}'
    Active 'Left 東京/Notes/План.md';Copy-Exact 'Left 東京'
    $left=Join-Path $vault 'Left 東京/Notes/План.md'
    [IO.File]::WriteAllText($left,'external-file')
    Keys 'u'
    Wait-ImageCondition {@(Get-ChildItem (Join-Path $config 'recovery-v1') -Filter draft.json -Recurse | ForEach-Object {(Get-Content $_ -Raw|ConvertFrom-Json).draft.text}) -ccontains 'Left 東京u'} 'Dirty draft was not checkpointed'
    $imagePath="$segment/Photos/素材/$imgName"
    Keys '^p';$null=Await-Frame $true $true
    Paste-Query 'photos/素材/long blue image STRASSE';$row=Await-Frame $true $true $true
    $cap=Capture-Images 'long-path-narrow.png';$cap.Dispose()
    [NativeSmoke]::Click($mainWindow,$row[2],$row[1]);Active $imagePath
    Start-Sleep -Milliseconds 600
    $cap=Capture-Images 'opened-image.png';$cap.Dispose()
    Pick 'left 東京/notes/план.md' 'Left 東京/Notes/План.md';Copy-Exact 'Left 東京u'
    Keys '^z';Copy-Exact 'Left 東京'
    if ((Read-SmokeSnapshot $left) -cne 'external-file'){throw 'Conflict bytes changed'}
    $s=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    if($s.tabs.Count -ne 3){throw 'Dirty editor duplicated'}
    Keys '^p';$null=Await-Frame $true $true
    Paste-Query 'no such file';$null=Await-Frame $true $false;Keys '{ESC}';$null=Await-Frame $false $false
    Copy-Exact 'Left 東京'
    Log @{stage='interactions';tabs=$s.tabs;active=$s.active;external=(Read-SmokeSnapshot $left);initialNoteHash=(Get-FileHash $note).Hash}
 }
 'files' {
    $target=Join-Path $vault 'Left 東京/Notes/План.md'
    $stream=[IO.File]::Open($target,'Open','ReadWrite','None')
    try {
      Keys '^p';$null=Await-Frame $true $true
      Paste-Query 'Left 東京/notes/План.md';$null=Await-Frame $true $true $true
      Keys '{ENTER}';$null=Await-Frame $false $false;Active 'Smoke.md'
      Copy-Exact $text
      $snap=Capture-Images 'denied-target.png';$snap.Dispose()
    } finally {$stream.Dispose()}
    Keys '^p';$null=Await-Frame $true $true
    Paste-Query 'Left 東京/notes/План.md';$null=Await-Frame $true $true $true
    [IO.File]::Move($target,(Join-Path $vault 'renamed 東京.md'))
    $null=Await-Frame $true $false
    Keys '{ENTER}';$null=Await-Frame $true $false
    Paste-Query 'renamed 東京';$null=Await-Frame $true $true $true
    Keys '{ENTER}';Active 'renamed 東京.md';Copy-Exact 'Left 東京'
    if ((Get-FileHash $note).Hash -cne $before){throw 'Source changed during failed navigation'}
    $s=Read-SmokeSnapshot (Join-Path $config 'session.json') | ConvertFrom-Json
    if($s.tabs.Count -ne 2){throw 'Stale or denied path opened a tab'}
    Log @{stage='denied-and-moved';tabs=$s.tabs;active=$s.active;bytes=(Read-SmokeSnapshot (Join-Path $vault 'renamed 東京.md'));sourceHash=(Get-FileHash $note).Hash}
 }
 'lifetime*' {
    $ref=[Independent]::ReferenceWorker()
    $nativeDll=$process.Modules | Where-Object ModuleName -eq 'ntdll.dll' | Select-Object -First 1
    Log @{stage='reference';worker=$ref;nativeBase=$nativeDll.BaseAddress.ToInt64();version=$nativeDll.FileVersionInfo.FileVersion;driverBase=([Diagnostics.Process]::GetCurrentProcess().Modules | Where-Object ModuleName -eq 'ntdll.dll' | Select-Object -First 1).BaseAddress.ToInt64()}
    $q='пЛАн.md';$timings=@()
    for($i=-2;$i -lt 80;$i++){
      Keys '^p';$null=Await-Frame $true $true
      Paste-Query 'zero.4a149';$null=Await-Frame $true $false
      Keys '^a';[Windows.Forms.Clipboard]::SetText($q)
      $clock=[Diagnostics.Stopwatch]::StartNew();Keys '^v';$null=Await-Frame $true $true $true
      if($i -ge 0){$timings+=$clock.Elapsed.TotalMilliseconds}
      Keys '{ESC}';$null=Await-Frame $false $false
      if($i -in -1,9,19,39,59,79){Census "closed-$($i+1)"}
    }
    Log @{stage='latencies';files=$QuickOpenFiles;timings=$timings}
    Start-Sleep -Seconds 30;Census 'idle-30s'
    Start-Sleep -Seconds 45;Census 'idle-75s'
    if((Get-FileHash $note).Hash -cne $before){throw 'Original note changed'}
    Active 'Smoke.md'
 }
}
