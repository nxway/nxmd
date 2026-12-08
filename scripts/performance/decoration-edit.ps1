# Run from the pinned audit driver's checkout with its verified package/ directory.
param([Parameter(Mandatory)][string]$Lab)
. "$Lab/scripts/audit/f4-lab.ps1"
. "$Lab/scripts/audit/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'rich-edits')).FullName
$row=('**bold** and *italic* with ~~strike~~, `code`, [heading](#title), [[Title]], é שלום 東京 👩‍💻 ' * 24)
$text="# Title`r`n`r`n" + (($row + "`r`n`r`n") * 12) + $row
$note=Join-Path $v '00.md'
[IO.File]::WriteAllText($note,$text)
$original=(Get-FileHash $note).Hash
Open-App $v @('00.md')
try {
    Copy-All $text
    foreach($sample in 0..15) {
        Key '^{END}'
        [Windows.Forms.Clipboard]::SetText([Guid]::NewGuid().ToString())
        $watch=[Diagnostics.Stopwatch]::StartNew()
        Key 'q'
        Key '+{LEFT}'
        Key '^c'
        Wait-Until {Test-ClipboardText 'q'} 'exact edited grapheme'
        $ms=$watch.Elapsed.TotalMilliseconds
        Save-Exact $note ($text+'q')
        Key '^z'
        Save-Exact $note $text
        Event 'rich-edit' @{warmup=($sample -eq 0);sample=$sample;ms=$ms;sha256=$original}
    }
    Copy-All $text
    if ((Get-FileHash $note).Hash -cne $original){throw 'Rich edit changed source bytes'}
} finally { Close-App }
