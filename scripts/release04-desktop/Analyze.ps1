# Compatible with Windows PowerShell 5.1. Streaming input, no Python dependencies.
function Test-Boundary($op, [string]$path, [string]$detail, [string]$data, [string]$vault) {
    if ($op -match '^Reg') {
        if ($op -eq 'RegSetInfoKey' -and $detail.Contains('KeySetHandleTagsInformation')) {return 'tag'}
        if ($op -eq 'RegSetValue' -and $path -match '^HKLM\\(SYSTEM\\CurrentControlSet\\Services\\bam\\State\\UserSettings|SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications\\Data)\\') {return 'windows'}
        return 'unclassified'
    }
    if ($op -eq 'WriteFile' -and $path -match '^[a-z]:\\\$(LogFile|Mft)$') {return 'ntfs'}
    if ($path -notmatch '^[A-Za-z]:\\' -or $path.Substring(2) -match '[:/]|(^|\\)\.{1,2}(\\|$)|[. ](\\|$)') {return 'unclassified'}
    foreach ($pair in @(@('data',$data),@('vault',$vault))) {
        if ($path -eq $pair[1] -or $path.StartsWith($pair[1]+'\',[StringComparison]::OrdinalIgnoreCase)) {return $pair[0]}
    }
    return 'unclassified'
}

function Measure-Trace($folder,$spec) {
    $total=[Live]::EventCount((Join-Path $folder 'fixture.pml'))
    [Live]::CheckCsv((Join-Path $folder 'fixture.csv'),$total)
    $counts=[ordered]@{format='PML v9 x64 / UTF-8 CSV';pml=$total;csv=0;productRows=0;dataWrites=0;vaultWrites=0;unclassified=0;boundaries=@{};witnesses=@{}}
    $actors=@{}
    foreach ($a in $spec.actors) {
        $key=[string]$a.id
        if ($actors.ContainsKey($key)) {throw 'PID reuse in capture'}
        $actors[$key]=$a
        $counts.witnesses[$a.role]=@{start=0;exit=0;files=@(0,0,0);registry=0;rename=0}
    }
    $issues=New-Object 'System.Collections.Generic.List[string]'
    $out=New-Object 'System.Collections.Generic.List[object]'
    $writes='^(WriteFile|Set.*File|Set.*Volume|SetDisposition|SetRename|SetLink|SetSecurity|SetEA|Reg(Set|Create|Delete|Rename|Load|UnLoad|Restore|Replace|Save|Flush)|FlushBuffersFile|DeleteFile|CreateHardLink)'
    Import-Csv -Encoding UTF8 -LiteralPath (Join-Path $folder 'fixture.csv') | ForEach-Object {
        $counts.csv++
        $row=$_
        if ($row.PID -notmatch '^\d+$' -or !$row.Operation) {throw 'Invalid exported identity or operation'}
        $actor=$actors[[string]$row.PID]
        if ($row.Operation -match 'Events? (Lost|Dropped)|^(Dropped|Lost) Events?') {throw 'Capture reports event loss'}
        if ($null -ne $actor) {
            $r=$counts.witnesses[$actor.role]
            $op=$row.Operation; $path=$row.Path; $detail=$row.Detail
            if ($row.'Process Name' -ine $actor.image) {throw 'Witness or product PID reused by another image'}
            if ($op -eq 'Process Start') {
                if ($r.start -or $row.Result -ne 'SUCCESS' -or $detail.IndexOf($actor.exe,[StringComparison]::OrdinalIgnoreCase) -lt 0) {throw 'Missing unique process identity'}
                $r.start=$counts.csv
            }
            if ($op -eq 'Process Exit') {
                if ($r.exit -or $row.Result -ne 'SUCCESS' -or $detail -notmatch '^Exit Status: 0(,|$)') {throw 'Unclean or duplicate process exit'}
                $r.exit=$counts.csv
            }
            $live=($r.start -gt 0 -and !$r.exit)
            if ($actor.role -ne 'product') {
                if ($live -and $row.Result -eq 'SUCCESS') {
                    if ($op -eq 'WriteFile') {
                        for ($k=0;$k -lt 3;$k++) {
                            if ($path -ieq $actor.files[$k]) { $r.files[$k]++ }
                        }
                    }
                    if ($op -match '^SetRename' -and $path -ieq $actor.renameFrom -and
                        $detail -match 'FileName: (.+)$' -and $Matches[1] -ieq $actor.renameTo) { $r.rename++ }
                    if ($op -eq 'RegSetValue' -and $path -ieq ('HKCU\'+$actor.reg+'\denied')) { $r.registry++ }
                }
            } else {
                $counts.productRows++
                $create=($op -eq 'CreateFile' -and $detail -match '(Disposition: (Create|OpenIf|Overwrite|Supersede)|Delete On Close|OpenResult: (Created|Overwritten|Superseded))')
                $control=($op -eq 'FileSystemControl' -and $detail -notmatch '^Control: FSCTL_(GET_|QUERY_|IS_)')
                if ($op -match $writes -or $create -or $control) {
                    $out.Add($row)
                    if ($row.Result -eq 'SUCCESS') {
                        $paths=@($path)
                        if ($op -match '^Set(Rename|Link)|^CreateHardLink') {
                            if ($detail -match 'FileName: (.+)$') { $paths+=$Matches[1] } else { $paths+='' }
                        }
                        foreach ($p in $paths) {
                            $class=Test-Boundary $op $p $detail $spec.data $spec.vault
                            $counts.boundaries[$class]++
                            if ($class -eq 'unclassified') { $counts.unclassified++ }
                            if ($op -eq 'WriteFile' -and $class -in 'data','vault') {
                                if (!$live) { throw 'Application payload outside process lifetime' }
                                $counts[$class+'Writes']++
                            }
                        }
                    }
                }
            }
        }
    }
    if ($out.Count) { $out | Export-Csv -NoTypeInformation -Encoding UTF8 -LiteralPath (Join-Path $folder 'monitor-writes.csv') }
    if (!$total -or $total -ne $counts.csv) { $issues.Add('PML and CSV count mismatch or empty capture') }
    $last=0
    $expected=if ($spec.kind -eq 'qualification') {'qualify'} else {'before,product,after'}
    if (($spec.actors.role -join ',') -cne $expected) { $issues.Add('Wrong phase list') }
    foreach ($a in $spec.actors) {
        $r=$counts.witnesses[$a.role]
        if ($r.start -le $last -or $r.exit -le $r.start) { $issues.Add("Missing or unordered process bounds for $($a.role)") }
        $last=$r.exit
        if ($a.role -ne 'product') {
            if ($r.files -contains 0 -or !$r.registry -or !$r.rename) { $issues.Add("Incomplete file, rename or registry witness for $($a.role)") }
        } elseif (!$counts.dataWrites -or !$counts.vaultWrites -or $counts.unclassified) {
            $issues.Add('Missing positive payload or unattributed mutation')
        }
    }
    $counts.issues=$issues.ToArray()
    $counts | ConvertTo-Json -Depth 7 | Set-Content -Encoding UTF8 (Join-Path $folder 'destinations.json')
    if ($issues.Count) { throw ($issues -join ', ') }
    return $counts
}
