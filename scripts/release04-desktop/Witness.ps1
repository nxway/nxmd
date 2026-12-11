param([string]$Root,[string]$Reg)
$ErrorActionPreference='Stop'
foreach ($name in 'portable\data\allowed.txt','vault\Note.md','outside\denied.txt') {
    $p=Join-Path $Root $name
    $f=[IO.File]::Open($p,'CreateNew','Write','Read')
    try {
        $bytes=[Text.Encoding]::UTF8.GetBytes("seed-$name")
        $f.Write($bytes,0,$bytes.Length)
        $f.Flush($true)
    } finally { $f.Dispose() }
}
$key=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($Reg)
try { $key.SetValue('denied','qualification'); $key.Flush() } finally { $key.Dispose() }
