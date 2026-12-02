"""Generate a disposable observer around the retained native Show/GetResults control."""
from pathlib import Path
import sys
import re

mode, action, option, count = sys.argv[1:]
assert mode in ('persistent', 'fresh') and action in ('accept','cancel')
assert option in ('default','no-recent') and count in ('32','256')
p = Path('scripts/audit/lc02/picker.cpp')
s = p.read_text()
def replace(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)
observe = Path('scripts/audit/lc02-independent/observe.inc').read_text()
replace('static void census(', observe + '\nstatic void census(')
replace('sample=CreateFileW(', 'calibration=CreateFileMappingW(INVALID_HANDLE_VALUE,nullptr,PAGE_READWRITE,0,4096,nullptr);\n    sample=CreateFileW(')
replace('HRESULT hr=dlg->Show(owner);finished=true;driver.join();',
        'observe("pre-show",i); HRESULT hr=dlg->Show(owner);finished=true;driver.join();observe("post-show",i);')
replace('if(!std::filesystem::equivalent(path,returned))', 'observe("result",i);\n        if(!std::filesystem::equivalent(path,returned))')
if option == 'no-recent':
    replace('FOS_FILEMUSTEXIST|FOS_PICKFOLDERS', 'FOS_FILEMUSTEXIST|FOS_PICKFOLDERS|FOS_DONTADDTORECENT')
s = re.sub(r'\b16\b(?=&&!errors|\);)', count, s)
replace('census("start",0);', 'observe("start",0);')
s = s.replace('census("after-', 'observe("after-').replace('census("worker-', 'observe("worker-')
replace('census("settled",'+count+');DestroyWindow(owner);OleUninitialize();census("host-uninit",'+count+');',
        'observe("settled",'+count+');DestroyWindow(owner);OleUninitialize();observe("host-uninit",'+count+');'
        +'Sleep(120000);observe("idle",'+count+');CloseHandle(calibration);')
# Avoid making handle tracing allocations part of the uninstrumented-memory comparison.
a=s.index('    auto set=reinterpret_cast<Set>'); b=s.index('check(OleInitialize(nullptr));',a)
s=s[:a]+s[b:]
Path('scripts/audit/lc02-independent/subject.cpp').write_text(s)
p=Path('scripts/audit/f4-standard-lifecycle.ps1')
s=p.read_text()
a=s.index('  if($ReviewOnly){&')
b=s.index('\n',a)
p.write_text(s[:a]+f'''  New-Item -Type Directory -Force evidence | Out-Null
  & "$PSScriptRoot/lc02-independent/subject.exe" {mode} {action} "$Lab/alternate directories" > evidence/observations.txt
  if($LASTEXITCODE){{throw "Standalone picker exited $LASTEXITCODE"}}
'''+s[b:])
