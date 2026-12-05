# Runs inside the existing disposable native fixture, reusing its capture and input primitives.
$mode=$env:FIND_IA_CELL
if ($mode -in 'idle','cycles') {
    $samples=@()
    # Both processes warm the same search path before the matched idle/activity split.
    for($i=0;$i -le 72;$i++){
        if($i -le 3 -or $mode -eq 'cycles'){
            Key '^f';PasteFind 'S42Needle';Ink 'first'
            Key '{ENTER}';Ink 'second';Key '{ESC}';Ink 'empty'
        }else{Start-Sleep -Milliseconds 500}
        if($i -in 3,15,27,39,51,63,72){
            Start-Sleep -Seconds 2
            $samples+=Res $i
            if((Get-FileHash $note).Hash -cne $before){throw 'source changed'}
            $samples | ConvertTo-Json | Set-Content (Join-Path $resultDir 'samples.json')
        }
    }
    Start-Sleep -Seconds 10
    $samples+=Res 73
    $samples | ConvertTo-Json | Set-Content (Join-Path $resultDir 'samples.json')
    return
}
function Shot([string]$n){$b=Capture-Images "$n.png";$b.Dispose()}
function Copy-Equals([string]$expected){
    [Windows.Forms.Clipboard]::SetText('sentinel-ia');Key '^c'
    Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq $expected } 'wrong focus, selection or clipboard bytes'
}
if($mode -eq 'marker'){
    Key '^{HOME}';Key '^f';PasteFind '**';Start-Sleep -Milliseconds 500;Shot 'hidden'
    [NativeSmoke]::Click($mainWindow,337,157);Key '^{HOME}';Key '{DOWN}';Key '{HOME}'
    Start-Sleep -Milliseconds 500;Shot 'revealed'
    Key '^{HOME}';Start-Sleep -Milliseconds 500;Shot 'hidden-again'
    if((Get-FileHash $note).Hash -cne $before){throw 'Source changed during projection switch'}
    return
}
if($mode -in 'scroll','range','conflict','lifetime'){
    function Receipt([string]$m){$m | Add-Content (Join-Path $resultDir 'checks.txt')}
    function ActivePath {
        $raw=Read-SmokeSnapshot (Join-Path $config 'session.json')
        if($raw){$s=$raw|ConvertFrom-Json;if($s.tabs.Count){return $s.tabs[$s.active]}}
        return ''
    }
    function Switch-Note([string]$path){
        Key '^p';PasteFind $path;Start-Sleep -Milliseconds 400;Key '{ENTER}'
        Wait-ImageCondition { (ActivePath) -ceq $path } "Failed to activate $path"
        Receipt "Session active=$path"
    }
    if ($mode -eq 'scroll'){
        Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class ProbePointer {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
}
'@
        Key '^{HOME}';Key '+{RIGHT 5}';Copy-Equals 'First'
        Key '^f';PasteFind 'FindAlpha';Start-Sleep -Milliseconds 500;Shot 'reference'
        $screen=[NativeSmoke]::ScreenPoint($mainWindow,450,210)
        [void][ProbePointer]::SetCursorPos($screen[0],$screen[1])
        foreach ($step in @(@('mid',2,'{ENTER}','+{ENTER}'),@('right',40,'+{ENTER}','{ENTER}'),@('left',-80,'{ENTER}','+{ENTER}'))){
            foreach($i in 1..([Math]::Abs($step[1]))){
                $wheel=[int](120*[Math]::Sign($step[1]))
                [void][NativeSmoke]::SendMessage($mainWindow,0x20e,[IntPtr]($wheel -shl 16),[IntPtr](($screen[1] -shl 16) -bor $screen[0]))
            }
            Start-Sleep -Milliseconds 500;Shot ("before-"+$step[0])
            Key $step[2];Start-Sleep -Milliseconds 500;Shot ("after-"+$step[0])
            Key '^a';Copy-Equals 'FindAlpha';Key $step[3];Start-Sleep -Milliseconds 500
        }
        Key '{ESC}';Copy-Equals 'First'
        if ((Get-FileHash $note).Hash -cne $before){throw 'Search changed bytes'}
        Receipt 'Original First selection, focused query clipboard and source hash intact'
        return
    }
    Key '^{HOME}';Key '^f';PasteFind 'FindAlpha';Ink 'any';Shot 'ordinary'
    if($mode -eq 'range'){
        Key '{ENTER}';Start-Sleep -Milliseconds 800;Shot 'far'
        Key '+{ENTER}';Ink 'any';Shot 'reverse'
        if((Get-FileHash $note).Hash -cne $before){throw 'Source changed after reveal'}
        # Refocus the first column by searching it, then jump backwards from the
        # prose reference. Check the field itself still owns the native focus.
        PasteFind 'one';Start-Sleep -Milliseconds 450;Shot 'left-column'
        PasteFind 'FindAlpha';Start-Sleep -Milliseconds 450;Shot 'restored-first'
        Key '+{ENTER}';Start-Sleep -Milliseconds 600;Shot 'backward-far'
        Key '^a';Copy-Equals 'FindAlpha'
        [void][FindFrame]::MoveWindow($mainWindow,0,0,645,530,$true)
        PasteFind 'one';Start-Sleep -Milliseconds 500;Shot 'narrow-left'
        PasteFind 'FindAlpha';Start-Sleep -Milliseconds 500;Shot 'narrow-first'
        Key '{ENTER}';Start-Sleep -Milliseconds 500;Shot 'narrow-far'
        Key '{ESC}';Key '^a';Copy-Equals $text
        if((Get-FileHash $note).Hash -cne $before){throw 'Source changed after reverse/resize'}
        Receipt 'Frames captured with initially collapsed selection. Review painted glyphs for actual visibility.'
    }elseif($mode -eq 'lifetime'){
        Switch-Note 'Other.md';Key '^a';Copy-Equals 'Different tab.'
        Switch-Note 'Smoke.md';Key '^f';PasteFind 'FindAlpha';Ink 'any';Switch-Note 'Pic.png'
        Key '^f';Start-Sleep -Milliseconds 300;Shot 'image'
        Switch-Note 'Smoke.md';Key '^a';Copy-Equals $text;Key '^{HOME}'
        Key '^f';PasteFind 'FindAlpha';Ink 'any'
        [NativeSmoke]::RightClick($mainWindow,80,179)
        Start-Sleep -Milliseconds 250;[NativeSmoke]::Click($mainWindow,120,232)
        $dlg=Wait-Dialog;Wait-SmokeForeground $dlg
        Wait-ImageCondition { [NativeSmoke]::GetDlgItem($dlg,1) -ne [IntPtr]::Zero } 'Missing move picker'
        $moved=Join-Path $vault.FullName 'Moved.md';Select-Path $moved
        Wait-ImageCondition { (ActivePath) -ceq 'Moved.md' -and (Test-Path $moved) } 'Move target was not installed'
        if ((Test-Path $note) -or (Get-FileHash $moved).Hash -cne $before){throw 'Move changed bytes or left old path'}
        $note=$moved
        Key '^a';Copy-Equals $text;Key '^{HOME}';Receipt 'Actual move, exact source and focused editor clipboard'
        Key '^f';PasteFind 'FindAlpha';Ink 'any'
        $other=New-Item -ItemType Directory -Path (Join-Path $root 'OtherVault')
        [IO.File]::WriteAllText((Join-Path $other.FullName 'Other.md'),'New vault note')
        Open-Dialog '^o';Select-Path $other.FullName $true
        Switch-Note 'Other.md';Key '^a';Copy-Equals 'New vault note'
        if((Get-FileHash $note).Hash -cne $before){throw 'Source changed during lifetime transitions'}
        Receipt 'Exact source, focused clipboard, vault replacement and new note verified'
    }else{
        Key '{ESC}';Key '^{END}';Key 'x'
        Wait-SavedText $note ($text+'x') 'edit'
        Key '^f';PasteFind 'FindAlpha';Ink 'any'
        [NativeSmoke]::Click($mainWindow,345,135)
        Key '^z';Wait-SavedText $note $text 'undo with Find open'
        Key '^y';Wait-SavedText $note ($text+'x') 'redo with Find open'
        Key '{ESC}';Key '^{END}'
        $external='External 版本'
        [IO.File]::WriteAllText($note,$external,[Text.UTF8Encoding]::new($false))
        [Windows.Forms.Clipboard]::SetText('UniqueLive');Key '^v'
        $dirty=$text+'xUniqueLive'
        function Drafts { @(Get-ChildItem (Join-Path $config 'recovery-v1') -Filter draft.json -Recurse | ForEach-Object { if((Get-Content $_ -Raw | ConvertFrom-Json).draft.text -ceq $dirty){$_} }) }
        Wait-ImageCondition { @(Drafts).Count -eq 1 } 'Exact conflicted live bytes unavailable'
        $d=@(Drafts)[0];$dh=(Get-FileHash $d.FullName).Hash
        Key '^f';PasteFind 'UniqueLive';Ink 'any'
        PasteFind $external;Ink 'empty';Key '{ESC}';Key '^a';Copy-Equals $dirty
        if([IO.File]::ReadAllText($note) -cne $external -or (Get-FileHash $d.FullName).Hash -cne $dh){throw 'Find changed conflict or recovery'}
        Receipt "Undo/Redo saved bytes, committed dirty search, disk-only exclusion, exact editor clipboard and checkpoint hash $dh"
    }
    return
}
Key '^a';Copy-Equals $text
if($mode -eq 'narrow'){[void][FindFrame]::MoveWindow($mainWindow,0,0,640,520,$true)}
Key '^f';Key 'FindAlpha'
Start-Sleep -Milliseconds 700
Shot 'first-formatted';Key '^a';Copy-Equals 'FindAlpha'
Key '{ENTER}';Start-Sleep -Milliseconds 700;Shot 'overflow-forward'
Key '+{ENTER}';Start-Sleep -Milliseconds 700;Shot 'wrapped-reverse'
PasteFind '---';Start-Sleep -Milliseconds 700;Shot 'hidden'
PasteFind ('no-match-'*80);Start-Sleep -Milliseconds 600;Shot 'long-absent'
Key '{ESC}';Copy-Equals $text
if((Get-FileHash $note).Hash -cne $before){throw 'Search changed on-disk bytes'}
'PASS exact initial and restored selections, immediate typing/copy, exact disk bytes. Frames require independent visual inspection.' | Set-Content (Join-Path $resultDir 'interaction.txt')
