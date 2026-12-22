function Save-Check([string]$wanted) {
    Send-Keys '^s'
    Wait-Check 'published bytes' {(Read-SmokeSnapshot $path) -ceq $wanted}
    $b=[IO.File]::ReadAllBytes($path)
    if(![Linq.Enumerable]::SequenceEqual($b,[Text.Encoding]::UTF8.GetBytes($wanted))){throw 'byte mismatch'}
}
function Cycle([int]$i,[bool]$conflict) {
    Quick 'field010.md'
    Check-Body $old
    $extra="wind$($random.Next(100,999))"
    if($conflict){
        $outside='Z'+$old.Substring(1)
        [IO.File]::WriteAllText($path,$outside)
        Start-Sleep -Seconds 3
    }
    Send-Keys $extra
    if($conflict){
        Send-Keys '^s'
        Send-Keys '^w'
        Wait-Check 'conflict' {
            $r=Get-ChildItem $config -Filter draft.json -Recurse|Select-Object -First 1
            $r -and ((Read-SmokeSnapshot $r.FullName)|ConvertFrom-Json).draft.text -ceq ($old+$extra)
        }
        Active 'field010.md'
        if([IO.File]::ReadAllText($path) -cne $outside){throw 'external overwrite'}
        Write-Observation 'preserved' @{hash=(Get-FileHash $path).Hash;token=$extra}
        [IO.File]::WriteAllText($path,$old)
    }
    Save-Check ($old+$extra)
    Send-Keys '^z'
    Save-Check $old
    Check-Body $old
    Send-Keys '^w'
    Active $names[9]
    Write-Observation 'roundtrip' @{i=$i;token=$extra;conflict=$conflict;hash=(Get-FileHash $path).Hash}
}
