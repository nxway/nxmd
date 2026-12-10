param($Root)
$ErrorActionPreference='Stop'
$official='https://download.sysinternals.com/files/ProcessMonitor.zip'
$archive='https://web.archive.org/web/20261201050407id_/https://download.sysinternals.com/files/ProcessMonitor.zip'
$older='97330813853E0E514A11EE16A47D4C6FE90148FAE834649839AFB30487CC8B0B'
$newer='AA4F217C0A6F9E9021050B51EB289EB11280EC5A5A1EE9816B40935489F38DEF'
$zip=Join-Path $Root 'distribution.zip'
$log=@()
foreach ($source in $archive,$official) {
    try {
        Invoke-WebRequest $source -OutFile $zip -TimeoutSec 20 -MaximumRetryCount 0
        $digest=(Get-FileHash $zip).Hash
        $log+=@{url=$source;sha256=$digest}
        if ($digest -eq $older) {$name='Procmon64.exe';break}
        if ($source -eq $official -and $digest -eq $newer) {$name='procmonc64.exe';break}
    } catch { $log+=@{url=$source;error=$_.Exception.Message} }
}
$log|ConvertTo-Json|Set-Content raw/acquisition.json
if (!$name) {throw 'No distribution matches a provenance pin'}
Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $Root 'tool')
$binary=Join-Path $Root "tool/$name"
if ($name -eq 'procmonc64.exe' -and (Get-FileHash $binary).Hash -ne 'DCA474A6C01273CB4447FBECF50F2BC3811BBF05B404AE3DF14A560544C8C355') {throw 'Console tool identity differs'}
$binary
