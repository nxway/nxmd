# In-flight ReplaceFileW can briefly move the old name to its backup. Readers
# observing autosave must allow delete sharing and wait for a committed snapshot.
function Read-SmokeSnapshot([string]$Path, [switch]$Hash) {
    try {
        $stream=[IO.File]::Open($Path,'Open','Read',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    } catch [IO.FileNotFoundException] { return $null }
    catch [IO.IOException] {
        # ReplaceFileW itself can briefly own an incompatible handle.
        $code=$_.Exception.GetBaseException().HResult -band 0xffff
        if ($code -in 32,33) { return $null }
        throw
    }
    try {
        if ($Hash) { return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)) }
        $reader=[IO.StreamReader]::new($stream, [Text.Encoding]::UTF8, $true)
        try { return $reader.ReadToEnd() } finally { $reader.Dispose() }
    } finally { $stream.Dispose() }
}
