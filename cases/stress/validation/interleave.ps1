# Complement the seeded stream with directed ownership boundaries.
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/helpers.ps1"
$eol="`r`n"
$list="1. Field **trip** Tokyo 東京`r`n    - walk 站`r`n        * [ ] Task alpha Beta`r`n"
$first="Riverside market`r`n`r`nMorning train`r`n`r`nEast-facing rooms`r`n`r`n"
$table=@(
        '# Trail survey',
        'North approach · 12 October',
        '',
        '<!-- table:grid cols=160,156,138 -->',
        '| Station | Elevation | Route |',
        '| :-- | --: | :-- |',
        '| Pine saddle | 1,840 m | North path |',
        '| East pass | 2,165 m | Upper trail |',
        '| Summit | 3,002 m | Main route |'
) -join $eol
$media="# Scene`r`n`r`n![[Beacon.gif]]`r`n`r`n![Orbit](Orbit.webp)`r`n`r`nWeather"
function Setup([string[]]$paths,[string[]]$bodies,[string[]]$recents=@($vault)){
    if($paths.Count -ne $bodies.Count){throw 'Bad fixture cardinality'}
    $script:contents=[ordered]@{}
    $script:icons=[ordered]@{}
    foreach($name in 'Beacon.gif','Orbit.webp'){
        Copy-Item "$PSScriptRoot/$name" $vault
        $icons[$name]=Read-SmokeSnapshot "$vault/$name" -Hash
    }
    for($i=0;$i -lt $paths.Count;$i++){
        [IO.File]::WriteAllText("$vault/$($paths[$i])",$bodies[$i])
        $contents[$paths[$i]]=$bodies[$i]
    }
    New-Session $paths $recents
    Start-Subject
    Require-Session $paths 0
}
function Ensure-Sources([string]$stage){
    $w=[ordered]@{}
    foreach($path in $contents.Keys){
        Require-Disk "$vault/$path" $contents[$path]
        $w[$path]=Get-Sha $contents[$path]
    }
    foreach($file in $icons.Keys){
        if($icons[$file] -cne (Read-SmokeSnapshot "$vault/$file" -Hash)){throw "Attachment $file changed"}
    }
    Require-None
    Write-Observation "verified-$stage" @{disk=$w;media=$icons;state=Read-Session}
}
function Test-Blocks {
    $paths=@('Track.md','Scene.md','Times.md','Plan.md')
    $source=$first+($list*1200)
    Setup $paths @($source,$media,$table,"# Plan${eol}TODO")
    Check-Copy $source
    Input-Key '^{HOME}' 260
    Move-Aside
    Save-Frame '01-prose'
    $rows=Paragraphs
    Input-Key '{F5}' 10
    Drag-Block $true
    Check-Copy $source
    Save-Bytes "$vault/Track.md" $source
    Save-Frame '04-cancelled'
    Input-Key '^{HOME}' 250
    Drag-Block $false
    $moved=$source.Replace("Riverside market$eol$eol"+"Morning train","Morning train$eol$eol"+"Riverside market")
    Check-Copy $moved
    Save-Bytes "$vault/Track.md" $moved
    Input-Key '^{TAB}' 335
    Require-Session $paths 1
    Save-Frame '05-animation'
    Open-Settings
    Invoke-Panel 425 138
    Assert-Pixel '343434' ($left+127) ($top+65)
    Save-Frame '06-live'
    Input-Key '{ESC}' 240
    Check-Copy $media
    Input-Key '^+{TAB}' 120
    Input-Key '^z'
    Check-Copy $source
    Save-Bytes "$vault/Track.md" $source
    Ensure-Sources 'undo'
    # Last block is a list row. Use Ctrl+End to reach the trailing blank,
    # add a nested task, split it, and confirm the exact prefix.
    Input-Key '^{END}';Paste-Literal '    - [x] rehearsal'
    Input-Key '{ENTER}';Input-Key 'later'
    $modified=$source+'    - [x] rehearsal'+$eol+'    - [ ] later'
    Check-Copy $modified
    Save-Bytes "$vault/Track.md" $modified
    $contents['Track.md']=$modified
    if(Test-Path $prefs){throw 'Cancelled changes persisted'}
    Ensure-Sources 'list'
    Stop-Subject
}
function Test-Bulk {
    $paths=@('Calendar.md','Scene.md','Plan.md','Next.md')
    Setup $paths @($table,$media,'Plan','Next')
    Send-Keys '^{TAB}'
    Check-Copy $media
    Input-Key '^{END}';Paste-Literal "δ"
    $contents['Scene.md']=$media+'δ'
    Input-Key '^+{PGDN}' 100
    $paths=@('Calendar.md','Plan.md','Scene.md','Next.md')
    Require-Session $paths 2
    Input-Key '^{TAB}' 40
    Input-Key '^{END}';Paste-Literal '[]'
    $contents['Next.md']='Next[]'
    Input-Key '^{TAB}' 40
    Input-Key '^+f' 100
    Input-Key 'name'
    Input-Key '{ESC}' 50
    Send-Keys '%+t'
    Save-Frame 'menu'
    Send-Keys '{HOME}{DOWN}{ENTER}'
    Require-Session @('Calendar.md') 0
    Ensure-Sources 'bulk'
    foreach($i in 1,2,3) {
        Input-Key '^+t' 150
        Require-Session $paths[0..$i] $i
        Check-Copy $contents[$paths[$i]]
    }
    Ensure-Sources 'reopen'
    Save-Frame 'reopened'
    Stop-Subject
}
function Test-Table {
    $paths=@('Trail.md','Scene.md','Next.md')
    $source=$table+$eol+$eol+($list*200)
    Setup $paths @($source,$media,'Next')
    Save-Frame '01-grid'
    $grid=Read-Grid '01-grid'
    $divider=$grid.x[1]
    $rowY=[int](($grid.y[2]+$grid.y[3])/2)
    Set-TablePointer $divider $rowY
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try{
        foreach($delta in 8,16,24,32,40){
            Point-Block ($divider+$delta) $rowY
            if($delta -eq 16) {
                # Signed wheel detent while the column grips a drag.
                [S5Gui]::mouse_event(0x20a,0,0,-120,[UIntPtr]::Zero)
            }
        }
    }finally{ [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    Input-Key '^s' 140
    Save-Frame '02-drag'
    $next=Read-SmokeSnapshot "$vault/Trail.md"
    if($next -notmatch 'table:grid cols=(\d+),156,138 '){throw 'Divider metadata unrecognized'}
    $actual=[int]$Matches[1]
    if($actual -lt 188 -or $actual -gt 202){throw "Unexpected drag size $actual"}
    $adjusted=$source.Replace('cols=160,',"cols=$actual,")
    Check-Copy $adjusted
    Save-Bytes "$vault/Trail.md" $adjusted
    Input-Key '^{HOME}' 250
    Set-TablePointer 6 ($client.Height-12)
    Save-Frame '03-resized'
    $after=Read-Grid '03-resized' $actual
    Input-Key '^z'
    Save-Bytes "$vault/Trail.md" $source
    Input-Key '^{HOME}' 240
    Save-Frame '04-undone'
    $undo=Read-Grid '04-undone'
    $rowX=$undo.x[0]-11
    Set-TablePointer ($rowX+80) $rowY
    Set-TablePointer $rowX $rowY
    Save-Frame '05-target'
    Assert-Handle '05-target' $rowX $rowY
    Invoke-TableClick $rowX $rowY
    Invoke-TableClick ($rowX+80) ($rowY+11+30+25+12)
    $added=$source.Replace('| Summit |',"|  |  |  |`r`n| Summit |")
    Save-Bytes "$vault/Trail.md" $added
    Input-Key '^z'
    Check-Copy $source
    Save-Bytes "$vault/Trail.md" $source
    Ensure-Sources 'row'
    Stop-Subject
}

function Test-Folders {
    $paths=@('Track.md','Scene.md','Times.md')
    [void](New-Item -ItemType Directory "$vault/00Draft/hidden/deep" -Force)
    [void](New-Item -ItemType Directory "$vault/Target")
    $kid="# One`r`n`r`n![[Beacon.gif]]"
    [IO.File]::WriteAllText("$vault/00Draft/hidden/deep/One.md",$kid)
    Copy-Item "$PSScriptRoot/Beacon.gif" "$vault/00Draft/hidden/deep"
    Setup $paths @('Track',$media,$table)
    # A refused existing target between two successful actions.
    $old='00Draft'
    $i=0
    foreach($goal in '01書稿','Target','Target/船'){
        $i++
        $attempt=if($i -eq 1){'{F2}'}else{'^m'}
        Input-Key '{F5}' 70
        Invoke-FolderEntry $attempt $goal "proposal$i"
        if($i -eq 2){
            Wait-Check 'visible collision refusal' {
                @(Get-ChildItem "$install/data/logs" -File -Filter '*.log' | Where-Object {
                     (Read-SmokeSnapshot $_.FullName) -match 'Folder action: A file or folder already has that name'
                }).Count -gt 0
            }
            if(@(Get-ChildItem -LiteralPath "$vault/Target" -Force).Count){throw 'Unexpected contents'}
            Save-Frame 'collision'
            Input-Key '{ESC}' 180
        }else{
            Wait-Check "moved to $goal" {!(Test-Path "$vault/$old") -and (Test-Path "$vault/$goal/hidden/deep/One.md")}
            $old=$goal
        }
        Require-Disk "$vault/$old/hidden/deep/One.md" $kid
        if((Read-SmokeSnapshot "$vault/$old/hidden/deep/Beacon.gif" -Hash) -ne $icons['Beacon.gif']){throw 'Wrong nested GIF'}
        Ensure-Sources "tree-$i"
        Require-Session $paths 0
    }
    Save-Frame 'done'
    Stop-Subject
}
function Test-Vaults {
    $second=(New-Item -ItemType Directory "$scratch/Second").FullName
    foreach($i in 0..14999){[IO.File]::WriteAllText("$second/Entry$i.md","Request $i`r`n`r`n- Note")}
    [IO.File]::WriteAllText("$second/Breadcrumb.md",'foreign')
    $paths=@('Breadcrumb.md','Scene.md')
    Setup $paths @('local',$media) @($vault,$second)
    Check-Copy 'local'
    Input-Key '^{TAB}' 20
    # Rapid recent-vault pairs, no picker and no pre-wait for catalog readiness.
    $i=0
    foreach($destination in $second,$vault,$second,$vault,$second,$vault){
        $i++
        $watch=[Diagnostics.Stopwatch]::StartNew()
        Input-Key '^+o' 70
        Input-Key '{ENTER}' 0
        Wait-Check 'correct workspace and no stale tab' {
            $s=Read-Session
            $s.vault.current -ceq $destination -and $s.recent[0] -ceq $destination -and $s.tabs.Count -eq 0
        }
        Write-Observation "switch-$i" @{elapsedMs=$watch.Elapsed.TotalMilliseconds;session=Read-Session}
        if($i -in 5,6){
            $word=if($i -eq 5){'foreign'}else{'local'}
            Input-Key '^p' 180
            Input-Key 'breadcrumb' 1800
            Save-Frame "quick-$i"
            Input-Key '{ENTER}' 80
            Wait-Check "exact destination $i" {
                $s=Read-Session
                $s.vault.current -ceq $destination -and $s.tabs.Count -eq 1 -and $s.tabs[0] -ceq 'Breadcrumb.md'
            }
            Check-Copy $word
        }
    }
    Require-Disk "$second/Breadcrumb.md" 'foreign'
    Require-Session @('Breadcrumb.md') 0
    Ensure-Sources 'lifetime'
    Stop-Subject
}
function Test-IME {
    if($env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Expected disposable VM'}
    # Same disposable user-only profile activation as the integrated package workflow.
    # No extra Windows capability installation.
    $before=@((Get-WinUserLanguageList).LanguageTag)
    $languages = Get-WinUserLanguageList
    if (!($languages | Where-Object { $_.LanguageTag -match '^ja(-|$)' })) { $languages.Add('ja-JP') }
    Set-WinUserLanguageList -LanguageList $languages -Force
    $profile = (Get-WinUserLanguageList | Where-Object { $_.LanguageTag -match '^ja(-|$)' }).InputMethodTips | Select-Object -First 1
    if ($profile) { Set-WinDefaultInputMethodOverride -InputTip $profile }
    Get-WinUserLanguageList | Format-List LanguageTag, InputMethodTips
    Start-Process ctfmon.exe
    Write-Observation 'languages' @{initial=$before;enabled=@((Get-WinUserLanguageList).LanguageTag);ime=$profile}

    $paths=@('Scene.md','Trail.md')
    Setup $paths @($media,$table)
    Check-Copy $media
    $mainWindow=$hwnd
    $resultDir=$out
    $note="$vault/Scene.md"
    . "$PSScriptRoot/ime.ps1"
    Enable-JapaneseInput
    Select-ImeFixture $media
    Type-Ka
    $record.paused=Read-ImeEvidence
    Record-Ime
    Save-Frame 'preedit'
    Ensure-Sources 'preedit'
    [ImeProbe]::Key(0x1b);Start-Sleep -Milliseconds 180;[ImeProbe]::Key(0x1b)
    Start-Sleep -Milliseconds 1300
    Check-Copy $media -Current
    Ensure-Sources 'cancel'
    Type-Ka
    [ImeProbe]::Key(0x0d)
    Start-Sleep -Milliseconds 1700
    $contents['Scene.md']='か'
    Ensure-Sources 'commit'
    $record.committed=Read-ImeEvidence
    Input-Key '^{TAB}' 130
    Check-Copy $table
    Input-Key '^+{TAB}' 180
    Input-Key '^z'
    Check-Copy $media
    Save-Bytes $note $media
    $contents['Scene.md']=$media
    Ensure-Sources 'undo'
    Save-Frame 'resumed'
    $record.status='PASS'
    $record.reason='Japanese composition cancellation, commit and Undo across a tab switch'
    Record-Ime
    Stop-Subject
}
$env:NXMD_DIAGNOSTICS='verbose'
$results=[ordered]@{}
$planned=@('tables','ime','blocks','bulk','folders','vaults')
foreach($part in $planned){
    New-Isolate $part
    Write-Host "Running $part"
    $s=[ordered]@{status='INCOMPLETE'}
    $script:queued=$null
    $results[$part]=$s
    try {
        switch($case) {
            'blocks' {Test-Blocks}
            'bulk' {Test-Bulk}
            'tables' {Test-Table}
            'folders' {Test-Folders}
            'vaults' {Test-Vaults}
            'ime' {Test-IME}
            default {throw 'No matching suite'}
        }
        if($proc -and !$proc.HasExited){throw 'Unretired PID'}
        $s.status='PASS'
    }catch{
        $s.status='FAILED';$s.message=$_.Exception.Message;$s.at=$_.ScriptStackTrace
        Write-Host "$part $($s.message)"
    }finally{
        Save-Diagnostics
        Copy-Item -Recurse -LiteralPath $vault -Destination "$out/final-vault"
        $results|ConvertTo-Json -Depth 7|Set-Content "$report/summary.json"
    }
}
foreach($entry in $results.Keys){if($results[$entry].status -ne 'PASS'){throw "$entry failed"}}
