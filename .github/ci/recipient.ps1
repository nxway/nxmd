# Public material only. Custody verification for this fingerprint is recorded in docs/repository.md.
$ErrorActionPreference = 'Stop'
$recipient = 'scripts/footprint/observer.pem'
$cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new((Resolve-Path $recipient).Path)
$fingerprint = $cert.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256)
$now = [DateTime]::UtcNow
if ($fingerprint -cne '1537635706A880A27400E78504AA887726C8E2D48FAE6801DDD0CEA0E3EAD343' -or
    $now -lt $cert.NotBefore.ToUniversalTime() -or $now -ge $cert.NotAfter.ToUniversalTime()) {
    throw 'Footprint recipient changed or outside validity. Verify owner custody before capture.'
}
Get-Command 7z,openssl -ErrorAction Stop | Select-Object Name, Source
$probe = Join-Path $env:RUNNER_TEMP 'recipient-probe.cms'
openssl cms -encrypt -binary -aes-256-cbc -in $recipient -out $probe -outform DER $recipient
if ($LASTEXITCODE -or !(Get-Item $probe).Length) { throw 'CMS preflight failed before capture' }
Write-Host "Footprint recipient $fingerprint valid until $($cert.NotAfter.ToUniversalTime().ToString('o'))"
