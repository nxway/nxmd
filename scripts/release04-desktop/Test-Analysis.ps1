# Synthetic tests only. Never starts the product, trace, or other processes.
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Analyze.ps1"
$folder=Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
[void][IO.Directory]::CreateDirectory($folder)
function EventRow($id,$image,$op,$path,$detail) {
    [pscustomobject]@{PID=$id;'Process Name'=$image;Operation=$op;Path=$path;Detail=$detail;Result='SUCCESS'}
}
try {
    $spec=[ordered]@{kind='workload';data='C:\work\data';vault='C:\work\vault';actors=@()}
    foreach ($role in 'before','product','after') {
        $id=1+$spec.actors.Count
        $image=if($id -eq 2){'nxmd.exe'}else{'powershell.exe'}
        $spec.actors+=@([ordered]@{id=$id;role=$role;image=$image;exe="C:\tools\$image";reg="Software\$role";files=@("C:\$role\a","C:\$role\b","C:\$role\c")})
    }
    $checks=@('valid','missing-before','missing-after','registry','no-vault','no-data','escape','wrong-registry','rename','truncated','missing-exit','wrong-image','reused','lost','missing-path')
    foreach ($case in $checks) {
        $rows=foreach ($a in $spec.actors) {
            $id=$a.id; $image=$a.image
            EventRow $id $image 'Process Start' '' $a.exe
            if ($a.role -ne 'product') {
                foreach ($path in $a.files) {
                    if ($case -ne "missing-$($a.role)") {EventRow $id $image 'WriteFile' $path ''}
                }
                if ($case -ne 'registry') {EventRow $id $image 'RegSetValue' "HKCU\$($a.reg)\denied" ''}
            } else {
                if ($case -ne 'no-data') {EventRow $id $image 'WriteFile' 'C:\work\data\log' ''}
                if ($case -ne 'no-vault') {EventRow $id $image 'WriteFile' 'C:\work\vault\note' ''}
                EventRow $id $image 'SetRenameInformationEx' 'C:\work\vault\tmp' 'FileName: C:\work\vault\note'
                switch ($case) {
                    escape {EventRow $id $image 'WriteFile' 'C:\work\data-other\log' ''}
                    'wrong-registry' {EventRow $id $image 'RegSetValue' 'HKCU\Software\nxmd' ''}
                    rename {EventRow $id $image 'SetRenameInformationEx' 'C:\work\vault\tmp' 'FileName: C:\other'}
                    'missing-path' {EventRow $id $image 'SetLinkInformationFile' 'C:\work\data\foo' ''}
                    'wrong-image' {EventRow $id 'other.exe' 'WriteFile' 'C:\work\vault\tmp' ''}
                    reused {EventRow $id $image 'Process Start' '' $a.exe}
                    lost {EventRow 0 'System' 'Events Lost' '' ''}
                }
            }
            if ($case -ne 'missing-exit') {EventRow $id $image 'Process Exit' '' 'Exit Status: 0'}
        }
        $rows | Export-Csv -Encoding UTF8 -NoTypeInformation (Join-Path $folder 'fixture.csv')
        $header=New-Object byte[] 568
        [Text.Encoding]::ASCII.GetBytes('PML_').CopyTo($header,0)
        $n=$rows.Count
        if ($case -eq 'truncated') { $n++ }
        [BitConverter]::GetBytes([int]$n).CopyTo($header,564)
        [IO.File]::WriteAllBytes((Join-Path $folder 'fixture.pml'),$header)
        $accepted=$false
        try { $null=Measure-Trace $folder $spec; $accepted=$true }
        catch { if($case -eq 'valid'){throw} }
        if ($accepted -ne ($case -eq 'valid')) {throw "Incorrect decision on $case"}
        Write-Host "PASS $case"
    }
} finally { Remove-Item -LiteralPath $folder -Recurse -Force }
