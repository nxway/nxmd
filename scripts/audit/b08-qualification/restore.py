"""Generate a short check of the unchanged W6 Restore-Set, without starting a soak."""
from pathlib import Path
audit = Path("scripts/audit")
p = audit / "f4-soak.ps1"
source = p.read_text()
begin = source.index("try{\n Open-App")
tail = r"""
function Fixture-Hashes {
    $sha=[Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA256)
    try{
        foreach($file in @(Get-ChildItem $v,$media -File | Sort-Object FullName)){
            $sha.AppendData([Text.Encoding]::UTF8.GetBytes([IO.Path]::GetRelativePath($root,$file.FullName)))
            $sha.AppendData([Convert]::FromHexString((Get-FileHash $file.FullName).Hash))
        }
        [Convert]::ToHexString($sha.GetHashAndReset())
    }finally{$sha.Dispose()}
}
try{
 $initial=Fixture-Hashes
 Open-App $v $tabs 9
 foreach($cycle in 1..8){
     Restore-Set
     $null=Get-State $v $tabs 9 "restore-$cycle"
     Event 'restore-verified' $cycle
 }
 Close-App
 Start-RetainedSession $v $tabs 9 'qualification-end'
 Close-App
 if((Fixture-Hashes) -cne $initial){throw 'Catalog or image fixture changed'}
 Event 'qualification-complete' @{cycles=8;hash=$initial}
}finally{
 if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
 Capture-Lab
}
"""
(audit / "f4-b08-restore.ps1").write_text(source[:begin] + tail)
p = audit / "f4-standard-lifecycle.ps1"
s = p.read_text()
old = '  & "$PSScriptRoot/b08/session.ps1" -SwitchCase -Mode 0'
assert s.count(old) == 1
p.write_text(s.replace(old,'  & "$PSScriptRoot/f4-b08-restore.ps1"'))
