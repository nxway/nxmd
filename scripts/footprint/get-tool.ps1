param([string]$Root,[string]$Evidence)
$ErrorActionPreference='Stop'
# Microsoft WinGet manifest db7c2dc14af5d66b5a74a6ffdef1cb99fd2db072 records this 4.13 ZIP.
$distribution='97330813853E0E514A11EE16A47D4C6FE90148FAE834649839AFB30487CC8B0B'
$official='https://download.sysinternals.com/files/ProcessMonitor.zip'
$archive="https://web.archive.org/web/20261201050407id_/$official"
$zip=Join-Path $Root 'distribution.zip'
$attempts=@()
$matched=$false
$pinned=Join-Path $env:RUNNER_TEMP 's52-observer/distribution.zip'
if ($Root -ne (Split-Path $pinned)) {
    Copy-Item -LiteralPath $pinned -Destination $zip
    $digest=(Get-FileHash $zip).Hash
    $attempts+=@{url=$archive;sha256=$digest;staged=$true}
    $matched=$digest -eq $distribution
} else {
foreach ($source in @($archive)) {
    try {
        Invoke-WebRequest $source -OutFile $zip -TimeoutSec 75 -MaximumRetryCount 0
        $digest=(Get-FileHash $zip).Hash
        $attempts+=@{url=$source;sha256=$digest}
        if ($digest -eq $distribution) { $matched=$true; break }
    } catch { $attempts+=@{url=$source;error=$_.Exception.Message} }
}
}
$attempts | ConvertTo-Json | Set-Content (Join-Path $Evidence 'acquisition.json')
if (!$matched) {throw 'Qualified 4.13 distribution unavailable'}
Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $Root 'tool')
$binary=Join-Path $Root 'tool/Procmon64.exe'
$signature=Get-AuthenticodeSignature $binary
$identity=@{sha256=(Get-FileHash $binary).Hash;version=(Get-Item $binary).VersionInfo.FileVersion;signer=$signature.SignerCertificate.Subject;status=[string]$signature.Status}
$identity|ConvertTo-Json|Set-Content (Join-Path $Evidence 'observer.json')
if ($identity.sha256 -ne 'AA0B10E936FEEA464348695F8A85A2DCAFD2CB3DABD1D47D8A57E7594783B27B' -or
    $identity.version -ne '4.13' -or $signature.Status -ne 'Valid' -or $identity.signer -notmatch '(?:^|, )O=Microsoft Corporation(?:,|$)') {throw 'Unexpected observer identity or signature'}
$binary
