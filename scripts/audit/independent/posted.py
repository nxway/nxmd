"""Supplement the unmodified aligned control with a known finite posted-character backlog."""
from pathlib import Path
import sys
import re
p=Path("witness/scripts/audit/queue-packet/collect.ps1")
if sys.argv[1]=="prepare":
    s=p.read_text(encoding="utf-8")
    def add(marker, replacement):
        global s
        assert s.count(marker)==1
        s=s.replace(marker,replacement)
    a='public static class RSQueue {'
    add(a,a+'\n [DllImport("user32.dll",SetLastError=true)] public static extern bool PostMessageW(IntPtr hwnd,uint msg,UIntPtr w,IntPtr l);')
    a=" Event 'packet-submit' 'left-down,q-up,left-up,shift-up,ctrl-down,c-down,c-up,ctrl-up'"
    add(a,""" # The observed backend has posted q and is still paused in the original rendezvous.
 foreach ($i in 1..8) {
  if (![RSQueue]::PostMessageW($app.MainWindowHandle,258,[UIntPtr]113,[IntPtr]1)) {throw 'Queue submission failed'}
 }
 Event 'supplementary-posts' 8
"""+a)
    add("($text+'q')","($text+('q'*9))")
    p.write_text(s,encoding="utf-8")
else:
    s=Path("witness/evidence/editor.log").read_text(encoding="utf-8").split("commands queued=true",1)[1]
    left=re.search(r'(?:native|filtered) hwnd=(\S+) queue_ms=\d+ msg=256 key=37',s)
    assert left
    chars=re.findall(r'native hwnd=(\S+) queue_ms=\d+ msg=258 key=113\b',s[:left.start()])
    assert chars==[left.group(1)]*9,chars
    assert re.search(r'state copy rev=10 .*start=4194312 end=4194313 .*selected=Some\(\[113\]\)',s)
    assert 'saved path="01.md" gen=9 len=4194313' in s
    assert 'saved path="01.md" gen=10 len=4194304' in s
    print('Nine posted characters on the original HWND before Left, final selection and two durable file states verified.')
