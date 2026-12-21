# Independent S6 native packaged controls. Only use a fresh, disposable interactive
# Windows runner after the source ZIP, manifest and extracted package are verified.
param(
    [string]$Exe='artifacts/nxmd.exe',
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [string]$Results='results/independent',
    [ValidateSet('writing','folders')][string[]]$Controls=@('writing','folders')
)
$ErrorActionPreference='Stop'
if (!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA' -or
    !$env:RUNNER_TEMP -or !$env:GITHUB_RUN_ID){throw 'Use an isolated hosted Windows STA job'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
$package=(Resolve-Path -LiteralPath $Exe).Path
$meta=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $package) 'package.json') | ConvertFrom-Json
if ($meta.product -cne 'nxmd' -or $meta.target -cne 'x86_64-pc-windows-msvc' -or $meta.commit -cnotmatch '^[a-f0-9]{40}$' -or
    $meta.executable_sha256 -ne $ExpectedHash -or (Get-FileHash -LiteralPath $package).Hash -ne $ExpectedHash){throw 'Package mismatch'}
if (Test-Path -LiteralPath $Results){throw 'Choose a new results directory'}
$report=(New-Item -ItemType Directory -Path $Results -Force).FullName
$summary=[ordered]@{
    executable=$ExpectedHash; package=$meta; run=$env:GITHUB_RUN_ID; attempt=$env:GITHUB_RUN_ATTEMPT
    controller=$env:GITHUB_SHA; script=(Get-FileHash -LiteralPath $PSCommandPath).Hash
    host_image=$env:ImageVersion; desktop="$screen"; powershell="$($PSVersionTable.PSVersion)"
    planned=$Controls; results=[ordered]@{}
}
# A snapshot does not keep a handle across NXMD's rename. Reopen each *name*
# with no-follow semantics to check its identity plus the exact byte hashes.
Add-Type @'
using System;
using System.IO;
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
public static class S6Review {
    [StructLayout(LayoutKind.Sequential)] struct FileId { public ulong volume, lo, hi; }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
    static extern SafeFileHandle CreateFile(string path,uint access,uint share,IntPtr security,uint disposition,uint flags,IntPtr template);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool GetFileInformationByHandleEx(SafeFileHandle h,int category,out FileId info,uint count);
    public static string Identity(string path) {
        if ((File.GetAttributes(path) & FileAttributes.ReparsePoint) != 0) throw new IOException("Unexpected reparse point");
        using (var file=CreateFile(path,128,7,IntPtr.Zero,3,0x02200000,IntPtr.Zero)) {
            if (file.IsInvalid) throw new Win32Exception(Marshal.GetLastWin32Error());
            FileId id;
            if (!GetFileInformationByHandleEx(file,18,out id,24)) throw new Win32Exception(Marshal.GetLastWin32Error());
            return id.volume.ToString("X16")+"-"+id.hi.ToString("X16")+id.lo.ToString("X16");
        }
    }
}
'@
function Write-Report {
    $summary | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$report/summary.json" -Encoding utf8NoBOM
}
function Get-SourceHash([string]$value){
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($value)))
}
function Get-WorkspaceState {
    $wire=Read-SmokeSnapshot $session
    if ($wire){return ($wire | ConvertFrom-Json)}
}
function Assert-Tabs([string]$name,[int]$index,[string[]]$paths){
    Wait-Check "active tab $index and ordered tabs $name" {
        $state=Get-WorkspaceState
        $state -and $state.active -eq $index -and $state.tabs.Count -eq $paths.Count -and
            ($state.tabs -join '|') -ceq ($paths -join '|')
    }
    $state=Get-WorkspaceState
    Write-Observation "session-$name" $state
    if (!$state -or $state.version -ne 5 -or $state.vault.current -cne $vault -or
        $state.recent.Count -ne 1 -or $state.recent[0] -cne $vault -or $state.window -ne $null -or
        !$state.sidebar_visible -or $state.sidebar_width -ne 256 -or $state.active -ne $index -or
        ($state.tabs -join '|') -cne ($paths -join '|')){throw "Incorrect v5 state for $name"}
}
function Assert-SettingsIntact {
    if ((Read-SmokeSnapshot $prefs -Hash) -ne $preferencesHash){throw 'Protected future settings changed'}
}
function Get-DraftPath {
    $files=@(Get-ChildItem -LiteralPath "$config/recovery-v1" -File -Recurse -Filter draft.json)
    if ($files.Count -gt 1){throw 'Unexpected additional draft'}
    if ($files.Count){return $files[0].FullName}
}
function Assert-Draft([string]$name,[string]$expected) {
    $hash=Get-SourceHash $expected
    Wait-Check "draft $name" {
        $file=Get-DraftPath
        if (!$file){return $false}
        $record=Read-SmokeSnapshot $file | ConvertFrom-Json
        $record -and $record.draft.text -ceq $expected -and $record.text_sha256 -eq $hash
    }
    $file=Get-DraftPath
    $wire=Read-SmokeSnapshot $file
    [IO.File]::WriteAllText("$out/draft-$name.json",$wire)
    $d=$wire | ConvertFrom-Json
    $disk=Read-SmokeSnapshot $note -Hash
    Write-Observation "draft-$name" @{draft=$d;disk=$disk;path=$file}
    if ($d.draft.note -cne $task -or $d.draft.vault -cne $vault -or $d.draft.baseline -ne $original -or
        $d.draft.generation -lt 1 -or $d.draft.text -cne $expected -or $d.text_sha256 -ne $hash -or
        $disk -ne $original){throw "Lost edit or wrong draft owner at $name"}
}
function Paste-Literal([string]$value){
    Assert-Focus
    [Windows.Forms.Clipboard]::SetText($value)
    Send-Keys '^v'
}
function Assert-Selection([string]$value){
    $actual=Get-Selection
    if (![string]::Equals($actual,$value,[StringComparison]::Ordinal)){throw "Expected '$value', got '$actual'"}
}
function Assert-Caret([string]$path,[int]$offset,[string]$hash){
    Wait-Check "committed byte $offset in $path" {
        $state=Get-WorkspaceState
        @($state.carets | Where-Object {([string]$_.path).Replace('/','\') -ceq $path -and $_.offset -eq $offset -and $_.sha256 -eq $hash}).Count -eq 1
    }
    Write-Observation 'committed-caret' (Get-WorkspaceState)
}
function Get-BlockedSaves {
    $count=0
    foreach($log in Get-ChildItem -LiteralPath "$install/data/logs" -File -Filter '*.log'){
        $count+=[regex]::Matches([string](Read-SmokeSnapshot $log.FullName),'Save blocked:').Count
    }
    return $count
}
function Test-Writing {
    $reordered=@('Weather.md',$task,'Inbox.md')
    $indented=$source+"`r`n    - [ ] 日本"
    $continuation=$source+"`r`n- [ ] 日本  `r`n      "
    $edited=$continuation+'語'
    $saved=Get-SourceHash $edited
    Write-Observation 'expected' @{edited=$edited;sha256=$saved;indented=$indented}
    Start-NativeApp
    Assert-Tabs 'launched' 0 $tabs
    Send-Keys '^{END}'
    # Allow reads but deny delete sharing. A real Windows save must be vetoed
    # until the reader closes. Keep every observed version during the veto.
    $lock=[IO.File]::Open($note,'Open','Read',[IO.FileShare]::ReadWrite)
    try {
        Send-Keys '{ENTER}'
        Send-Keys '{TAB}'
        Paste-Literal '日本'
        Send-Keys '^s'
        Assert-Draft 'indented' $indented
        Save-Frame 'task-indented'
        Send-Keys '+{TAB}'
        Send-Keys '+{ENTER}'
        Paste-Literal '語'
        Send-Keys '^s'
        Assert-Draft 'continuation' $edited
        Send-Keys '+{LEFT}'
        Assert-Selection '語'
        Send-Keys '^+{PGDN}'
        Assert-Tabs 'moved-dirty' 1 $reordered
        Assert-Selection '語'
        Save-Frame 'moved-dirty'
        Send-Keys '^{TAB}'
        Assert-Tabs 'other' 2 $reordered
        Send-Keys '^a'
        Assert-Selection $inbox
        Send-Keys '%+t'
        Send-Keys '{DOWN}'
        Save-Frame 'close-others-menu'
        $before=Get-BlockedSaves
        Send-Keys '{ENTER}'
        # Unchanged state alone cannot distinguish a veto from a missed shortcut.
        Wait-Check 'additional save veto' { (Get-BlockedSaves) -gt $before }
        Write-Observation 'bulk-close-denial' @{before=$before;after=(Get-BlockedSaves)}
        Assert-Tabs 'bulk-veto' 2 $reordered
        Assert-Draft 'bulk-veto' $edited
        Save-Frame 'bulk-veto'
        Send-Keys '^+{TAB}'
        Assert-Tabs 'return' 1 $reordered
        Assert-Selection '語'
        Send-Keys '^z'
        Send-Keys '^s'
        Assert-Draft 'undo' $continuation
        Send-Keys '^+z'
        Send-Keys '^s'
        Assert-Draft 'redo' $edited
    } finally { $lock.Dispose() }
    Send-Keys '^s'
    Wait-Check 'accepted exact source after lock released' {
        (Read-SmokeSnapshot $note -Hash) -eq $saved -and !(Get-DraftPath)
    }
    Save-Frame 'released-and-saved'
    Send-Keys '^w'
    Assert-Tabs 'closed' 1 @('Weather.md','Inbox.md')
    Send-Keys '^+t'
    Assert-Tabs 'reopened' 1 $reordered
    Open-Settings
    Invoke-Panel 425 138
    Send-Keys '^s'
    Save-Frame 'protected-settings'
    Send-Keys '{ESC}'
    Assert-SettingsIntact
    Assert-Canvas '171717'
    Send-Keys '^{HOME}'
    Send-Keys '{RIGHT 2}'
    Assert-Caret $task 2 $saved
    Stop-NativeApp
    Copy-Item -LiteralPath $session -Destination "$out/persisted.json"
    Start-NativeApp
    Save-Frame 'writing-restored'
    Assert-Tabs 'restart' 1 $reordered
    Send-Keys '+{RIGHT}'
    Assert-Selection 'e'
    Send-Keys '^{END}'
    Send-Keys '+{LEFT}'
    Assert-Selection '語'
    Stop-NativeApp
    if ((Read-SmokeSnapshot $note -Hash) -ne $saved){throw 'Final Markdown bytes differ'}
}
function Get-TreeReceipt([string]$root) {
    $items=@(Get-Item -LiteralPath $root)+@(Get-ChildItem -LiteralPath $root -Recurse -Force)
    $receipt=foreach($item in $items | Sort-Object FullName){
        $name=[IO.Path]::GetRelativePath($root,$item.FullName)
        $id=[S6Review]::Identity($item.FullName)
        $sha=if (!$item.PSIsContainer){Read-SmokeSnapshot $item.FullName -Hash}
        if (!$item.PSIsContainer -and !$sha){throw "Missing bytes in $name"}
        [ordered]@{name=$name;directory=$item.PSIsContainer;identity=$id;sha256=$sha}
    }
    return $receipt
}
function Assert-Tree([string]$name,[string]$base){
    $actual=@(Get-TreeReceipt $base)
    Write-Observation "tree-$name" @{path=$base;items=$actual}
    if (($actual | ConvertTo-Json -Compress) -cne ($tree | ConvertTo-Json -Compress)){
        throw "Unexpected directory, identity or source change at $name"
    }
}
function Assert-Expansion([string]$name,[string[]]$paths) {
    Wait-Check "Explorer $name" {
        $state=Get-WorkspaceState
        $folders=@($state.vault.explorer | Where-Object {$_.root -ceq $vault})
        $state -and $folders.Count -le 1 -and ($folders.Count -eq 1 -or $paths.Count -eq 0) -and
            (($folders.expanded | ForEach-Object {([string]$_).Replace('/','\')} | Sort-Object) -join '|') -ceq (($paths | Sort-Object) -join '|')
    }
    Write-Observation "explorer-$name" (Get-WorkspaceState)
}
function Select-FirstFolder {
    Send-Keys '^+e'
    Send-Keys '{HOME}'
}
function Invoke-FolderEntry([string]$key,[string]$dest,[string]$label) {
    Select-FirstFolder
    Send-Keys $key
    Set-FieldText $dest
    Send-Keys '^a'
    Assert-Selection $dest
    Save-Frame "$label-entry"
    Send-Keys '{ENTER}'
}
function Confirm-Trash([bool]$cancel,[string]$label){
    Select-FirstFolder
    Send-Keys '{DELETE}'
    Wait-Check 'owned native recoverable folder prompt' {
        $d=[S5Gui]::GetForegroundWindow()
        $d -ne $hwnd -and [S5Gui]::Owner($d) -eq $proc.Id -and
            [S5Gui]::Button($d,'Move to trash') -ne 0 -and [S5Gui]::Button($d,'Cancel') -ne 0
    }
    $dialog=[S5Gui]::GetForegroundWindow()
    Save-Frame $label $dialog
    Assert-Focus $dialog
    if ($cancel){ [Windows.Forms.SendKeys]::SendWait('{ESC}') }
    else {
        $button=[S5Gui]::Button($dialog,'Move to trash')
        if (!$button){throw 'Missing positive trash action'}
        [void][S5Gui]::SendMessage($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
    }
    Wait-Check 'return to Explorer' { ![S5Gui]::IsWindowVisible($dialog) -and [S5Gui]::GetForegroundWindow() -eq $hwnd }
    Write-Observation 'confirm-trash' @{cancel=$cancel;hwnd=$dialog.ToInt64()}
}
# Track each catalog epoch in this one NXMD instance using the retained verbose
# log. A replacement must wait until the old worker has relinquished its callback.
function Get-ReviewCatalog {
    $log=@(Get-ChildItem -LiteralPath "$install/data/logs" -File -Filter "nxmd-*-$($proc.Id).log")
    if (!$log.Count){return $null}
    if ($log.Count -ne 1){throw 'Ambiguous catalog log for this process'}
    $text=Read-SmokeSnapshot $log[0].FullName
    if (!$text){return $null}
    if ($text -match 'Catalog watcher release unconfirmed|Catalog worker panicked|CancelIo failed|panicked at'){throw 'Unconfirmed catalog shutdown or application panic'}
    $sequence=@([regex]::Matches($text,'catalog (\d+) (initial|ready|retired)\b') | ForEach-Object {$_.Value})
    $joins=[regex]::Matches($text,'catalog shutdown joined').Count
    return [ordered]@{pid=$proc.Id;epochs=$sequence;joins=$joins}
}
function Confirm-ReviewCatalog([string]$name,[int]$count,[switch]$Exit) {
    $events=@(foreach($i in 1..$count) {
        "catalog $i initial"
        "catalog $i ready"
        if ($Exit -or $i -lt $count) {"catalog $i retired"}
    })
    $expected=$events -join '|'
    $deadline=[Diagnostics.Stopwatch]::StartNew()
    do {
        $state=Get-ReviewCatalog
        if ($state -and ($state.epochs -join '|') -ceq $expected -and $state.joins -eq [int]$Exit.IsPresent){break}
        if ($proc.HasExited -or $deadline.Elapsed.TotalSeconds -gt 12) {
            Write-Observation "catalog-failure-$name" @{observed=$state;expected=$events}
            throw "Catalog ownership not verified at $name"
        }
        Start-Sleep -Milliseconds 53
    } while ($true)
    Write-Observation "catalog-$name" $state
}
function Measure-ReviewCatalog([string]$stage,[int]$epochs,[int]$targetMs) {
    Confirm-ReviewCatalog $stage $epochs
    while ($settle.ElapsedMilliseconds -lt $targetMs){Start-Sleep -Milliseconds 17}
    # Re-check the settled publication even on the final idle controls.
    Assert-Focus
    $state=Get-WorkspaceState
    if (!$state -or $state.active -ne 0 -or ($state.tabs -join '|') -cne ($remaining -join '|') -or
        $state.version -ne 5 -or $state.vault.current -cne $vault){throw "Unexpected workspace at $stage"}
    $proc.Refresh()
    $counter=[ordered]@{
        stage=$stage;epochs=$epochs;time=[datetime]::UtcNow.ToString('o');pid=$proc.Id
        target_ms=$targetMs;settled_ms=$settle.Elapsed.TotalMilliseconds;hwnd=$hwnd.ToInt64()
        width=$client.Width;height=$client.Height;handles=$proc.HandleCount;threads=$proc.Threads.Count
        gdi=[S5Gui]::GetGuiResources($proc.Handle,0);user=[S5Gui]::GetGuiResources($proc.Handle,1)
        private=$proc.PrivateMemorySize64;working_set=$proc.WorkingSet64;cpu_ms=$proc.TotalProcessorTime.TotalMilliseconds
    }
    if ($counter.user -lt 1 -or $counter.gdi -lt 1){throw "Missing GUI counters at $stage"}
    $result.resources+=@($counter)
    Write-Observation 'catalog-resources' $counter
    $limits=@{handles=8;threads=2;user=4;gdi=4}
    foreach($kind in $limits.Keys) {
        $delta=[long]$counter[$kind]-[long]$result.resources[0][$kind]
        if ($delta -ge $limits[$kind]) {
            $flag=@{stage=$stage;resource=$kind;warm_delta=$delta;threshold=$limits[$kind]}
            $result.investigate+=@($flag)
            Write-Observation 'catalog-monitoring-trigger' $flag
        }
    }
    Write-Report
}
function Test-ReviewLifecycle {
    $result.resources=@()
    $result.investigate=@()
    $epochs=2 # Initial load and the verified Unicode rename.
    $settle=[Diagnostics.Stopwatch]::StartNew()
    Measure-ReviewCatalog 'warm' $epochs 1200
    foreach($cycle in 1..4){
        $old=$name
        foreach($next in @('02Survey',$name)){
            $label="cycle-$cycle-$next"
            Invoke-FolderEntry '{F2}' $next $label
            Wait-Check "rename completed at $label" {
                (Test-Path -LiteralPath "$vault/$next/Task.md") -and !(Test-Path -LiteralPath "$vault/$old")
            }
            $epochs++
            Confirm-ReviewCatalog "renamed-$label" $epochs
            Assert-Expansion $label @($next)
            Assert-Caret "$next\Task.md" 2 $original
            Assert-Tree $label "$vault/$next"
            Assert-Tabs $label 0 $remaining
            $old=$next
        }
        $settle=[Diagnostics.Stopwatch]::StartNew()
        Measure-ReviewCatalog "cycle-$cycle" $epochs 1200
    }
    Measure-ReviewCatalog 'idle-3s' $epochs 3000
    Measure-ReviewCatalog 'idle-6s' $epochs 6000
    if ($result.resources.Count -ne 7){throw 'Missing catalog lifecycle samples'}
    Assert-Expansion 'settled' @($name)
    Assert-Tree 'settled' "$vault/$name"
    Save-Frame 'renamed-settled'
}
function Test-Folders {
    $remaining=@('Weather.md','Inbox.md')
    $root="$vault/00Draft"
    $tree=@(Get-TreeReceipt $root)
    if ($tree.Count -ne 5){throw 'Unexpected folder fixture'}
    Write-Observation 'tree-original' @{path=$root;items=$tree}
    $name='01書稿'
    $dest='Target\Fieldwork'
    Start-NativeApp
    Assert-Tabs 'launched' 0 $tabs
    Send-Keys '^{HOME}'
    Send-Keys '{RIGHT 2}'
    Assert-Caret $task 2 $original
    Select-FirstFolder
    Send-Keys '{RIGHT}'
    Assert-Expansion 'expanded' @('00Draft')
    Save-Frame 'open-descendant'
    Send-Keys '{F2}'
    Save-Frame 'open-descendant-refusal'
    Assert-Tree 'open-refusal' $root
    Assert-Tabs 'open-refusal' 0 $tabs
    Send-Keys '{TAB}'
    Send-Keys '^w'
    Assert-Tabs 'descendant-closed' 0 $remaining
    Invoke-FolderEntry '{F2}' $name 'rename'
    Wait-Check 'renamed to requested Unicode spelling' {
        (Test-Path -LiteralPath "$vault/$name/Task.md") -and !(Test-Path -LiteralPath $root)
    }
    Assert-Expansion 'renamed' @($name)
    Assert-Caret "$name\Task.md" 2 $original
    Assert-Tree 'renamed' "$vault/$name"
    Assert-Tabs 'renamed' 0 $remaining
    Save-Frame 'renamed'
    Test-ReviewLifecycle
    $targetId=[S6Review]::Identity("$vault/Target")
    Invoke-FolderEntry '^m' 'Target' 'collision'
    Wait-Check 'positive collision refusal' {
        @(Get-ChildItem -LiteralPath "$install/data/logs" -File -Filter '*.log' | Where-Object {
            (Read-SmokeSnapshot $_.FullName) -match 'Folder action: A file or folder already has that name'
        }).Count -gt 0
    }
    Confirm-ReviewCatalog 'collision-refusal' 11
    Save-Frame 'collision-refusal'
    Assert-Tree 'collision-refusal' "$vault/$name"
    if ([S6Review]::Identity("$vault/Target") -ne $targetId){throw 'Existing destination replaced'}
    Assert-Expansion 'collision-refusal' @($name)
    Invoke-FolderEntry '^m' 'Target/Fieldwork' 'move'
    Wait-Check 'moved to requested nested name' {
        (Test-Path -LiteralPath "$vault/$dest/Task.md") -and !(Test-Path -LiteralPath "$vault/$name")
    }
    Assert-Expansion 'moved' @('Target',$dest)
    Assert-Caret "$dest\Task.md" 2 $original
    Assert-Tree 'moved' "$vault/$dest"
    Assert-Tabs 'moved' 0 $remaining
    Confirm-ReviewCatalog 'moved' 12
    Save-Frame 'moved'
    Stop-NativeApp
    Confirm-ReviewCatalog 'moved-exit' 12 -Exit
    Copy-Item -LiteralPath $session -Destination "$out/persisted.json"
    Start-NativeApp
    Confirm-ReviewCatalog 'restored' 1
    Save-Frame 'folders-restored'
    Assert-Tabs 'restored' 0 $remaining
    Assert-Expansion 'restored' @('Target',$dest)
    Assert-Caret "$dest\Task.md" 2 $original
    Assert-Tree 'restored' "$vault/$dest"
    Confirm-Trash $true 'cancel-trash'
    Assert-Tree 'cancelled' "$vault/$dest"
    if (Test-Path -LiteralPath "$vault/.nxmd-trash"){throw 'Cancel created a trash folder'}
    Assert-Expansion 'cancelled' @('Target',$dest)
    Confirm-Trash $false 'confirmed-trash'
    Wait-Check 'recoverable move' {
        !(Test-Path -LiteralPath "$vault/Target") -and (Test-Path -LiteralPath "$vault/.nxmd-trash")
    }
    Assert-Expansion 'trashed' @()
    Confirm-ReviewCatalog 'trashed' 2
    Save-Frame 'trashed'
    Stop-NativeApp
    Confirm-ReviewCatalog 'trashed-exit' 2 -Exit
    $slots=@(Get-ChildItem -Force -LiteralPath "$vault/.nxmd-trash" -Directory)
    if ($slots.Count -ne 1 -or $slots[0].Name -cnotlike 'deleted-*'){throw 'Missing single recoverable trash slot'}
    $retained=Join-Path $slots[0].FullName 'Target'
    if ([S6Review]::Identity($retained) -ne $targetId){throw 'Trash did not retain the destination directory'}
    Assert-Tree 'recovered' (Join-Path $retained 'Fieldwork')
    # Preserve inspection access even on uploaders that omit dot directories.
    Copy-Item -Recurse -LiteralPath $retained -Destination "$out/retained-target"
    $state=Get-WorkspaceState
    if (@($state.carets | Where-Object {$_.path -notin $remaining}).Count){throw 'Stale moved or deleted caret'}
    Assert-Tabs 'final' 0 $remaining
}
Write-Report
# Full diagnostic text is needed for the real bulk-close save attempt witness.
# This process and all of its children use only the generated fixtures.
$env:NXMD_DIAGNOSTICS='verbose'
$ridge=[Convert]::FromBase64String([IO.File]::ReadAllText("$PSScriptRoot/ridge.txt"))
foreach ($case in $Controls){
    if ($summary.results.Contains($case)){throw 'Duplicate control'}
    $out=(New-Item -ItemType Directory -Path "$report/$case").FullName
    $scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    $proc=$null
    $hwnd=[IntPtr]::Zero
    $result=[ordered]@{status='INCOMPLETE'}
    $summary.results[$case]=$result
    Write-Report
    Write-Host "Running independent S6 control $case"
    try {
        $install=(New-Item -ItemType Directory "$scratch/app").FullName
        $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
        $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
        $prefs=Join-Path $install 'data/settings.json'
        $session=Join-Path $config 'session.json'
        $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
        [void](New-Item -ItemType Directory -Force "$vault/00Draft/Field")
        [void](New-Item -ItemType Directory "$vault/Target")
        $task='00Draft\Task.md'
        $tabs=@($task,'Weather.md','Inbox.md')
        $source="Checklist`r`n`r`n- [x] café"
        $note=Join-Path $vault $task
        $weather='[Read the inbox](Inbox.md)'
        $inbox='Review inbox'
        [IO.File]::WriteAllText($note,$source)
        [IO.File]::WriteAllText("$vault/Weather.md",$weather)
        [IO.File]::WriteAllText("$vault/Inbox.md",$inbox)
        [IO.File]::WriteAllBytes("$vault/00Draft/Field/ridge.png",$ridge)
        [IO.File]::WriteAllText("$vault/00Draft/Field/Legend.md","# 方位`r`n`r`n![Ridge](ridge.png)`r`n",[Text.UTF8Encoding]::new($true))
        $original=Get-SourceHash $source
        $initial=[ordered]@{
            version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=$tabs
            active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
        }
        [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
        [IO.File]::WriteAllText($prefs,'{"version":4294967295,"future":"preserve 文字"}')
        $preferencesHash=(Get-FileHash -LiteralPath $prefs).Hash
        Copy-Item -LiteralPath $session -Destination "$out/session-before.json"
        Copy-Item -LiteralPath $prefs -Destination "$out/settings-before.json"
        Copy-Item -Recurse -LiteralPath $vault -Destination "$out/vault-before"
        Write-Observation 'fixture' @{source=$original;path=$task;settings=$preferencesHash}
        switch ($case) {
            'writing' { Test-Writing }
            'folders' { Test-Folders }
            default { throw "Unsupported control $case" }
        }
        if (!$proc -or !$proc.HasExited -or $proc.ExitCode -ne 0){throw 'Missing successful final process exit'}
        Assert-SettingsIntact
        if ((Get-DraftPath) -or (Read-SmokeSnapshot "$vault/Weather.md" -Hash) -ne (Get-SourceHash $weather) -or
            (Read-SmokeSnapshot "$vault/Inbox.md" -Hash) -ne (Get-SourceHash $inbox)){
            throw 'Unexpected recovery record or changed unrelated Markdown'
        }
        Write-Observation 'final' (Get-WorkspaceState)
        $result.status='PASS'
    } catch {
        $result.status='FAIL'
        $result.reason=$_.Exception.Message
        $result.stack=$_.ScriptStackTrace
        Write-Host "FAILED $case $($result.reason) $($result.stack)"
        Write-Observation 'failure' $result
        if ($proc -and !$proc.HasExited){
            $front=[S5Gui]::GetForegroundWindow()
            if ([S5Gui]::Owner($front) -eq $proc.Id){
                try {Save-Frame 'failure' $front} catch {Write-Observation 'capture-error' $_.Exception.Message}
            }
        }
    } finally {
        if ($proc -and !$proc.HasExited){
            $proc.Kill()
            if(!$proc.WaitForExit(8000)){throw 'Failed to retire fixture process'}
        }
        if($proc){$proc.Dispose()}
        Write-Report
        if(Test-Path "$scratch/app/data"){Copy-Item -Recurse -Force -LiteralPath "$scratch/app/data" -Destination "$out/final-data"}
        if(Test-Path "$scratch/Fieldwork"){Copy-Item -Recurse -Force -LiteralPath "$scratch/Fieldwork" -Destination "$out/final-vault"}
        Remove-Item -Recurse -Force -LiteralPath $scratch
    }
    Write-Host "$case $($result.status)"
}
[Windows.Forms.Clipboard]::Clear()
$failed=@($summary.results.Keys | Where-Object {$summary.results[$_].status -ne 'PASS'})
if ($failed.Count -or !$summary.results.Count){throw "S6 independent failures $($failed -join ', ')"}
Write-Host "Completed $($summary.results.Count) independent S6 scenarios"
