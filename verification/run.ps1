param([Parameter(Mandatory)][ValidateSet('cold','warm','choice','narrow','ime','retention','prompt','transfer','replace','switching','recovery','interrupted','journal','identity','parallel','paired','cycles','quiet','lifecycle','launches')][string]$Case)
$ErrorActionPreference='Stop'
if(!$IsWindows -or !$env:RUNNER_TEMP -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows STA required'}
. ./verification/desktop.ps1
. ./scripts/windows-snapshot.ps1
$out=(New-Item -ItemType Directory -Path "results/$case").FullName
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$children=[Collections.Generic.List[Diagnostics.Process]]::new()
$clock=[Diagnostics.Stopwatch]::StartNew()
$first="In the vault — 東京"
$second="Loose guitar — Straße — Καλημέρα`r`nAnother **verse** and a [link](Sibling.md)"
$work=if($env:TRACK -match 'external'){
    if($env:NXMD_TRIAL -cne 'R:\Disposable'){throw 'Expected isolated drive'}
    $env:NXMD_TRIAL
}else{$scratch}
$vault=(New-Item -Type Directory "$work\Writing").FullName
$outside=(New-Item -Type Directory "$work\Other files").FullName
$note="$vault\Same.md"
$file="$outside\Same.md"
$unicode="$outside\Ångström 東京 🌊.MD"
$loose="Single file 👋 é مرحبا"
$leftover="$outside\Sibling.md"
[IO.File]::WriteAllText($note,$first)
[IO.File]::WriteAllText($file,$second)
[IO.File]::WriteAllText($unicode,$loose)
[IO.File]::WriteAllText($leftover,'Sibling remains untouched')
function Setup-Installation([string]$role='current',[string]$id='portable'){
    $script:install="$scratch\$id"
    $pin=Get-Content "results/$role.json" -Raw|ConvertFrom-Json
    if($pin.driver -ne $env:GITHUB_SHA -or $pin.observedRun -ne $env:GITHUB_RUN_ID){throw 'Wrong identity receipt'}
    Copy-Item -Recurse "./$role" $install
    $script:ExpectedHash=$pin.exe
    $script:binary=(Get-Item "$install\nxmd.exe").FullName
    $script:config=(New-Item -Type Directory "$install\data\profile" -Force).FullName
    $script:session="$config\session.json"
    $script:recovery="$config\recovery-v1"
    if((Get-FileHash -LiteralPath $binary).Hash -ne $ExpectedHash){throw 'Installation hash mismatch'}
    Write-Observation installed @{role=$role;id=$id;sha=$ExpectedHash}
}
function Seed-Session {
    if(Test-Path $session){throw 'Accidental reseed'}
    $s=[ordered]@{version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@('Same.md')
        active=0;sidebar_width=238.0;sidebar_visible=$false;window=$null;carets=@()}
    [IO.File]::WriteAllText($session,($s|ConvertTo-Json -Depth 7))
    $script:initialSession=(Get-FileHash $session).Hash
    Write-Observation seed @{session=$s;hash=$initialSession}
}
function Check-Session([string]$when,[switch]$Exact){
    $raw=Read-SmokeSnapshot $session
    $s=$raw|ConvertFrom-Json
    $hash=Read-SmokeSnapshot $session -Hash
    Write-Observation session @{when=$when;session=$s;sha256=$hash}
    if($Exact -and $hash -ne $initialSession){throw 'Session was rewritten on direct launch'}
    if($s.version -ne 5 -or $s.vault.current -cne $vault -or $s.active -ne 0 -or $s.recent.Count -ne 1 -or $s.recent[0] -cne $vault -or $s.tabs.Count -ne 1 -or $s.tabs[0] -cne 'Same.md' -or $s.sidebar_visible -or $s.sidebar_width -ne 238 -or $raw.Contains('Other files')){throw 'Wrong vault state'}
}
function Spawn([string]$path='',[string]$exe=$binary){
    if((Get-FileHash -LiteralPath $exe).Hash -ne $ExpectedHash){throw 'Wrong distributed executable'}
    $options=@{FilePath=$exe;WorkingDirectory=$scratch;PassThru=$true}
    if($path){$options.ArgumentList='"'+$path+'"'}
    $script:t0=$clock.Elapsed.TotalMilliseconds
    $child=Start-Process @options
    $children.Add($child)
    Write-Observation spawn @{pid=$child.Id;ms=$t0;path=$path;exe=$exe}
    return $child
}
function Launch([string]$path=''){
    $script:proc=Spawn $path
    Wait-Check 'main HWND' { $proc.Refresh(); $proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -eq 'nxmd' } 25
    $script:launchMs=$clock.Elapsed.TotalMilliseconds-$t0
    $script:hwnd=$proc.MainWindowHandle
    $actual=(Get-FileHash -LiteralPath $proc.MainModule.FileName).Hash
    if ($actual -ne $ExpectedHash -or $proc.MainModule.FileName -ne $binary){throw 'Running image mismatch'}
    Write-Observation launch @{pid=$proc.Id;hwnd=$hwnd.ToInt64();mainWindowMs=$launchMs;sha=$actual}
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Set-WindowSize
    Assert-Focus
}
function Forward([string]$path){
    $before=[S5Gui]::GetForegroundWindow()
    $child=Spawn $path
    if(!$child.WaitForExit(9000) -or $child.ExitCode -ne 0){throw "Open request failed $path"}
    Write-Observation forwarded @{owner=$proc.Id;sender=$child.Id;code=$child.ExitCode;driverMs=$clock.Elapsed.TotalMilliseconds-$t0;foregroundBefore=$before.ToInt64();foregroundAtAck=[S5Gui]::GetForegroundWindow().ToInt64()}
    if($before -eq $hwnd){
        Wait-Check 'forwarded owner retained foreground' { [S5Gui]::GetForegroundWindow() -eq $hwnd }
        Start-Sleep -Milliseconds 180
    }else{
        Set-NativeFocus $hwnd
    }
}
function Hash([string]$value){
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($value)))
}
function Bytes([string]$path,[string]$expected){
    $hash=Hash $expected
    Wait-Check "exact $path" { (Read-SmokeSnapshot $path -Hash) -ceq $hash } 6
    Write-Observation bytes @{path=$path;hash=$hash}
}
function Match-Text([string]$expected,[switch]$Selection){
    if(!$Selection){Send-Keys '^a'}
    $observed=Get-Selection
    if(![string]::Equals($expected,$observed,[StringComparison]::Ordinal)){throw "Wrong editor or source. Expected [$expected], got [$observed]"}
}
function Paste([string]$value){
    [Windows.Forms.Clipboard]::SetText($value)
    Send-Keys '^v'
}
function Path-Field([string]$path,[switch]$Capture){
    Send-Keys '^%o'
    if($Capture){Save-Frame 'open'}
    Set-FieldText $path
    if($Capture){Save-Frame 'path'}
    Send-Keys '{ENTER}'
}
function Draft([string]$path,[string]$text,[string]$base){
    $matches=@(Get-ChildItem -Path "$recovery/doc-*/draft.json" -ErrorAction SilentlyContinue)
    if($matches.Count -ne 1){return $null}
    $r=Read-SmokeSnapshot $matches[0].FullName|ConvertFrom-Json
    if(!$r){return $null}
    $a=$r.draft
    if((Join-Path $a.vault $a.note) -cne $path -or ![string]::Equals($a.text,$text,[StringComparison]::Ordinal) -or $r.text_sha256 -ne (Hash $text) -or $a.baseline -ne (Hash $base) -or $a.generation -lt 1){return $null}
    if(!(Test-Path (Join-Path $matches[0].Directory 'lease'))){return $null}
    return $matches[0].FullName
}
function Terminate {
    $proc.Kill()
    if(!$proc.WaitForExit(10000)){throw 'Termination failed'}
    Write-Observation terminated @{pid=$proc.Id;code=$proc.ExitCode}
}
function Replace-Once([string]$query,[string]$replacement){
    Send-Keys '^h'
    Set-FieldText $query
    Send-Keys '{TAB}'
    Set-FieldText $replacement
    Save-Frame 'replace'
    Send-Keys '^{ENTER}'
    Save-Frame 'replaced'
    Send-Keys '{ESC}'
}
function Assert-Idle {
    if(@(Get-ChildItem -Path "$recovery/doc-*" -ErrorAction SilentlyContinue).Count){throw 'Recovery state not retired'}
}

