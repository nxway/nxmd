$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
New-Item -ItemType Directory -Force evidence | Out-Null
foreach ($side in 'baseline','candidate') {
    $pin = [Environment]::GetEnvironmentVariable($side.ToUpperInvariant()).Split(',')
    if ($pin.Count -ne 4 -or $pin[0] -cnotmatch '^[0-9a-f]{40}$' -or $pin[1] -cnotmatch '^[1-9][0-9]+$' -or $pin[2] -cnotmatch '^[0-9a-f]{64}$' -or $pin[3] -cnotmatch '^[0-9a-f]{64}$') { throw "Invalid $side commit,artifact,zip,exe pin" }
    $commit,$artifact,$zipHash,$exeHash = $pin
    $api = "https://api.github.com/repos/$env:GITHUB_REPOSITORY/actions"
    $headers = @{ Authorization = "Bearer $env:GH_TOKEN"; 'X-GitHub-Api-Version' = '2022-11-28' }
    $meta = Invoke-RestMethod "$api/artifacts/$artifact" -Headers $headers
    $meta | ConvertTo-Json -Depth 10 | Set-Content "evidence/$side-artifact.json"
    if ($meta.expired -or $meta.name -cnotlike "nxmd-windows-x64-*-$commit" -or $meta.digest -cne "sha256:$zipHash" -or $meta.workflow_run.head_sha -cne $commit -or [string]$meta.id -cne $artifact) { throw "Unexpected $side Actions artifact provenance" }
    $run = Invoke-RestMethod "$api/runs/$($meta.workflow_run.id)" -Headers $headers
    $run | Select-Object id,html_url,path,head_branch,head_sha,event,status,conclusion | ConvertTo-Json | Set-Content "evidence/$side-run.json"
    if ($run.path -cne '.github/workflows/windows.yml' -or $run.head_sha -cne $commit) { throw "Unexpected $side packaging workflow" }
    $zip = "$side.zip"
    curl.exe --fail --silent --show-error --location --retry 3 --oauth2-bearer $env:GH_TOKEN "$api/artifacts/$artifact/zip?comparison=$([Guid]::NewGuid().ToString('N'))" --output $zip
    if ($LASTEXITCODE) {throw "$side archive download exited $LASTEXITCODE"}
    if ((Get-FileHash $zip).Hash -ine $zipHash) { throw "$side archive SHA-256 mismatch" }
    Expand-Archive -LiteralPath $zip -DestinationPath $side
    $package = Get-Content "$side/package.json" -Raw | ConvertFrom-Json
    if ($meta.name -cne "nxmd-windows-x64-v$($package.version)-$commit" -or $package.product -cne 'nxmd' -or $package.target -cne 'x86_64-pc-windows-msvc' -or $package.commit -cne $commit -or (Get-Content "$side/commit.txt" -Raw).Trim() -cne $commit -or $package.executable_sha256 -cne $exeHash -or (Get-FileHash "$side/nxmd.exe").Hash -ine $exeHash) { throw "$side shipping package identity mismatch" }
    @{commit=$commit;artifact=$artifact;zip=$zipHash;exe=$exeHash;run=$meta.workflow_run.id;lab=$env:GITHUB_SHA} | ConvertTo-Json | Set-Content "evidence/$side-pin.json"
}
