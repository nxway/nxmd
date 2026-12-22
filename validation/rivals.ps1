# Disposable Windows runner only. Verify against GitHub release digest AND winget manifest.
$ErrorActionPreference='Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Only use disposable GitHub-hosted Windows runners'
}
$base=Join-Path $env:RUNNER_TEMP 'scale-portable'
New-Item $base -ItemType Directory | Out-Null
$rivals=[ordered]@{}
function Pinned([string]$name,[string]$release,[string]$pin,[string]$manifest) {
    $package=Join-Path $base $name
    curl.exe --max-time 150 --proto '=https' --proto-redir '=https' -fsSL "https://github.com/$release" -o $package
    if($LASTEXITCODE -or (Get-FileHash $package).Hash -ine $pin){throw "Missing or incorrect $name"}
    $available=(Invoke-WebRequest -UseBasicParsing -Uri "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/$manifest" -TimeoutSec 35).Content
    if($available -is [byte[]]){$available=[Text.Encoding]::UTF8.GetString($available)}
    if($available -inotmatch $pin){throw "Winget pin missing for $name"}
    return $package
}
function Identify([string]$full) {
    $it=Get-Item -LiteralPath $full
    $sign=Get-AuthenticodeSignature -LiteralPath $full
    return [ordered]@{path=$it.FullName;sha=(Get-FileHash $it.FullName).Hash;version=$it.VersionInfo.FileVersion;signature=[string]$sign.Status;signer=$sign.SignerCertificate.Subject}
}
try {
    $np=Identify "$env:SystemRoot\System32\notepad.exe"
    if($np.signature -ne 'Valid' -or $np.signer -notmatch 'Microsoft'){throw 'Notepad signature unavailable'}
    $rivals['NP']=$np
} catch {$rivals['NP']=@{unavailable=$_.Exception.Message}}
try {
    $package=Pinned 'npp.zip' 'notepad-plus-plus/notepad-plus-plus/releases/download/v8.9.9.1/npp.8.9.9.1.portable.x64.zip' 'cbcefa34677e10fe6dd19802f7d6b3b9860cd6de62afeaae7680e09c51b47779' 'n/Notepad%2B%2B/Notepad%2B%2B/8.9.9.1/Notepad%2B%2B.Notepad%2B%2B.installer.yaml'
    Expand-Archive -Path $package -DestinationPath "$base\npp"
    if(!(Test-Path "$base\npp\doLocalConf.xml")){throw 'Missing portable marker'}
    $rivals['NPP']=Identify "$base\npp\notepad++.exe"
} catch {$rivals['NPP']=@{unavailable=$_.Exception.Message}}
try {
    $package=Pinned 'ob.exe' 'obsidianmd/obsidian-releases/releases/download/v1.15.1/Obsidian-1.15.1.exe' '218c7d30acc065355ce94719dd996d5e2a2347cde3811ea5dc29380583f02b58' 'o/Obsidian/Obsidian/1.15.1/Obsidian.Obsidian.installer.yaml'
    $tool="$env:ProgramFiles\7-Zip\7z.exe"
    & $tool x -y "-o$base\outer" $package '*.7z' -r |Out-Null
    if($LASTEXITCODE){throw 'NSIS extraction unavailable'}
    $inner=Get-ChildItem "$base\outer" -Recurse -Filter 'app-64.7z'|Select-Object -First 1
    if(!$inner){throw 'Missing x64 payload'}
    & $tool x -y "-o$base\ob" $inner.FullName|Out-Null
    if($LASTEXITCODE){throw '7zip extraction unavailable'}
    $rivals['OB']=Identify "$base\ob\Obsidian.exe"
} catch {$rivals['OB']=@{unavailable=$_.Exception.Message}}
$rivals|ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM receipts/rivals.json
exit 0
