"""Install measurement hooks in a disposable copy of the exact archived smoke scripts."""
import argparse
import hashlib
from pathlib import Path
import shutil

HERE = Path(__file__).resolve().parent
repo = HERE.parents[1]
pins = {
    "windows-smoke.ps1": "97b421c77e4a7cd1b895e9686a82e7746dc1841d7423a0d453a4c754f7ff8f29",
    "windows-selection-smoke.ps1": "379e817b811bcae37db65f8d4641ba62ec36b294dc189be16cd85fadc1faedfa",
}
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('destination',type=Path)
dest=p.parse_args().destination.resolve()
assert not dest.exists()
for name,sha in pins.items():
    source=(repo/'scripts'/name).read_bytes().replace(b'\r\n',b'\n')
    assert hashlib.sha256(source).hexdigest()==sha,name
shutil.copytree(repo/'scripts',dest/'scripts',ignore=shutil.ignore_patterns('perf-selection'))
shutil.copytree(repo/'tests/fixtures',dest/'tests/fixtures')
# Preserve relative references to example vaults, fixtures, and manifests in the original harness.
for folder in ['examples','assets','tests']:
    if (repo/folder).is_dir():
        shutil.copytree(repo/folder,dest/folder,dirs_exist_ok=True)
def replace_once(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)
smoke=dest/'scripts/windows-smoke.ps1'
s=smoke.read_text(encoding='utf-8')
s=replace_once(s,'    $g.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)',
               '    $script:frameStart=[Diagnostics.Stopwatch]::GetTimestamp()\n    $g.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)\n    $script:frameEnd=[Diagnostics.Stopwatch]::GetTimestamp()')
s=replace_once(s,'    . "$PSScriptRoot/windows-gesture-smoke.ps1"','    return # End of the authorized selection observation.')
smoke.write_text(s,encoding='utf-8')
sel=dest/'scripts/windows-selection-smoke.ps1'
s=sel.read_text(encoding='utf-8')
pivot="[System.Windows.Forms.SendKeys]::SendWait('^{HOME}')"
i=s.index(pivot,s.index('Open-EditorFixture 0'))
s=s[:i]
s=replace_once(s,"'System.Runtime.InteropServices') -TypeDefinition","'System.Runtime.InteropServices','System.Threading.Thread','System.Collections','System.Linq','System.Threading'; [Drawing.Graphics].Assembly.GetReferencedAssemblies() | Where-Object Name -like 'System.Private.Windows.*' | ForEach-Object Name) -TypeDefinition")
s=replace_once(s,"public static class SelectionQA {","using System.Collections.Generic;\nusing System.Linq;\nusing System.IO;\nusing System.Diagnostics;\nusing System.Threading;\npublic static class SelectionQA {")
s=replace_once(s,"\n'@\nOpen-Dialog", "\n"+(HERE/'PaintClock.cs').read_text(encoding='utf-8')+"\n'@\nOpen-Dialog")
sel.write_text(s+(HERE/'trials.ps1').read_text(encoding='utf-8'),encoding='utf-8')
