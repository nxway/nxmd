$ErrorActionPreference='Stop'
$etl="$env:RUNNER_TEMP/receipt.etl"
logman start nx-app-dx -p 'Microsoft-Windows-DXGI' 0xffffffffffffffff 5 -bs 64 -nb 8 64 -o $etl -ets
if($LASTEXITCODE){throw 'DXGI provider'}
try{
    pwsh -NoLogo -NoProfile -STA -File validation/typing.ps1
    $trial=$LASTEXITCODE
}finally{
    logman stop nx-app-dx -ets
    $ids=@(Get-ChildItem results -Filter summary.json -Recurse|ForEach-Object {
        (Get-Content $_.FullName -Raw|ConvertFrom-Json).pid
    }|Sort-Object -Unique)
    tracerpt $etl -summary results/quality.txt -o NUL -y
    Get-WinEvent -Path $etl -Oldest -ErrorAction Stop | Where-Object {$_.ProcessId -in $ids -and $_.ProviderName -eq 'Microsoft-Windows-DXGI' -and $_.Id -in 42,43} | Select-Object ProcessId,Id,@{n='utc';e={$_.TimeCreated.ToUniversalTime().ToString('o')}},ThreadId | Export-Csv 'results/frames.csv' -NoTypeInformation
}
if($trial){throw 'incomplete measurements'}
