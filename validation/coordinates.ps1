# Reproduce the original action after a close and reopen using the original bytes.
. "$PSScriptRoot/common.ps1"
$body=(Get-Content -Raw "$PSScriptRoot/s6-synthetic.json"|ConvertFrom-Json).body
if((Get-Sha $body) -ne 'dcadfdda2253d56001656b6a7a26057662270cc411104504e1b1ef1faf890c7a'){throw 'Not step 860'}
$trials=@(
   'original-111-open','compact-142-close','original-111-close',
   'compact-111-open','original-142-close','compact-111-close',
   'original-none-close','heading-111-close','compact-none-close','original-142-open'
)
$results=[ordered]@{}
foreach($trial in $trials){
    $kind,$coordinate,$action=$trial.Split('-')
    New-Isolate $trial
    $s=[ordered]@{status='INCOMPLETE'}
    $results[$trial]=$s
    Write-Host "Running $trial"
    try {
        $paths=@('West.md','South.md','East.md','North.md')
        $note=Join-Path $vault 'East.md'
        $expected=if($kind -eq 'original'){$body}elseif($kind -eq 'heading'){"# First`r`n`r`nlast"}else{"First`r`n`r`nlast"}
        $s.source=Get-Sha $expected
        foreach($p in $paths){ [IO.File]::WriteAllText("$vault/$p",$p) }
        [IO.File]::WriteAllText($note,$expected)
        New-Session $paths
        Start-Subject
        Input-Key '^{TAB}' 180;Input-Key '^{TAB}' 180
        Require-Session $paths 2
        Check-Copy $expected
        if($action -eq 'close'){
            Input-Key '^w' 120
            Require-Session @('West.md','South.md','North.md') 2
            Require-Disk $note $expected
            Input-Key '^+t' 120
            Require-Session $paths 2
            Check-Copy $expected
        }
        Input-Key '^{HOME}' 155
        if($coordinate -eq '111'){Invoke-Click ($client.X+500) ($client.Y+111)}
        if($coordinate -eq '142'){Invoke-Click ($client.X+314) ($client.Y+142)}
        Input-Key '^{END}'; Input-Key 'xy'
        Check-Copy ($expected+'xy')
        Save-Bytes $note ($expected+'xy')
        Stop-Subject
        $s.status='PASS'
    }catch{
        $s.status='FAILED';$s.message=$_.Exception.Message;$s.at=$_.ScriptStackTrace
    }finally{
        Save-Diagnostics
        Copy-Item $note $out
        $s.onDisk=Read-SmokeSnapshot $note -Hash
        $s.state=if($s.onDisk -eq $s.source){'unchanged'}elseif($s.onDisk -eq (Get-Sha ($expected+'xy'))){'appended'}else{'unexpected'}
        $results|ConvertTo-Json -Depth 7|Set-Content "$report/summary.json"
    }
}
foreach($entry in $results.Keys){if($results[$entry].status -ne 'PASS'){throw "$entry failed"}}
