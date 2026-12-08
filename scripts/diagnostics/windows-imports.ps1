# The catalog changes while a real Quick Open query is focused in one native window.
. "$PSScriptRoot/../windows-quick-open.ps1"
$stage=Join-Path $root 'staged-imports'
python "$PSScriptRoot/imports.py" $stage
if ($LASTEXITCODE) {throw 'Fixture staging failed'}
Copy-Item "$stage/plan.json" (Join-Path $resultDir 'plan.json')
foreach($tier in (Get-Content "$stage/plan.json" -Raw | ConvertFrom-Json)) {
    $base="Batch-$($tier.count)"
    Keys '^p'; $null=Await-Frame $true $true
    Paste-Query ([IO.Path]::GetFileName($tier.relative))
    $null=Await-Frame $true $false
    $time=[Diagnostics.Stopwatch]::StartNew()
    [IO.Directory]::Move((Join-Path $stage $base),(Join-Path $vault $base))
    $null=Await-Frame $true $true $false 60
    $ready=$time.Elapsed.TotalMilliseconds
    Keys '{ENTER}'
    Wait-ImageCondition {(Active-QuickPath) -ceq $tier.relative} 'Published incremental target failed activation'
    $open=$time.Elapsed.TotalMilliseconds
    [Windows.Forms.Clipboard]::SetText('sentinel')
    Assert-EditorText $tier.content
    if ((Get-FileHash (Join-Path $vault $tier.relative)).Hash -ine $tier.sha256) {throw 'Imported note bytes changed'}
    @{count=$tier.count; firstMatchingFrameMs=$ready; publishedSessionMs=$open; clipboardAckMs=$time.Elapsed.TotalMilliseconds; closedState=(Resources $tier.count); source=$tier.sha256} |
        ConvertTo-Json -Compress >> (Join-Path $resultDir 'imports.jsonl')
}
