using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Threading;
public static class TypeGesture {
  [StructLayout(LayoutKind.Explicit, Size=40)]
  struct Key {
    [FieldOffset(0)] public uint type;
    [FieldOffset(8)] public ushort vk;
    [FieldOffset(12)] public uint flags;
  }
  [DllImport("user32.dll",SetLastError=true)]
  static extern uint SendInput(uint count, Key[] rows, int bytes);
  static void Flush(List<Key> keys) {
    if (keys.Count==0) return;
    if (SendInput((uint)keys.Count,keys.ToArray(),40)!=keys.Count)
      throw new Exception("incomplete dispatch, stop trial");
    keys.Clear();
  }
  // Returns the observed split time (ms), negative for a single call.
  public static double Send(string literal,bool replace,int select,int delay){
    var keys=new List<Key>();
    void Write(int vk,bool up){
      keys.Add(new Key{type=1,vk=(ushort)vk,flags=(uint)((up?2:0)+((vk>=35&&vk<=39)?1:0))});
    }
    void Keypress(int vk){Write(vk,false);Write(vk,true);}
    void Select(int n){
      if(n==0)return;
      Write(16,false);for(int i=0;i<n;++i)Keypress(37);Write(16,true);
    }
    if(replace){Write(17,false);Keypress(35);Write(17,true);Select(2);}
    foreach(var ch in literal){
      if(ch<'a'||ch>'z')throw new Exception("fixture");
      Keypress(65+ch-'a');
    }
    double lag=-1;
    if(delay>0){
      var timer=Stopwatch.StartNew();
      Flush(keys);
      Thread.Sleep(delay);
      lag=timer.Elapsed.TotalMilliseconds;
    }
    Select(select);
    Flush(keys);
    return lag;
  }
  public static void Collapse() {
    Flush(new List<Key>{new Key{type=1,vk=39,flags=1},new Key{type=1,vk=39,flags=3}});
  }
}
