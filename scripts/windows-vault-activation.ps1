# Replay the independent duplicate-name gestures in a fresh portable installation.
$firstPath = 'A 東京/Notes/План.md'
$secondPath = 'B café/Notes/План.md'
$firstHash = (Get-FileHash (Join-Path $vault $firstPath)).Hash
$secondHash = (Get-FileHash (Join-Path $vault $secondPath)).Hash
function ActivePath {
    $session = (Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
    $session.tabs[$session.active].Replace('\','/')
}

Key '^+f'
$null = Scan 'strasse-43' 2 'two selectable notes'
$rowA = Wait-Row $true
Key '{DOWN}'
Wait-ImageCondition { (Wait-Row $true) -gt $rowA } 'Missing second result row'
$rowB = Wait-Row $true
Key '{UP}'
Wait-ImageCondition { (Wait-Row $true) -eq $rowA } 'Missing first result row'

$watch = [Diagnostics.Stopwatch]::StartNew()
if ($VaultActivation -eq 'keyboard') {
    Wait-SmokeForeground $mainWindow
    [VaultFrame]::ActivateNextResult()
} else {
    [NativeSmoke]::Click($mainWindow,42,$rowA+5)
    $firstMs = $watch.Elapsed.TotalMilliseconds
    if ($VaultActivation -eq 'serial') {
        Wait-ImageCondition { (ActivePath) -ceq $firstPath } 'First click did not open A'
        Start-Sleep -Milliseconds 750
    }
    [NativeSmoke]::Click($mainWindow,42,$rowB+10)
}
$sentMs = $watch.Elapsed.TotalMilliseconds
$until = [DateTime]::UtcNow.AddSeconds(12)
do {
    Assert-Alive
    $seen = ActivePath
    if ($seen -ceq $secondPath) { break }
    Start-Sleep -Milliseconds 100
} while ([DateTime]::UtcNow -lt $until)
$bmp = Capture-Images 'last-opened.png'
$bmp.Dispose()
$session = (Read-SmokeSnapshot (Join-Path $config 'session.json')) | ConvertFrom-Json
@{mode=$VaultActivation;firstMs=$firstMs;sentMs=$sentMs;actual=$seen;expected=$secondPath;session=$session;row1=$rowA;row2=$rowB} |
    ConvertTo-Json -Depth 4 | Set-Content (Join-Path $resultDir 'ordered.json')
if ($seen -cne $secondPath) { throw "Latest result activation targeted B, persisted active tab was $seen" }

$expectedTabs = if ($VaultActivation -eq 'serial') { @('Smoke.md',$firstPath,$secondPath) } else { @('Smoke.md',$secondPath) }
$actualTabs = @($session.tabs | ForEach-Object { $_.Replace('\','/') })
if (($actualTabs -join '|') -cne ($expectedTabs -join '|') -or $session.active -ne ($expectedTabs.Count-1)) {
    throw "Unexpected intermediate navigation or wrong active index: $actualTabs / $($session.active)"
}
# Inspect the actual input owner with a sentinel; end at the query caret.
function Assert-QueryText([string]$expected) {
    Key '^a'
    [Windows.Forms.Clipboard]::SetText('query-focus-sentinel')
    Key '^c'
    Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq $expected } "Expected focused query '$expected'"
    Key '{END}'
}
Key 'x'
Assert-QueryText 'strasse-43x'
Key '^z'
Assert-QueryText 'strasse-43'
Key '^y'
Assert-QueryText 'strasse-43x'
Key '{BACKSPACE}'
Key '{HOME}'
Key '{DELETE}'
Assert-QueryText 'trasse-43'
Query '東京'
Assert-QueryText '東京'
Key '{ESC}'
Key '+{END}'
[Windows.Forms.Clipboard]::SetText('sentinel')
Key '^c'
Wait-ImageCondition { [Windows.Forms.Clipboard]::GetText() -ceq 'Straße-43 in B café' } 'Wrong caret or clipboard payload after activation'
if ((Get-FileHash $note).Hash -cne $before -or (Get-FileHash (Join-Path $vault $firstPath)).Hash -cne $firstHash -or
    (Get-FileHash (Join-Path $vault $secondPath)).Hash -cne $secondHash) { throw 'Activation changed note bytes' }
if (@(Get-ChildItem (Join-Path $installation 'data') -Filter 'draft.json' -Recurse).Count) { throw 'Activation created a recovery draft' }
@{queryFocus='typed, undo, redo, backspace, delete, paste, copy';sha256=(Get-FileHash $exe).Hash;clipboard=[Windows.Forms.Clipboard]::GetText();tabs=$actualTabs;active=$session.active;firstNoteSHA256=$firstHash;secondNoteSHA256=$secondHash;drafts=0} |
    ConvertTo-Json | Set-Content (Join-Path $resultDir 'verified.json')