function Cold {
    Seed-Session
    Launch $unicode
    Save-Frame 'cold'
    Match-Text $loose
    Check-Session cold -Exact
    Send-Keys '^{END}'
    Send-Keys 'x'
    Send-Keys '^s'
    Bytes $unicode ($loose+'x')
    Check-Session edited -Exact
    Stop-NativeApp
    Assert-Idle
    Check-Session closed -Exact
    Launch
    Match-Text $first
    Stop-NativeApp
    Check-Session restarted
    Bytes $note $first
    Bytes $unicode ($loose+'x')
}
function Warm {
    Seed-Session
    Launch
    Match-Text $first
    $lock=[IO.File]::Open($note,'Open','Read','Read')
    try{
        Send-Keys '^{END}'
        Send-Keys 'x'
        Send-Keys '+{LEFT}'
        Match-Text 'x' -Selection
        Forward $file
        Save-Frame 'first-external'
        Match-Text $second
        Wait-Check 'vault checkpoint survived forwarding' { Draft $note ($first+'x') $first }
        Bytes $note $first
        Check-Session 'after forward'
        Send-Keys '^{HOME}'
        Replace-Once 'guitar' 'piano'
        $corrected=$second.Replace('guitar','piano')
        Match-Text $corrected
        Send-Keys '^z'
        Match-Text $second
        Send-Keys '^y'
        Match-Text $corrected
        Send-Keys '^s'
        Bytes $file $corrected
        Forward $file
        Match-Text $corrected
        Save-Frame 'saved-forward'
        Send-Keys '^w'
        Match-Text 'x' -Selection
        Save-Frame 'reactivated'
    }finally{$lock.Dispose()}
    Send-Keys '^z'
    Match-Text $first
    Send-Keys '^s'
    Forward $note
    Match-Text $first
    Forward $unicode
    Match-Text $loose
    $held=[IO.File]::Open($unicode,'Open','Read','Read')
    try{
        Send-Keys '^{END}'
        Send-Keys 'z'
        Forward $unicode
        Match-Text ($loose+'z')
        Wait-Check 'dirty duplicate' { Draft $unicode ($loose+'z') $loose }
        Bytes $unicode $loose
    }finally{$held.Dispose()}
    Send-Keys '^z'
    Match-Text $loose
    Send-Keys '^s'
    # Hide the standalone document from v5 even when it is active at exit.
    Stop-NativeApp
    Assert-Idle
    Check-Session 'external active shutdown'
    Launch
    Match-Text $first
    Stop-NativeApp
    Bytes $unicode $loose
    Bytes $note $first
    Bytes $file $corrected
}
function Retention {
    Seed-Session
    Launch
    Match-Text $first
    $next="$vault\Second.md"
    [IO.File]::WriteAllText($next,'Vault 2')
    Forward $next
    Match-Text 'Vault 2'
    Forward $file
    Match-Text $second
    Send-Keys '^{HOME}'
    Send-Keys '^h'
    Set-FieldText 'guitar'
    Send-Keys '{TAB}'
    Set-FieldText 'bad stale payload'
    Forward $unicode
    Match-Text $loose
    Send-Keys '^{ENTER}'
    Match-Text $loose
    Stop-NativeApp
    $raw=Read-SmokeSnapshot $session
    $s=$raw|ConvertFrom-Json
    Write-Observation session $s
    if($s.version -ne 5 -or $s.vault.current -cne $vault -or $s.active -ne 1 -or $s.tabs.Count -ne 2 -or $s.tabs[0] -cne 'Same.md' -or $s.tabs[1] -cne 'Second.md' -or $raw.Contains('Other files')){throw 'Wrong dormant active tab'}
    Launch
    Match-Text 'Vault 2'
    Stop-NativeApp
    Bytes $file $second
    Bytes $unicode $loose
    Bytes $next 'Vault 2'
    Bytes $note $first
    Assert-Idle
}
function Prompt {
    Seed-Session
    Launch
    Match-Text $first
    Send-Keys '^%o'
    Set-FieldText $unicode
    Send-Keys '{ESC}'
    Match-Text $first
    $hidden=(New-Item -Type Directory "$outside\.obsidian").FullName
    [IO.File]::WriteAllText("$hidden\Hidden.md",'hidden')
    $other=(New-Item -Type Directory "$scratch\Real").FullName
    [IO.File]::WriteAllText("$other\Target.md",'redirect')
    $alias=New-Item -ItemType Junction -Path "$outside\Redirect" -Target $other
    [IO.File]::WriteAllText("$config\Profile.md",'protected profile')
    [IO.File]::WriteAllBytes("$outside\Invalid.md",[byte[]](255,254,0,9))
    [IO.File]::WriteAllText("$outside\Wrong.txt",'plain text')
    [IO.File]::WriteAllText("$outside\Linked.md",'alias')
    [void](New-Item -ItemType HardLink -Path "$outside\LinkedAgain.md" -Target "$outside\Linked.md")
    $bad=@("$outside\Invalid.md","$outside\Wrong.txt","$outside\Linked.md","$hidden\Hidden.md","$outside\Redirect\Target.md","$config\Profile.md","$outside\Missing.md")
    $n=0
    foreach($path in $bad){
        Path-Field $path
        Save-Frame ("refusal-"+(++$n))
        Send-Keys '{ESC}'
        Match-Text $first
        Check-Session refusal
    }
    if(Test-Path "$outside\Missing.md"){throw 'Open created missing file'}
    Path-Field ('"'+$file+'"') -Capture
    Match-Text $second
    Save-Frame 'same-name'
    Send-Keys '^w'
    Match-Text $first
    Check-Session prompt
    Stop-NativeApp
    Bytes "$hidden\Hidden.md" 'hidden'
    Bytes "$other\Target.md" 'redirect'
    Bytes "$config\Profile.md" 'protected profile'
    Bytes "$outside\Linked.md" 'alias'
    Bytes "$outside\LinkedAgain.md" 'alias'
    Bytes "$outside\Wrong.txt" 'plain text'
    if([Convert]::ToHexString([IO.File]::ReadAllBytes("$outside\Invalid.md")) -cne 'FFFE0009'){throw 'Invalid source altered'}
    Bytes $note $first
    Assert-Idle
}
function Transfer {
    Seed-Session
    Launch $unicode
    Save-Frame 'external-copy-button'
    $saved="$outside\Second copy 東京.md"
    foreach($path in $file,$saved){
        Invoke-Click ($client.Right-64) ($client.Y+63)
        Set-FieldText $path
        if($path -eq $saved){Save-Frame 'save-a-copy'}
        Send-Keys '{ENTER}'
        if($path -eq $file){
            Save-Frame 'existing-refused'
            Bytes $file $second
            Send-Keys '{ESC}'
        }
        Match-Text $loose
    }
    Bytes $saved $loose
    Send-Keys '^{END}'
    Send-Keys 'y'
    Send-Keys '^s'
    Bytes $unicode ($loose+'y')
    Invoke-Click ($client.Right-147) ($client.Y+63)
    Set-FieldText $saved
    Send-Keys '{ENTER}'
    Match-Text $loose
    Send-Keys '^w'
    Match-Text ($loose+'y')
    Stop-NativeApp
    Check-Session 'after copy' -Exact
    Bytes $saved $loose
    Assert-Idle
}
function Switching {
    Seed-Session
    Launch $unicode
    $held=[IO.File]::Open($unicode,'Open','Read','Read')
    try{
        Send-Keys '^{END}'
        Send-Keys 'q'
        Send-Keys '^+o'
        Save-Frame 'recent'
        Send-Keys '{ENTER}'
        Save-Frame 'switch-denied'
        Send-Keys '{ESC}'
        Match-Text ($loose+'q')
        Wait-Check 'pending draft after switch veto' {Draft $unicode ($loose+'q') $loose}
        Bytes $unicode $loose
        Check-Session 'veto' -Exact
    }finally{$held.Dispose()}
    Send-Keys '^s'
    Bytes $unicode ($loose+'q')
    Send-Keys '^+o'
    Send-Keys '{ENTER}'
    Save-Frame 'switched'
    Forward $note
    Match-Text $first
    Stop-NativeApp
    Assert-Idle
    Check-Session 'new owner'
    Bytes $unicode ($loose+'q')
    Bytes $note $first
}
function Narrow {
    $text="old old OLD`r`n`r`n> a [quiet bay](record.md) beyond the **headland** and a narrow winding track to the coastal path`r`n`r`n| Area | Miles |`r`n| --- | ---: |`r`n| North | 3 |"
    $changed=$text.Replace('old old OLD','old new OLD')
    [IO.File]::WriteAllText($note,$text)
    Seed-Session
    Launch
    Send-Keys '^+l'
    Set-WindowSize 610 420
    Match-Text $text
    Send-Keys '^{HOME}'
    Send-Keys '^f'
    Set-FieldText 'old'
    Send-Keys '^h'
    Send-Keys '+{TAB}'
    Set-FieldText 'old'
    Save-Frame 'identical'
    Send-Keys '^{ENTER}'
    Set-FieldText 'new'
    Save-Frame 'next'
    Send-Keys '^{ENTER}'
    Send-Keys '{ESC}'
    Match-Text $changed
    Send-Keys '^z'
    Match-Text $text
    Send-Keys '^{HOME}'
    Send-Keys '^h'
    Set-FieldText 'record.md'
    Send-Keys '{TAB}'
    Save-Frame 'hidden-source'
    Send-Keys '^{ENTER}'
    Send-Keys '{ESC}'
    Match-Text ($text.Replace('record.md',''))
    Send-Keys '^z'
    Match-Text $text
    Send-Keys '^{HOME}'
    Send-Keys '^h'
    Set-FieldText 'headland'
    Send-Keys '{TAB}'
    Set-FieldText 'coastline'
    Save-Frame 'formatted-target'
    # Existing 610 x 420 placement, measured on the narrow first candidate.
    Invoke-Click ($client.Right-39) ($client.Y+95)
    Save-Frame 'pointer-replace'
    Send-Keys '{ESC}'
    Match-Text ($text.Replace('headland','coastline'))
    Send-Keys '^z'
    Match-Text $text
    Send-Keys '^s'
    Bytes $note $text
    Stop-NativeApp
    Assert-Idle
}
function Replace {
    $text="A Straße in **Dresden**`r`nStraße and a table: é — אבג"
    $changed="A путь in **Dresden**`r`nStraße and a table: é — אבג"
    [IO.File]::WriteAllText($file,$text)
    Launch $file
    Match-Text $text
    Send-Keys '^{HOME}'
    Replace-Once 'STRASSE' 'путь'
    Match-Text $changed
    Send-Keys '^z'
    Match-Text $text
    Send-Keys '^y'
    Match-Text $changed
    Send-Keys '^s'
    Bytes $file $changed
    Forward $file
    Match-Text $changed
    Stop-NativeApp
    Assert-Idle
    Launch $file
    Match-Text $changed
    Stop-NativeApp
    Bytes $file $changed
}
function Recovery {
    Seed-Session
    Launch $file
    $held=[IO.File]::Open($file,'Open','Read','Read')
    try{
        Send-Keys '^{END}'
        Send-Keys 'x'
        $draft=$second+'x'
        Wait-Check 'published checkpoint' { Draft $file $draft $second }
        $d=Draft $file $draft $second
        Write-Observation published (Get-Content -Raw $d|ConvertFrom-Json)
        Send-Keys '^s'
        Send-Close
        Start-Sleep -Seconds 1
        Save-Frame 'veto'
        Match-Text $draft
        if(!(Draft $file $draft $second)){throw 'Lost acknowledged dirty generation under denial'}
        Terminate
    } finally { $held.Dispose() }
    Bytes $file $second
    if(!(Draft $file $draft $second)){throw 'Lost published checkpoint after kill'}
    Check-Session killed -Exact
    Launch
    Match-Text $first
    Send-Keys '^+r'
    Wait-Check 'draft review' {
        $x=[S5Gui]::GetForegroundWindow()
        [S5Gui]::Owner($x) -eq $proc.Id -and [S5Gui]::Title($x) -match 'Recovered draft'
    }
    $main=$hwnd
    $script:hwnd=[S5Gui]::GetForegroundWindow()
    Set-WindowSize
    Save-Frame 'recovered'
    Match-Text $draft
    Send-Close
    $script:hwnd=$main
    Set-NativeFocus $hwnd
    Stop-NativeApp
    Bytes $file $second
    if(!(Draft $file $draft $second)){throw 'Review close abandoned draft'}
}
function Interrupted {
    # Block checkpoint creation in this disposable installation before any input.
    Launch $unicode
    if(@(Get-ChildItem -LiteralPath $recovery).Count -ne 0){throw 'Unexpected recovery contents'}
    $park="$scratch\was-empty"
    [IO.Directory]::Move($recovery,$park)
    [IO.File]::WriteAllText($recovery,'occupied')
    Send-Keys '^{END}'
    Send-Keys 'x'
    Match-Text ($loose+'x')
    Send-Keys '^s'
    Bytes $unicode $loose
    Bytes $recovery 'occupied'
    Save-Frame 'checkpoint-denied'
    Terminate
    Bytes $unicode $loose
    Bytes $recovery 'occupied'
    [IO.File]::Delete($recovery)
    [IO.Directory]::Move($park,$recovery)
    Launch $unicode
    Match-Text $loose
    Stop-NativeApp
    Assert-Idle
}
# In addition to the original first-frame grid, require substantial genuine
# ink spread over multiple bands on Graphite in the *same* disk viewer frame.
function Assert-DiskView {
    Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives -TypeDefinition @'
using System;
using System.Drawing;
public static class InspectionInk {
    public static int[] Count(Bitmap image) {
        int basePixels=0, ink=0, bands=0, lines=0;
        bool prev=false;
        for(int y=0;y<image.Height;y++) {
            int row=0;
            for(int x=0;x<image.Width;x++){
                var c=image.GetPixel(x,y);
                if(c.R==23 && c.G==23 && c.B==23) basePixels++;
                if(c.R>=110 && c.G>=110 && c.B>=110) row++;
            }
            ink+=row;
            if(row>=10){ lines++; if(!prev) bands++; }
            prev=row>=10;
        }
        return new[]{basePixels,ink,bands,lines};
    }
}
'@
    $img=[Drawing.Bitmap]::new("$out/disk-version.png")
    try {
        $tot=$img.Height*$img.Width
        $counts=[InspectionInk]::Count($img)
        Write-Observation 'disk-inspection' @{area=$tot;graphite=$counts[0];ink=$counts[1];bands=$counts[2];rows=$counts[3]}
        if($counts[0] -lt ($tot/2) -or $counts[1] -lt 1000 -or $counts[2] -lt 5 -or $counts[3] -lt 40){
            throw 'Disk inspection lacks expected multi-line ink on Graphite'
        }
    } finally { $img.Dispose() }
}
function Choice {
    Seed-Session
    Launch $file
    $mine=$second+'z'
    # The original two-line external text landed entirely between grid rows.
    # Preserve its first two lines and extend with real prose for both witnesses.
    $alien=$second.Replace('Loose','Other')
    $alien += (1..8 | ForEach-Object {"`r`nVerse $_ has new notes for tomorrow's rehearsal. Check the chords and rests."}) -join ''
    Send-Keys '^{END}'
    Send-Keys 'z'
    [IO.File]::WriteAllText($file,$alien)
    Send-Keys '^s'
    Wait-Check 'external conflict protected' { Draft $file $mine $second }
    Save-Frame 'external-refused'
    Match-Text $mine
    Bytes $file $alien
    # Cancel the conflict bar copy control and check keyboard focus returns.
    Invoke-Click ($client.Left+137) ($client.Bottom-49)
    Set-FieldText "$outside\Cancelled.md"
    Save-Frame 'conflict-copy'
    Send-Keys '{ESC}'
    if(Test-Path "$outside\Cancelled.md"){throw 'Cancelled copy created a destination'}
    Match-Text $mine
    Bytes $file $alien
    Invoke-Click ($client.Left+45) ($client.Bottom-49)
    Wait-Check 'disk inspection owner' {
        $x=[S5Gui]::GetForegroundWindow()
        [S5Gui]::Owner($x) -eq $proc.Id -and [S5Gui]::Title($x) -match 'Disk version'
    }
    $main=$hwnd
    $script:hwnd=[S5Gui]::GetForegroundWindow()
    Set-WindowSize
    Save-Frame 'disk-version'
    Assert-DiskView
    Send-Close
    $script:hwnd=$main
    Set-NativeFocus $hwnd
    Set-WindowSize
    Match-Text $mine
    Invoke-Click ($client.Left+281) ($client.Bottom-49)
    Save-Frame 'retained-reload'
    Match-Text $alien
    Stop-NativeApp
    Check-Session 'after conflict' -Exact
    Bytes $file $alien
    if(!(Draft $file $mine $second)){throw 'Reload lost draft'}
}
function Journal {
    # Retained ambiguous transaction, no inference of crash timing.
    Seed-Session
    Launch
    Match-Text $first
    $digest=(Hash 'same.md').ToLowerInvariant()
    $pending=(New-Item -ItemType Directory "$outside\.nxmd-save-$digest").FullName
    [IO.File]::WriteAllText("$pending\target.json",($file|ConvertTo-Json -Compress))
    [IO.File]::WriteAllText("$pending\editor",'incomplete staging')
    [IO.File]::WriteAllText("$pending\displaced",'conflicting version')
    Path-Field $file
    Save-Frame 'pending-refused'
    Send-Keys '{ESC}'
    Match-Text $first
    Stop-NativeApp
    Bytes "$pending\target.json" ($file|ConvertTo-Json -Compress)
    Bytes "$pending\editor" 'incomplete staging'
    Bytes "$pending\displaced" 'conflicting version'
    Bytes $file $second
    Assert-Idle
}
function Ime {
    Launch $file
    Match-Text $second
    Send-Keys '^{HOME}'
    Send-Keys '^h'
    Set-FieldText 'guitar'
    Send-Keys '{TAB}'
    $mainWindow=$hwnd
    $resultDir=$out
    . ./verification/ime.ps1
    Enable-JapaneseInput
    Type-Ka
    Save-Frame 'composing'
    Bytes $file $second
    Assert-Idle
    [ImeProbe]::Key(0x0d)
    Start-Sleep -Milliseconds 1800
    Save-Frame 'field-commit'
    Match-Text 'か'
    Bytes $file $second
    Assert-Idle
    Send-Keys '^{ENTER}'
    Save-Frame 'document-commit'
    Send-Keys '{ESC}'
    $changed=$second.Replace('guitar','か')
    Match-Text $changed
    Send-Keys '^s'
    Bytes $file $changed
    Send-Keys '^z'
    Match-Text $second
    Send-Keys '^s'
    Bytes $file $second
    Send-Keys '^{HOME}'
    Send-Keys '^h'
    Set-FieldText 'guitar'
    Send-Keys '{TAB}'
    Type-Ka
    Save-Frame 'second-preedit'
    Bytes $file $second
    Assert-Idle
    # Escape can dismiss the prediction popup before preedit and panel.
    foreach($n in 1,2,3){[ImeProbe]::Key(0x1b); Start-Sleep -Milliseconds 250}
    Save-Frame 'cancelled'
    Match-Text $second
    Bytes $file $second
    Stop-NativeApp
    Assert-Idle
    $record.status='PASS'
    $record.reason='Explicit replacement followed composed field commit. Subsequent Escape cancellation preserved document.'
    Record-Ime
}
function Identity {
    Seed-Session
    Launch $file
    [IO.File]::WriteAllText("$outside\tmp",$second)
    [IO.File]::Replace("$outside\tmp",$file,"$outside\retained")
    Send-Keys '^{END}'
    Send-Keys 'z'
    Send-Keys '^s'
    Start-Sleep -Seconds 1
    Save-Frame 'conflict'
    $sender=Spawn $file
    Wait-Check 'changed identity refusal' {
        $sender.Refresh()
        $sender.MainWindowHandle -ne 0 -and $sender.MainWindowTitle -eq 'NXMD' -and [S5Gui]::Button($sender.MainWindowHandle,'OK') -ne 0
    }
    $button=[S5Gui]::Button($sender.MainWindowHandle,'OK')
    if([S5Gui]::Owner($button) -ne $sender.Id -or ![S5Gui]::PostMessage($button,245,0,0)){throw 'Invalid refusal owner'}
    if(!$sender.WaitForExit(9000) -or $sender.ExitCode -ne 1){throw 'Replaced file accepted'}
    Write-Observation 'secondary refusal' @{pid=$sender.Id;code=$sender.ExitCode}
    Set-NativeFocus $hwnd
    Match-Text ($second+'z')
    Bytes $file $second
    Bytes "$outside\retained" $second
    Wait-Check 'identity conflict draft' { Draft $file ($second+'z') $second }
    Send-Keys '^w'
    Match-Text ($second+'z')
    $alien=$second.Replace('Loose','Other')
    [IO.File]::WriteAllText($file,$alien)
    Send-Keys '^s'
    Bytes $file $alien
    Send-Close
    Start-Sleep -Seconds 1
    Save-Frame 'conflict-veto'
    if(!(Draft $file ($second+'z') $second)){throw 'Stale writer displaced draft'}
    Terminate
    Bytes $file $alien
    Check-Session 'conflict' -Exact
}
function Parallel {
    Seed-Session
    Launch
    Match-Text $first
    $p1=Spawn $unicode
    $p2=Spawn $unicode
    foreach ($child in @($p1,$p2)) {
        if(!$child.WaitForExit(9000) -or $child.ExitCode -ne 0){throw 'Competing launch did not finish'}
        Write-Observation 'concurrent-forward' @{sender=$child.Id;code=$child.ExitCode}
    }
    Set-NativeFocus $hwnd
    Match-Text $loose
    Send-Keys '^w'
    Match-Text $first
    Check-Session 'parallel'
    $other="$scratch\Another"
    Copy-Item -Recurse ./current $other
    $sibling=Spawn $file "$other\nxmd.exe"
    Wait-Check 'second installation visible' { $sibling.Refresh(); $sibling.MainWindowHandle -ne 0 -and $sibling.MainWindowTitle -eq 'nxmd' } 20
    if($sibling.MainModule.FileName -ne "$other\nxmd.exe"){throw 'Wrong owner'}
    Forward $unicode
    Match-Text $loose
    $main=$proc
    $original=$hwnd
    $script:proc=$sibling
    $script:hwnd=$sibling.MainWindowHandle
    Set-NativeFocus $hwnd
    Match-Text $second
    Send-Close
    if(!$sibling.WaitForExit(10000) -or $sibling.ExitCode -ne 0){throw 'Second installation did not exit'}
    $script:hwnd=$original
    $script:proc=$main
    Set-NativeFocus $hwnd
    Stop-NativeApp
    Check-Session 'isolated'
    Bytes $file $second
    Bytes $unicode $loose
}


