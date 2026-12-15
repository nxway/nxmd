using System;
using System.IO;
using Microsoft.Win32.SafeHandles;
using System.Runtime.InteropServices;
using System.Linq;
using System.Security.Cryptography;

public static class MoveWatch {
  [DllImport("kernel32", SetLastError=true,CharSet=CharSet.Unicode,ExactSpelling=true)]
  static extern uint GetFinalPathNameByHandleW(SafeFileHandle h, [Out] char[] chars, uint len, uint flags);
  [DllImport("kernel32", SetLastError=true)]
  static extern bool GetFileInformationByHandleEx(SafeFileHandle h, int cl, [Out] byte[] buf, int len);
  [DllImport("kernel32", SetLastError=true)]
  static extern bool SetFileInformationByHandle(SafeFileHandle h,int cl,byte[] buf,int size);
  [DllImport("kernel32", SetLastError=true,CharSet=CharSet.Unicode,ExactSpelling=true)]
  static extern SafeFileHandle CreateFileW(string path,int access,int share,IntPtr security,int disposition,int flags,IntPtr template);
  public static int[] Raw(string s) => s.Select(c=>(int)c).ToArray();
  public static byte[] Units(string s) => s.SelectMany(c=>BitConverter.GetBytes(c)).ToArray();
  public sealed class FileRecord {
    public string Name { get; set; }
    public int[] U16 { get; set; }
    public string Final {get;set;}
    public int[] FinalU16 {get;set;}
    public string Volume {get;set;}
    public string Id {get;set;}
    public string BytesHex {get;set;}
    public string Sha {get;set;}
    public string Error {get;set;}
  }
  public static FileStream Open(string path) => new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete,1);
  public static FileRecord Info(FileStream f) {
    var r=new FileRecord{Name=f.Name,U16=Raw(f.Name)};
    var buf=new char[32768];
    var n=GetFinalPathNameByHandleW(f.SafeFileHandle,buf,(uint)buf.Length,0);
    if(n==0||n>=buf.Length)r.Error="final "+Marshal.GetLastWin32Error();
    else { r.Final=new string(buf,0,(int)n);r.FinalU16=Raw(r.Final); }
    var id=new byte[24];
    if(!GetFileInformationByHandleEx(f.SafeFileHandle,18,id,24))r.Error+=" id "+Marshal.GetLastWin32Error();
    else{r.Volume=Convert.ToHexString(id.AsSpan(0,8));r.Id=Convert.ToHexString(id.AsSpan(8,16));}
    try {
      if(f.Length>8192)throw new IOException("fixture size guard");
      var data=new byte[f.Length];
      f.Position=0;f.ReadExactly(data);
      r.BytesHex=Convert.ToHexString(data);
      r.Sha=Convert.ToHexString(SHA256.HashData(data));
    } catch(Exception ex){r.Error+=" bytes "+ex.Message;}
    return r;
  }
  public static FileRecord[] Tree(string root) {
    return Directory.GetFileSystemEntries(root,"*",SearchOption.AllDirectories).OrderBy(n=>n,StringComparer.Ordinal).Select(p=>{
      if(Directory.Exists(p))return new FileRecord{Name=p,U16=Raw(p)};
      try{using var f=Open(p);return Info(f);}
      catch(Exception e){return new FileRecord{Name=p,U16=Raw(p),Error=e.Message};}
    }).ToArray();
  }
  // Controlled mechanism probe only. No unowned bytes. Same access/share and no-clobber
  // flags as the Windows production call. The name length excludes the terminator.
  public static object Probe(string source,string path,string mode) {
    var bytes=Units(path);
    var size=20+bytes.Length;
    var n=((size+7)/8)*8;
    var buffer=new byte[n+8];
    Array.Copy(BitConverter.GetBytes(bytes.Length),0,buffer,16,4);
    Array.Copy(bytes,0,buffer,20,bytes.Length);
    int supplied=size;
    switch(mode) {
      case "zero":break;
      case "pad-Q":buffer[n]=81;break;
      case "pad-question":buffer[n]=63;break;
      case "nul-Q":buffer[size+2]=81;supplied+=2;break;
      default:throw new InvalidOperationException();
    }
    using var h=CreateFileW(source,unchecked((int)0x80010000),1,IntPtr.Zero,3,0x00200000,IntPtr.Zero);
    if(h.IsInvalid)throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
    bool ok=SetFileInformationByHandle(h,3,buffer,supplied);
    int err=ok?0:Marshal.GetLastWin32Error();
    return new {ok,err,path,count=bytes.Length,supplied,allocated=buffer.Length,oldCapacity=n,raw=Convert.ToHexString(buffer)};
  }
}
