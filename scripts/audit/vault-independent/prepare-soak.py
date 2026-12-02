"""Install checkpoint-only observation in a disposable copy of the original W6 driver."""
from pathlib import Path
import sys
audit = Path("scripts/audit")
def substitute(path, old, new):
    source = path.read_text()
    if source.count(old) != 1:
        raise ValueError(f"{path}: unexpected number of integration points")
    path.write_text(source.replace(old, new))
# Read the entire handle table first. Look up names using temporary observer-owned
# copies. Keep every numeric type and handle even when duplication is unavailable.
p = audit / "lc02-correction/handle-attribution.cpp"
substitute(p, 'bool names=std::wstring(argv[2])==L"names-and-stacks";',
           'bool inventory=std::wstring(argv[2])==L"inventory";\n bool names=inventory || std::wstring(argv[2])==L"names-and-stacks";')
substitute(p, 'if(names)identify(target,e.value);auto t=', '''if(names)identify(target,e.value);
  if(inventory){printf("ENTRY %zx %lu\\n",(size_t)e.value,e.type);continue;}
  auto t=''')
p = audit / "f4-interaction.ps1"
substitute(p, " if($windows -ne 1)",''' if($tag -eq 'warm' -or $tag -like 'block-*'){
  & "$PSScriptRoot/vault-independent/soak-observe.ps1" -Tag $tag -TargetPid $app.Id -Catalog $v -Media $media -Manifest (Join-Path $results 'manifest-1000.json') -Results $results
 }
 if($windows -ne 1)''')
p = audit / "f4-soak.ps1"
substitute(p, "}finally{Capture-Lab}", '''}catch{
 $failure=$_
 if($app -and !$app.HasExited){Save-FailureEvidence $p 'W6' $failure.ToString()}
 throw
}finally{
 try{Capture-Lab}finally{
  if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
  if($sam){$null=$sam.WaitForExit(15000)}
 }
}''')
if sys.argv[1] == "standard":
    p = audit / "f4-standard-lifecycle.ps1"
    start = '  if($ReviewOnly){&'
    old = next(line for line in p.read_text().splitlines() if line.startswith(start))
    substitute(p, old, '  & "$PSScriptRoot/f4-soak.ps1" -Replicate $Replicate')
    substitute(p, 'TotalMinutes -gt 30','TotalMinutes -gt 320')
# Take cheap external metadata inventories at the edges of each quiet period,
# independent of the process's own I/O counters. Preserve the existing clocks.
p = audit / "f4-lab.ps1"
substitute(p, "function Event([string]$kind,$data){", """function Event([string]$kind,$data){
 if($kind -in 'soak-idle','soak-edit','quiesce-start' -or $kind -like 'state-block-*'){
  $tag=if($kind -like 'state-block-*'){$kind}else{"$kind-$data"}
  $files=@(Get-ChildItem -LiteralPath (Join-Path $appDir 'data') -Recurse -File |
    ForEach-Object {[pscustomobject]@{path=[IO.Path]::GetRelativePath($appDir,$_.FullName);bytes=$_.Length;lastWrite=$_.LastWriteTimeUtc.ToString('o')}})
  $files | ConvertTo-Json -AsArray | Set-Content (Join-Path $results "portable-$tag.json")
  Write-Host "W6 $tag pid=$($app.Id) UTC=$([DateTime]::UtcNow.ToString('o'))"
 }""")
