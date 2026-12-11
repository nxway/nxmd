# Synthetic tests only. Never starts the product, trace, or other processes.
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Analyze.ps1"
$folder=Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
[void][IO.Directory]::CreateDirectory($folder)
if (!('Live' -as [type])) {Add-Type -Path "$PSScriptRoot/Live.cs"}
function EventRow($id,$image,$op,$path,$detail) {
    [pscustomobject][ordered]@{'Time of Day'='1:01:01 AM';'Process Name'=$image;PID=$id;Operation=$op;Path=$path;Result='SUCCESS';Detail=$detail}
}
try {
    $spec=[ordered]@{kind='workload';data='C:\work\data';vault='C:\work\vault';actors=@()}
    foreach ($role in 'before','product','after') {
        $id=1+$spec.actors.Count
        $image=if($id -eq 2){'nxmd.exe'}else{'powershell.exe'}
        $spec.actors+=@([ordered]@{id=$id;role=$role;image=$image;exe="C:\tools\$image";renameFrom="C:\$role\portable\data\rename.tmp";renameTo="C:\$role\outside\renamed.txt";reg="Software\$role";files=@("C:\$role\a","C:\$role\b","C:\$role\c")})
    }
    $checks=@('valid','late-write','missing-before','missing-after','registry','no-vault','no-data','escape','wrong-registry','rename','truncated','missing-exit','wrong-image','reused','lost','missing-path',
        'missing-rename','wrong-endpoint','pml-version','pml-width','pml-index','pml-offset','pml-short',
        'csv-header','csv-quote','csv-width','csv-encoding')
    foreach ($case in $checks) {
        $rows=foreach ($a in $spec.actors) {
            $id=$a.id; $image=$a.image
            EventRow $id $image 'Process Start' '' $a.exe
            if ($a.role -ne 'product') {
                foreach ($path in $a.files) {
                    if ($case -ne "missing-$($a.role)") {EventRow $id $image 'WriteFile' $path ''}
                }
                if ($case -ne 'missing-rename') {
                    $dest=$a.renameTo
                    if ($case -eq 'wrong-endpoint') {$dest+='2'}
                    EventRow $id $image 'SetRenameInformationFile' $a.renameFrom ('ReplaceIfExists: False, FileName: '+$dest)
                }
                if ($case -ne 'registry') {EventRow $id $image 'RegSetValue' "HKCU\$($a.reg)\denied" ''}
            } else {
                EventRow $id $image 'ReadFile' 'C:\work\vault\note' ("comma, quoted `"line`"`r`n"+[char]0x65e5)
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
        $csv=Join-Path $folder 'fixture.csv'
        $lines=[IO.File]::ReadAllText($csv)
        switch ($case) {
            'csv-header' {[IO.File]::WriteAllText($csv,$lines.Replace('"Detail"','"Details"'))}
            'csv-quote' {[IO.File]::WriteAllText($csv,$lines.TrimEnd().TrimEnd('"'))}
            'csv-width' {[IO.File]::WriteAllText($csv,$lines.Replace('"SUCCESS",',''))}
            'csv-encoding' {[IO.File]::AppendAllText($csv,'bad',[Text.Encoding]::Unicode)}
        }
        $n=$rows.Count
        if ($case -eq 'truncated') { $n++ }
        $index=936+84*$n
        $end=$index+5*$n
        $header=New-Object byte[] ($end+16)
        [Text.Encoding]::ASCII.GetBytes('PML_').CopyTo($header,0)
        [BitConverter]::GetBytes([int]9).CopyTo($header,4)
        [BitConverter]::GetBytes([int]1).CopyTo($header,8)
        [BitConverter]::GetBytes([int]$n).CopyTo($header,564)
        [BitConverter]::GetBytes([long]936).CopyTo($header,576)
        [BitConverter]::GetBytes([long]$index).CopyTo($header,584)
        [BitConverter]::GetBytes([long]$end).CopyTo($header,592)
        for ($j=0; $j -lt $n; $j++) {
            [BitConverter]::GetBytes([int](936+84*$j)).CopyTo($header,($index+5*$j))
        }
        switch ($case) {
            'late-write' {
                [BitConverter]::GetBytes([int]1104).CopyTo($header,($index+5))
                [BitConverter]::GetBytes([int]1020).CopyTo($header,($index+10))
            }
            'pml-version' {$header[4]=10}
            'pml-width' {$header[8]=0}
            'pml-index' {$header[$index+4]=1}
            'pml-offset' {$header[$index+5]=0}
            'pml-short' {$header=New-Object byte[] 567}
        }
        [IO.File]::WriteAllBytes((Join-Path $folder 'fixture.pml'),$header)
        $accepted=$false
        try { $null=Measure-Trace $folder $spec; $accepted=$true }
        catch { if($case -in 'valid','late-write'){throw} }
        if ($accepted -ne ($case -in 'valid','late-write')) {throw "Incorrect decision on $case"}
        Write-Host "PASS $case"
    }
} finally { Remove-Item -LiteralPath $folder -Recurse -Force }
