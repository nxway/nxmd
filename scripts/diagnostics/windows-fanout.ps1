# Keep note count small while deliberately changing directory fan-out. Observe the same PID after retirement.
. "$PSScriptRoot/../audit/f4-lab.ps1"
. "$PSScriptRoot/../audit/f4-interaction.ps1"
$flat=(New-Item -ItemType Directory (Join-Path $root 'flat')).FullName
$wide=(New-Item -ItemType Directory (Join-Path $root 'wide')).FullName
foreach ($v in $flat,$wide) {[IO.File]::WriteAllText("$v/00.md","owner "+[IO.Path]::GetFileName($v))}
foreach ($i in 0..255) { $d=[IO.Directory]::CreateDirectory((Join-Path $wide ('grp-{0:d3}' -f $i))); [IO.File]::WriteAllText((Join-Path $d 'duplicate.md'),"wide $i") }
$tool=(Get-Command handle64.exe -ErrorAction SilentlyContinue).Source
if (!$tool) {
    $tool=Join-Path $root 'handle64.exe'
    Invoke-WebRequest 'https://live.sysinternals.com/handle64.exe' -OutFile $tool -TimeoutSec 30
    $signature=Get-AuthenticodeSignature $tool
    if($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {throw 'Handle signature unavailable'}
}
function Observe($name) {
    $app.Refresh()
    & $tool -accepteula -nobanner -s -p $app.Id *> "$results/handles-$name.txt"
    & $tool -accepteula -nobanner -a -p $app.Id *> "$results/named-$name.txt"
    $paths=@(Select-String -Path "$results/named-$name.txt" -SimpleMatch "$wide\grp-").Count
    Event 'census' @{name=$name;pid=$app.Id;gross=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;working=$app.WorkingSet64;wideDirectoryObjects=$paths}
    return $paths
}
try {
    Open-App $flat @('00.md')
    Copy-All 'owner flat'
    $null=Observe 'initial'
    foreach ($cycle in 1..3) {
        Switch-Vault $wide
        # The 256 folders precede files in Explorer. Quick Open resolves all duplicates from the catalog.
        Key '^p'; [Windows.Forms.Clipboard]::SetText('grp-255/duplicate.md'); Key '^v'
        Start-Sleep -Seconds 2
        Key '{ENTER}'
        Wait-Until { $s=Current; $s.tabs.Count -eq 1 -and $s.tabs[$s.active].Replace('\','/') -ceq 'grp-255/duplicate.md' } 'unique wide catalog target'
        Copy-All 'wide 255'
        $wideCount=Observe "wide-$cycle"
        if ($wideCount -lt 256) {throw "Could not attribute the 256 watched directories: $wideCount"}
        Switch-Vault $flat
        # Session publication can precede the catalog row becoming a mouse target.
        # Obtain the original row's paint receipt, then send exactly one click.
        Wait-Until {
            $point=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,52,119)
            $bmp=[Drawing.Bitmap]::new(76,16)
            $g=[Drawing.Graphics]::FromImage($bmp)
            try {
                $g.CopyFromScreen($point[0],$point[1]-8,0,0,$bmp.Size)
                $ink=0
                for($y=0;$y -lt 16;$y+=2){for($x=0;$x -lt 76;$x+=2){
                    $c=$bmp.GetPixel($x,$y)
                    if ($c.R -gt 100 -and $c.G -gt 110 -and $c.B -gt 90){$ink++}
                }}
                $ink -ge 8
            }finally{$g.Dispose();$bmp.Dispose()}
        } 'flat vault first Explorer row painted'
        Click-Row 0 '00.md' 
        Copy-All 'owner flat'
        Start-Sleep -Seconds 3
        $after=Observe "flat-$cycle"
        if ($after -ne 0) {throw "Previous vault still owns $after named directory handles"}
    }
    Start-Sleep -Seconds 25
    $null=Observe 'idle'
    Close-App
} finally {
    if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
    Capture-Lab
}