function Snapshot([string]$point) {
    Assert-Focus
    $proc.Refresh()
    $s=[ordered]@{
        point=$point;pid=$proc.Id;ms=$clock.Elapsed.TotalMilliseconds
        cpuMs=$proc.TotalProcessorTime.TotalMilliseconds
        handles=$proc.HandleCount;threads=$proc.Threads.Count
        private=$proc.PrivateMemorySize64;working=$proc.WorkingSet64
        gdi=[S5Gui]::GetGuiResources($proc.Handle,0);user=[S5Gui]::GetGuiResources($proc.Handle,1)
    }
    Write-Observation 'sample' $s
    return $s
}
function Idle([string]$id){
    $a=Snapshot "$id-before"
    Start-Sleep -Seconds 10
    $b=Snapshot "$id-after"
    Write-Observation idle @{id=$id;elapsed_ms=$b.ms-$a.ms;cpu_ms=$b.cpuMs-$a.cpuMs;private=$b.private}
}
function Wait-Ink([bool]$expected) {
    $bmp=[Drawing.Bitmap]::new($client.Width,$client.Height)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $start=$clock.Elapsed.TotalMilliseconds
    try{
        do {
            Assert-Focus
            $g.CopyFromScreen($client.Location,[Drawing.Point]::Empty,$bmp.Size)
            $p=[FindFrame]::Ink($bmp,0,0)
            if(($p[0] -gt 0) -eq $expected) {return}
            Start-Sleep -Milliseconds 10
        }while($clock.Elapsed.TotalMilliseconds-$start -lt 5000)
        throw "Failed to observe expected match background $expected"
    }finally{$g.Dispose();$bmp.Dispose()}
}
function Timed-Edit([string]$id,[int]$index){
    $sentinel=[Guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    $sequence=[S5Gui]::GetClipboardSequenceNumber()
    $publication=$null
    $value=$sentinel
    Assert-Focus
    $m=$clock.Elapsed.TotalMilliseconds
    foreach($key in @('q','^a','^c')){[Windows.Forms.SendKeys]::SendWait($key)}
    do{
        if([S5Gui]::GetClipboardSequenceNumber() -ne $sequence){
            if($null -eq $publication){$publication=$clock.Elapsed.TotalMilliseconds-$m}
            if([Windows.Forms.Clipboard]::ContainsText()){
                $value=[Windows.Forms.Clipboard]::GetText()
                if($value -cne $sentinel){break}
            }
        }
        Start-Sleep -Milliseconds 4
    }while(($clock.Elapsed.TotalMilliseconds-$m) -lt 4000)
    $elapsed=$clock.Elapsed.TotalMilliseconds-$m
    if(![string]::Equals($value,('q'+$first),[StringComparison]::Ordinal)){throw 'Typing or selection publication mismatch'}
    Write-Observation latency @{id=$id;index=$index;action='type-select-copy';elapsed_ms=$elapsed;sequence_changed_ms=$publication}
    Send-Keys '^z'
    Match-Text $first
    Send-Keys '^{HOME}'
}
function Paired {
    . ./verification/match.ps1
    $n=0
    foreach($role in @('prior','current','current','prior')){
        $id="$role-"+(++$n)
        Setup-Installation $role $id
        Seed-Session
        Launch
        Match-Text $first
        Write-Observation 'startup' @{id=$id;mainWindowMs=$launchMs;verifiedMs=$clock.Elapsed.TotalMilliseconds-$t0}
        Send-Keys '^{HOME}'
        for($i=-2;$i -lt 8;$i++){Timed-Edit $id $i}
        Send-Keys '^s'
        Bytes $note $first
        Send-Keys '^f'
        for($i=-2;$i -lt 8;$i++){
            Set-FieldText 'there-is-no-such-s7-term'
            Wait-Ink $false
            Send-Keys '^a'
            [Windows.Forms.Clipboard]::SetText('the vault')
            Assert-Focus
            $m=$clock.Elapsed.TotalMilliseconds
            [Windows.Forms.SendKeys]::SendWait('^v')
            Wait-Ink $true
            Write-Observation latency @{id=$id;index=$i;action='Find-to-ink';elapsed_ms=$clock.Elapsed.TotalMilliseconds-$m}
            if($i -eq 0){Save-Frame "$id-match"}
        }
        Send-Keys '{ESC}'
        Match-Text $first
        Send-Keys '^{HOME}'
        Start-Sleep -Seconds 3
        Idle $id
        Stop-NativeApp
        Assert-Idle
        Bytes $note $first
        Check-Session $id
    }
    foreach($size in 10,10000){
        $path=(New-Item -ItemType Directory "$scratch\parent-$size").FullName
        for($i=0;$i -lt $size;$i++){[IO.File]::WriteAllText("$path\Sibling-$i.md",$second)}
        [IO.File]::WriteAllText("$path\Same.md",$first)
    }
    foreach($size in 10,10000,10000,10){
        $id="files-$size-"+(++$n)
        Setup-Installation current $id
        $path="$scratch\parent-$size\Same.md"
        Launch $path
        Match-Text $first
        Write-Observation 'startup' @{id=$id;mainWindowMs=$launchMs;verifiedMs=$clock.Elapsed.TotalMilliseconds-$t0}
        Send-Keys '^{HOME}'
        Start-Sleep -Seconds 3
        Idle $id
        Stop-NativeApp
        Assert-Idle
        if(Test-Path $session){throw 'Standalone cold launch published workspace'}
        Bytes $path $first
        if([IO.Directory]::GetFiles("$scratch\parent-$size").Count -ne $size+1){throw 'Unexpected files'}
    }
}
function Census([string]$point) {
    $record=python verification/census.py $proc.Id $binary $outside $point
    if($LASTEXITCODE){throw 'Handle observer failed'}
    $table=$record|ConvertFrom-Json
    Write-Observation 'census' $table
    if($table.tag -ne 'census' -or $table.vaultFilesOrDirs -ne 0){throw 'Missing census or external directory ownership after retirement'}
}
function Cycles {
    . ./verification/threads.ps1
    Seed-Session
    Launch
    $process=$proc
    $resultDir=$out
    for($i=0;$i -le 50;$i++){
        if($i -gt 0){
            Path-Field $unicode
            Match-Text $loose
            Send-Keys '^w'
        }
        Match-Text $first
        Send-Keys '^{HOME}'
        if($i -in @(0,1,5,10,20,30,40,50)){
            Start-Sleep -Seconds 4
            $s=Snapshot "cycle-$i"
            Thread-Census "cycle-$i"
            Census "cycle-$i"
            Check-Session "cycle-$i"
            if(!$i){$warm=$s}
            else {
                $trigger=@()
                foreach($limit in @{handles=8;threads=2;gdi=4;user=4}.GetEnumerator()){
                    $k=$limit.Key
                    if(($s[$k]-$warm[$k]) -ge $limit.Value){$trigger+=$k}
                }
                Write-Observation monitor @{cycle=$i;since_warm=$trigger;private_delta=$s.private-$warm.private}
            }
        }
        Write-Observation cycle @{n=$i}
    }
    Observe-After
    $final=Snapshot 'cycle-50-plus-90s'
    Census 'cycle-50-plus-90s'
    Save-Frame 'end'
    Stop-NativeApp
    Check-Session 'after exit'
    Assert-Idle
    Bytes $note $first
    Bytes $unicode $loose
    if(([Math]::Max($s.private,$final.private)-$warm.private) -gt [Math]::Max([double](16MB),0.10*$warm.private)){throw 'W2 settled private growth'}
}
function Launches {
    $n=0
    # Two ABBA BAAB rounds. Preserve the original window and exact-copy observations.
    foreach($role in (@('prior','current','current','prior','current','prior','prior','current')*2)){
        $id="$role-"+(++$n)
        Setup-Installation $role $id
        Seed-Session
        Launch
        Match-Text $first
        Write-Observation 'startup' @{id=$id;mainWindowMs=$launchMs;verifiedMs=$clock.Elapsed.TotalMilliseconds-$t0}
        Stop-NativeApp
        Assert-Idle
        Bytes $note $first
        Check-Session $id
    }
}
$status='FAIL'
try {
    Write-Observation host @{build=[Environment]::OSVersion.Version.ToString();image=$env:ImageVersion;screen=$screen.ToString();cpu=$env:PROCESSOR_IDENTIFIER;layout=[Windows.Forms.InputLanguage]::CurrentInputLanguage.LayoutName}
    if($case -notin 'paired','launches'){Setup-Installation}
    if($case -in 'quiet','lifecycle'){. ./verification/settle.ps1; Run-Settled}
    else{ & $case }
    Bytes $leftover 'Sibling remains untouched'
    $status='PASS'
} catch {
    $e=$_
    Write-Observation failure @{exception=$e.Exception.ToString();where=$e.ScriptStackTrace}
    if($proc -and !$proc.HasExited){
        try{Save-Frame 'failure'}catch{Write-Observation failed_capture "$_"}
    }
    throw $e
} finally {
    foreach($p in $children){
        if(!$p.HasExited){
            $p.Kill()
            [void]$p.WaitForExit(5000)
        }
    }
    foreach($dir in Get-ChildItem -LiteralPath $scratch -Directory){
        if(Test-Path "$dir\data"){Copy-Item -Recurse "$dir\data" "$out\$($dir.Name)-data"}
    }
    Get-ChildItem -LiteralPath $scratch -File -Recurse -Filter '*.md' |
        Where-Object Name -NotLike 'Sibling-*' |
        ForEach-Object { @{path=$_.FullName;sha256=(Get-FileHash -LiteralPath $_.FullName).Hash} } |
        ConvertTo-Json | Set-Content "$out/bytes.json"
    Write-Observation end $status
    Set-Content "$out/result" $status
    Write-Host "$case $status"
}
