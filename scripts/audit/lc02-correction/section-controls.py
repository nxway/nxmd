"""Install disposable standard-token Section ownership controls on the runner."""
from pathlib import Path
import sys
kind = sys.argv[1]
assert kind in ("tiny-vaults","cancel","shell","recent")
p=Path("scripts/audit/f4-standard-lifecycle.ps1")
s=p.read_text()
a=s.index("  if($ReviewOnly){&");b=s.index("\n",a)
if kind=="shell":
 call=r"""  New-Item -ItemType Directory -Force evidence | Out-Null
  $bad=$false
  foreach($mode in 'fresh','persistent'){
   foreach($action in 'accept','cancel'){
    & "$PSScriptRoot/lc02-correction/standalone.exe" $mode $action "$Lab/real shell" > "evidence/$mode-$action.txt"
    if($LASTEXITCODE){$bad=$true}
   }
  }
  if($bad){throw 'Native shell control did not complete'}
"""
elif kind=="recent":
 call='  & "$PSScriptRoot/f4-vault-recents.ps1"'
else:
 call='  & "$PSScriptRoot/f4-lifecycle-attribution.ps1" -Case '+kind+' -Replicate $Replicate'
p.write_text(s[:a]+call+s[b:])
if kind=="shell":
 p=Path("scripts/audit/lc02/picker.cpp");s=p.read_text()
 s=s.replace("static HANDLE sample;","static HANDLE sample, section_sample;\nstatic std::set<ULONG_PTR> old_sections;")
 s=s.replace('ULONG type=0;', 'ULONG type=0,section_type=0;')
 key='    if(!type)throw'
 s=s.replace(key,'''    for(size_t i=0;i<s->count;++i)if(s->entries[i].value==section_sample)section_type=s->entries[i].type;
    if(!section_type)throw std::runtime_error("Section calibration unavailable");
    std::set<ULONG_PTR> sections;
    for(size_t i=0;i<s->count;++i)if(s->entries[i].type==section_type){
        auto h=(ULONG_PTR)s->entries[i].value;sections.insert(h);
        if(!old_sections.count(h)&&iteration>0){printf("new-section %zx\\n",h);stacks(h);}
    }
    printf("sections %s %d count=%zu\\n",label,iteration,sections.size());old_sections=sections;
'''+key)
 s=s.replace('sample=CreateFileW(', 'section_sample=CreateFileMappingW(INVALID_HANDLE_VALUE,nullptr,PAGE_READWRITE,0,4096,nullptr);\n    sample=CreateFileW(')
 p.write_text(s)
