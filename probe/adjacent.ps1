# Required controls on disposable sibling volumes, using the same launch and UI helpers.
function Read-Progress {
    $log=Get-ChildItem -Path "$install/data/logs/nxmd-*-$($proc.Id).log"
    if($log){return Read-SmokeSnapshot $log.FullName}
}
function Wait-Expanded([string[]]$paths){
    Wait-Check 'published folder expansion' {
        $raw=Read-SmokeSnapshot $session
        if(!$raw){return $false}
        $s=$raw|ConvertFrom-Json
        $record=$s.vault.explorer
        if($record.Count -ne 1 -or $record[0].root -cne $vault -or $record[0].expanded.Count -ne $paths.Count){return $false}
        foreach($key in $paths){
            # Windows paths compare by component. The typed "/" and the
            # catalog's "\" are equivalent. Keep exact case and every name.
            $observed=@($record[0].expanded | ForEach-Object { $_.Replace('/','\') })
            if($observed -cnotcontains $key){return $false}
        }
        return $true
    }
    Write-Observation expanded (Get-Content -Raw -LiteralPath $session|ConvertFrom-Json)
}
function Confirm-OnlyTab([string]$leaf){
    $s=Get-Content -Raw -LiteralPath $session|ConvertFrom-Json
    Write-Observation closed $s
    if($s.version -ne 5 -or $s.vault.current -cne $vault -or $s.tabs.Count -ne 1 -or $s.tabs[0] -cne $leaf -or $s.active -ne 0){throw 'Wrong persisted tab'}
    if(@(Get-ChildItem -Path "$config/recovery-v1/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Unexpected recovery slot'}
}

function Test-LongRename {
    $script:step='open long rename trial'
    Start-App
    Confirm-Text $first
    Confirm-Catalog 1 0
    $old='Start'
    foreach($item in @(
        @{name='Long title for a multilingual note 東京';label='first'},
        @{name='Long renamed note 東京';label='second'}
    )){
        $stem=$item.name
        $script:step=$item.label+'-F2'
        if($stem.Length -le 15){throw 'Expected long stem'}
        $before=[regex]::Matches((Read-Progress),'Explorer catalog .* ready=true unreadable=0 rows=1 expanded=0').Count
        Send-Keys '^+e'
        Send-Keys '{HOME}'
        Send-Keys '{F2}'
        # The field must already own the right note, even on the second rename.
        Confirm-Text $old
        Submit-Name $stem $item.label
        Confirm-Bytes "$vault\$stem.md" $first
        if((Test-Path -LiteralPath "$vault\$old.md") -or @(Get-ChildItem -LiteralPath $vault -Force).Count -ne 1){throw 'Unexpected physical rename result'}
        Wait-Check 'refreshed single note catalog' {
            [regex]::Matches((Read-Progress),'Explorer catalog .* ready=true unreadable=0 rows=1 expanded=0').Count -gt $before
        }
        $old=$stem
    }
    $script:step='save through new binding'
    Set-FieldText $changed
    Confirm-Text $changed
    Send-Keys '^s'
    Confirm-Bytes "$vault\$old.md" $changed
    Stop-NativeApp
    Confirm-OnlyTab "$old.md"
    $script:step='unseeded long rename restart'
    Start-App
    Confirm-Text $changed
    Confirm-Catalog 1 0
    Save-Frame 'restored'
    Confirm-Bytes "$vault\$old.md" $changed
    Stop-NativeApp
    Confirm-OnlyTab "$old.md"
}

function Test-FolderMove {
    $script:step='open folder trial'
    $source='00Source'
    $parent='zzTarget'
    $stem='53. Studio Notes 東京'
    $leaf='Proof.md'
    $bytes="Unopened child 東京`r`n"
    $null=New-Item -ItemType Directory -Path "$vault\$source"
    $null=New-Item -ItemType Directory -Path "$vault\$parent"
    [IO.File]::WriteAllText("$vault\$source\$leaf",$bytes)
    Start-App
    Confirm-Text $first
    Confirm-Catalog 3 0
    Send-Keys '^+e'
    Send-Keys '{HOME}'
    Send-Keys '{RIGHT}'
    Wait-Expanded @($source)
    Save-Frame 'source'
    $script:step='move folder to new parent'
    Send-Keys '^m'
    Confirm-Text $source
    Submit-Name "$parent/$stem" 'move'
    Wait-Check 'rebind after folder move' { (Read-Progress) -match 'Explorer folder 00Source -> zzTarget' } 15
    Confirm-Bytes "$vault\$parent\$stem\$leaf" $bytes
    Confirm-Bytes "$vault\$heading" $first
    if(Test-Path -LiteralPath "$vault\$source"){throw 'Source directory remains'}
    Wait-Expanded @($parent,"$parent\$stem")
    Confirm-Catalog 4 2
    Save-Frame 'moved'
    Stop-NativeApp
    Confirm-OnlyTab $heading
    $script:step='unseeded folder move restart'
    Start-App
    Confirm-Text $first
    Confirm-Catalog 4 2
    Wait-Expanded @($parent,"$parent\$stem")
    Save-Frame 'restored'
    Confirm-Bytes "$vault\$parent\$stem\$leaf" $bytes
    Confirm-Bytes "$vault\$heading" $first
    Stop-NativeApp
    Confirm-OnlyTab $heading
}
