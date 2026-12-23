# Record thread names and starting modules for the one disposable NXMD process only.
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class BetaThreads {
 [DllImport("kernel32")] static extern IntPtr OpenThread(uint access,bool inh,int id);
 [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32")] static extern int GetThreadDescription(IntPtr h,out IntPtr text);
 [DllImport("kernel32")] static extern IntPtr LocalFree(IntPtr h);
 [DllImport("ntdll")] static extern int NtQueryInformationThread(IntPtr h,int cls,out IntPtr data,int n,IntPtr ret);
 [DllImport("user32")] public static extern int GetGuiResources(IntPtr h,int type);
 public static string Describe(int id,System.Diagnostics.Process p) {
    var h=OpenThread(0x40,false,id);
    if(h==IntPtr.Zero)return "unavailable";
    try{
       string name="";
       IntPtr text;
       if(GetThreadDescription(h,out text)==0 && text!=IntPtr.Zero){
          try{name=Marshal.PtrToStringUni(text);}finally{LocalFree(text);}
       }
       IntPtr ptr;
       if(NtQueryInformationThread(h,9,out ptr,IntPtr.Size,IntPtr.Zero)!=0)return name+" unknown";
       foreach(System.Diagnostics.ProcessModule m in p.Modules){
           long offset=ptr.ToInt64()-m.BaseAddress.ToInt64();
           if(offset>=0 && offset<m.ModuleMemorySize)return name+" "+m.ModuleName+"+"+offset.ToString("x");
       }
       return name+" unresolved";
    }finally{CloseHandle(h);}
 }
}
'@
function Thread-Census([string]$point){
  $process.Refresh()
  if($process.ProcessName -ne 'nxmd' -or $process.HasExited){throw "Wrong PID"}
  $info=[ordered]@{point=$point;pid=$process.Id;utc=[datetime]::UtcNow.ToString('o');handles=$process.HandleCount;threads=$process.Threads.Count
    gdi=[BetaThreads]::GetGuiResources($process.Handle,0);user=[BetaThreads]::GetGuiResources($process.Handle,1)
    private=$process.PrivateMemorySize64;cpu=$process.TotalProcessorTime.TotalMilliseconds;items=@()}
  foreach($th in $process.Threads){
     try{$info.items+=@{id=$th.Id;owner=[BetaThreads]::Describe($th.Id,$process);state="$($th.ThreadState)";cpu=$th.TotalProcessorTime.TotalMilliseconds}}
     catch{$info.items+=@{id=$th.Id;owner="disappeared"}}
  }
  $info|ConvertTo-Json -Compress -Depth 6|Add-Content (Join-Path $resultDir 'threads.jsonl')
}
function Observe-After {
    $clock=[Diagnostics.Stopwatch]::StartNew()
    foreach($dur in 3,10,30,60,90){
        Start-Sleep -Milliseconds ([math]::Max(1,1000*$dur-$clock.ElapsedMilliseconds))
        Thread-Census "tail-$dur"
    }
}
