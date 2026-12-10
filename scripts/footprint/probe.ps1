param([string]$Root,[string]$RegSubkey)
$ErrorActionPreference='Stop'
foreach ($name in 'portable/data/allowed.txt','vault/Note.md','outside/denied.txt') {
    $file=[IO.File]::Open((Join-Path $Root $name),'CreateNew','Write','Read')
    try {
        $bytes=[Text.Encoding]::UTF8.GetBytes("seed-$name")
        $file.Write($bytes,0,$bytes.Length)
        $file.Flush($true)
    } finally { $file.Dispose() }
}
$key=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($RegSubkey)
try { $key.SetValue('denied','qualification'); $key.Flush() } finally { $key.Dispose() }
