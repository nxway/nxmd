# Both the isolated writer and the shipping capture use the Explorer progress protocol.
if (!('FootprintProgress' -as [type])) { Add-Type -Path "$PSScriptRoot/Progress.cs" }

function Wait-RecordingWitness($Record, $Scratch, $Pml, [ValidateSet('ready','drain','terminal')]$Phase, [string[]]$Markers=@()) {
    $Record.controller=$PID
    $leaf=[guid]::NewGuid().ToString('N')+'.ok'
    $path=Join-Path $Scratch $leaf
    $signal=[ordered]@{path=$path;requested=[DateTime]::UtcNow.ToString('o');progress=@()}
    $Record[$Phase]=$signal
    $file=[IO.File]::Open($path,'CreateNew','Write','Read')
    try {
        $file.WriteByte(1)
        $file.Flush($true)
    } finally { $file.Dispose() }
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do {
        $sample=[ordered]@{ms=$timer.ElapsedMilliseconds}
        try {
            $sample.bytes=([IO.FileInfo]::new($Pml)).Length
            $sample.seen=[FootprintProgress]::Seen($Pml,($Markers+@($leaf)))
        } catch [IO.IOException] {
            $sample.ioCode=$_.Exception.GetBaseException().HResult -band 65535
        }
        $signal.progress+=$sample
        if ($sample.seen) {
            $signal.observed=[DateTime]::UtcNow.ToString('o')
            return
        }
        Start-Sleep -Milliseconds 300
    } while ($timer.Elapsed.TotalSeconds -lt 25)
    throw "No live backing-file progress for $Phase"
}

function Confirm-Recording($Record, $Raw, $Result, [ValidateSet('qualification','product')]$Stage) {
    $Record | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $Raw 'coverage.json') -Encoding utf8NoBOM
    python "$PSScriptRoot/recording.py" $Stage $Raw $Result
    if ($LASTEXITCODE) {throw "Incomplete $Stage recording"}
}
