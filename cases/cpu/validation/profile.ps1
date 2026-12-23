$ErrorActionPreference='Stop'
$etl="$env:RUNNER_TEMP/receipt.etl"
logman start nx-app-dx -p 'Microsoft-Windows-DXGI' 0xffffffffffffffff 5 -bs 64 -nb 8 64 -o $etl -ets
if($LASTEXITCODE){throw 'DXGI provider'}
try{
    python -u validation/cost.py $env:LANE
    $trial=$LASTEXITCODE
}finally{
    logman stop nx-app-dx -ets
    $ids=@(Get-ChildItem receipts -Filter events.jsonl -Recurse|ForEach-Object {
        Get-Content $_.FullName|ConvertFrom-Json|Where-Object kind -eq 'at'|ForEach-Object {$_.pids[0]}
    }|Sort-Object -Unique)
    tracerpt $etl -summary receipts/quality.txt -o NUL -y
    Get-WinEvent -Path $etl -Oldest -ErrorAction Stop | Where-Object {$_.ProcessId -in $ids -and $_.ProviderName -eq 'Microsoft-Windows-DXGI' -and $_.Id -in 42,43} | Select-Object ProcessId,Id,@{n='utc';e={$_.TimeCreated.ToUniversalTime().ToString('o')}},ThreadId | Export-Csv 'receipts/frames.csv' -NoTypeInformation
}
if($trial){throw 'incomplete measurements'}
