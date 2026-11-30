# Each test launches the packaged binary from its own disposable installation.
function Copy-PortableExecutable([string]$Source, [string]$Directory) {
    New-Item -ItemType Directory -Force $Directory | Out-Null
    $path = Join-Path $Directory 'nxmd.exe'
    Copy-Item -LiteralPath $Source -Destination $path
    return $path
}
