// Reviewer control. Only bounded UTF-16 tails in allocated storage.
// The name, handle flags, parent and API buffer size are fixed within a pair.
using System;
using System.IO;
using Microsoft.Win32.SafeHandles;
using System.Runtime.InteropServices;
using System.Text;
public static class CountControl {
  [DllImport("kernel32", SetLastError=true, ExactSpelling=true, CharSet=CharSet.Unicode)]
  static extern SafeFileHandle CreateFileW(string path,uint access,int share,IntPtr security,int disposition,int flags,IntPtr template);
  [DllImport("kernel32", SetLastError=true)]
  static extern bool SetFileInformationByHandle(SafeFileHandle h,int cl,byte[] buf,uint size);
  public static object Probe(string source,string target,bool nul,bool plusTwo) {
    if(IntPtr.Size!=8)throw new NotSupportedException();
    byte[] data=Encoding.Unicode.GetBytes(target);
    int end=20+data.Length;
    var request=new byte[end+8];
    Array.Copy(BitConverter.GetBytes(data.Length),0,request,16,4);
    Array.Copy(data,0,request,20,data.Length);
    request[end]=(byte)(nul?0:'T');
    request[end+2]=(byte)'Z';
    uint size=(uint)(end+(plusTwo?2:0));
    using var h=CreateFileW(source,0x80010000,1,IntPtr.Zero,3,0x00200000,IntPtr.Zero);
    if(h.IsInvalid) throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
    var raw=Convert.ToHexString(request);
    bool ok=SetFileInformationByHandle(h,3,request,size);
    int error=ok?0:Marshal.GetLastWin32Error();
    return new {ok,error,size,raw,count=data.Length,allocation=request.Length,nul,plusTwo,target};
  }
}

// Observe the foreground native dialog's real Edit. Do not query or set an
// editor model. No private WM_USER messages. Bound each cross-thread read.
public static class EditWitness {
  delegate bool EnumProc(IntPtr h, IntPtr param);
  [DllImport("user32")]static extern bool EnumChildWindows(IntPtr parent,EnumProc cb,IntPtr data);
  [DllImport("user32",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder name,int max);
  [DllImport("user32",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW",ExactSpelling=true)]
  static extern IntPtr ReadText(IntPtr h,uint msg,UIntPtr max,StringBuilder buf,uint flags,uint ms,out UIntPtr count);
  [DllImport("user32",EntryPoint="SendMessageTimeoutW",ExactSpelling=true)]
  static extern IntPtr ReadSelection(IntPtr h,uint msg,UIntPtr w,IntPtr l,uint flags,uint ms,out UIntPtr count);
  [DllImport("user32")]public static extern uint GetClipboardSequenceNumber();
  public static string Inspect(IntPtr parent,string expected) {
    string match=null;
    EnumChildWindows(parent,(h,d)=>{
      var name=new StringBuilder(128);
      if(GetClassName(h,name,128)==0||name.ToString()!="Edit")return true;
      var text=new StringBuilder(512);
      if(ReadText(h,0x000D,(UIntPtr)512,text,2,200,out var n)==IntPtr.Zero||text.ToString()!=expected)return true;
      if(ReadSelection(h,0x00b0,UIntPtr.Zero,IntPtr.Zero,2,200,out var sel)==IntPtr.Zero)return true;
      if(sel.ToUInt64()!=((ulong)expected.Length<<16))return true;
      match=h.ToString("X")+" "+name+" "+n+" "+sel+" "+text;
      return false;
    },IntPtr.Zero);
    return match;
  }
}
