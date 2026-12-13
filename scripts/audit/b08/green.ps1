# Independent B08 correction control. No observer reads until rename.
param([switch]$Double)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../f4-lab.ps1"
. "$PSScriptRoot/../f4-interaction.ps1"
function CurrentExpected([string[]]$names) {
    $expected=[ordered]@{vault=$v;recent=@($other,$v);tabs=@($names);active=($names.Count-1);sidebar_width=231.0;sidebar_visible=$false}
    return ($expected | ConvertTo-Json -Compress)
}
function ConfirmSnapshot([string]$tag,[string]$expected) {
    $current=[IO.File]::ReadAllBytes($session)
    [IO.File]::WriteAllBytes("$results/$tag.json",$current)
    $state=[Text.Encoding]::UTF8.GetString($current)
    if(![Text.Json.Nodes.JsonNode]::DeepEquals([Text.Json.Nodes.JsonNode]::Parse($state),[Text.Json.Nodes.JsonNode]::Parse($expected))){throw "Wrong six-field snapshot $tag"}
    Event $tag @{hash=(Get-FileHash "$results/$tag.json").Hash;pid=$app.Id;committed=$state}
}
function LaunchStrict {
    if((Get-FileHash $exe).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Executable changed'}
    $psi=[Diagnostics.ProcessStartInfo]::new($exe)
    $psi.UseShellExecute=$false
    $psi.WorkingDirectory=$root
    $script:app=[Diagnostics.Process]::Start($psi)
    Wait-Until {$app.Refresh();$app.MainWindowHandle -ne 0} 'main HWND'
    if((Get-FileHash $app.MainModule.FileName).Hash -ne $env:F4_LC_PACKAGE_HASH){throw 'Wrong executable'}
    [void][F4Window]::SetForegroundWindow($app.MainWindowHandle)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $app.MainWindowHandle} 'main foreground'
    Event 'pid' @{pid=$app.Id;hwnd=$app.MainWindowHandle.ToInt64();foreground=[F4Window]::GetForegroundWindow().ToInt64()}
}
function CopyExpected([string]$text) {
    Copy-All $text
    Event 'exact-copy' @{text=$text;pid=$app.Id;hwnd=[F4Window]::GetForegroundWindow().ToInt64()}
}
Guard
$v=(New-Item -Type Directory (Join-Path $root 'old-vault')).FullName
$other=(New-Item -Type Directory (Join-Path $root 'other')).FullName
$notes=@('neutral','second note.','third note.')
$paths=@('00.md','01.md','02.md')
for($i=0;$i -lt 3;$i++){[IO.File]::WriteAllText("$v/$($paths[$i])",$notes[$i])}
$slot=(New-Item -Type Directory "$profile/recovery-v1/doc-b08" -Force).FullName
[IO.File]::WriteAllBytes("$slot/lease",[byte[]]@())
$draft='untouched recovery Ω'
$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($draft))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='00.md';generation=17;baseline=(Get-FileHash "$v/00.md").Hash.ToLowerInvariant();text=$draft;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$hash} | ConvertTo-Json -Depth 6 | Set-Content "$slot/draft.json" -Encoding utf8NoBOM
$files=@("$v/00.md","$v/01.md","$v/02.md","$slot/draft.json","$slot/lease")
function Proof { ($files | ForEach-Object {(Get-FileHash -LiteralPath $_).Hash}) -join '/' }
$initial=Proof
function AssertHeld {
    # Never attempt to hash a file via a reader that could deny the app's own open handle.
    $stream=[IO.File]::Open("$slot/lease",'Open','ReadWrite',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try {
        if($stream.Length -ne 0){throw 'Expected zero-byte lease'}
        $code=0
        try{$stream.Lock(0,1)}
        catch{$code=$_.Exception.GetBaseException().HResult -band 65535}
        if($code -ne 33){throw "Missing NTFS exclusive lease or unexpected lock error $code"}
        $current=($files[0..3] | ForEach-Object {(Get-FileHash -LiteralPath $_).Hash}) -join '/'
        if($current -cne $initial.Substring(0,$initial.Length-65)){throw 'Live source or recovery bytes changed'}
        Event 'locked' @{pid=$app.Id;bytes=$stream.Length;denied=$code;manifest=$current}
    } finally { $stream.Dispose() }
}
$count=if($Double){3}else{2}
$prior=CurrentExpected $paths[0..($count-1)]
$expected=CurrentExpected @('00.md')
# The only driver write of any session, before process creation.
[IO.File]::WriteAllText($session,$prior)
Event 'frozen' @{prior=$prior;expected=$expected;proof=$initial}
$held=$watch=$null
try{
    LaunchStrict
    $first=$app.Id
    CopyExpected $notes[$count-1]
    ConfirmSnapshot 'before' $prior
    $watch=[B08Publication]::new($session)
    $held=[IO.File]::Open($session,'Open','Read',[IO.FileShare]::ReadWrite)
    $clock=[Diagnostics.Stopwatch]::StartNew()
    Event 'hold' @{pid=$PID;share='ReadWrite';handle=$held.SafeFileHandle.DangerousGetHandle().ToInt64()}
    for($i=($count-2);$i -ge 0;$i--){
        Key '^w'
        CopyExpected $notes[$i]
    }
    ConfirmSnapshot 'during' $prior
    if((Get-FileHash "$results/before.json").Hash -ne (Get-FileHash "$results/during.json").Hash){throw 'Bytes changed under denial'}
    $held.Dispose()
    $held=$null
    $released=$clock.Elapsed.TotalMilliseconds
    Event 'released' $released
    Wait-Until {$watch.Consume() -and (Test-PublishedSwitch $session $expected)} 'observed rename and six fields'
    $published=$clock.Elapsed.TotalMilliseconds
    Event 'observed' @{hold_ms=$released;release_to_observed_ms=$published-$released;total_ms=$published}
    if($published -gt 15000){throw 'Publication deadline exceeded'}
    $watch.Dispose()
    $watch=$null
    ConfirmSnapshot 'published' $expected
    AssertHeld
    $app.Kill();$app.WaitForExit();$script:app=$null
    if((Proof) -cne $initial){throw 'Post-kill manifest'}
    if((Get-FileHash $session).Hash -ne (Get-FileHash "$results/published.json").Hash){throw 'Bytes changed after kill'}
    LaunchStrict
    if($app.Id -eq $first){throw 'Ambiguous PID identity'}
    CopyExpected 'neutral'
    ConfirmSnapshot 'restart' $expected
    AssertHeld
    Close-App
    if((Proof) -cne $initial){throw 'Final manifest'}
    if((Get-FileHash $session).Hash -ne (Get-FileHash "$results/published.json").Hash){throw 'Final session bytes changed'}
    Event 'complete' @{manifest=$initial;first=$first}
} finally {
    if($held){$held.Dispose()}
    if($watch){$watch.Dispose()}
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}
