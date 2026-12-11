"""Generate only disposable driver copies; original source and scorer are retained."""
from pathlib import Path
src=Path('scripts')
here=src/'widget/replay'
def once(s,old,new):
    assert s.count(old)==1,old
    return s.replace(old,new)
gesture=(src/'windows-gesture-smoke.ps1').read_text()
gesture=once(gesture,"$frame=Capture-Images 'gesture-fixture.png'",(here/'geometry.ps1').read_text()+"\n$frame=Capture-Images 'gesture-fixture.png'")
(src/'windows-gesture-matched.ps1').write_text(gesture)
probe=(src/'widget/probe.ps1').read_text()
probe=once(probe,'. "$PSScriptRoot/../windows-gesture-smoke.ps1"',"""Add-Type -Path (Join-Path $PSScriptRoot 'replay/Observer.cs')
. "$PSScriptRoot/../windows-gesture-matched.ps1" """)
start=probe.index('for ($i=-2;')
end=probe.index('Start-Sleep -Seconds 25;',start)
loop=probe[start:end].replace('Widget-Action $i','Trace-Action $i').replace('"warm-open-$i.png"','"supplement-open-$i.png"').replace('Start-Sleep -Seconds 5; Widget-Point $i 5','Start-Sleep -Seconds 5')
loop=once(loop,'$watch.Restart(); Copy-WidgetText $gestureSource',"""[ReplayObserver]::Start()
    try {
        $watch.Restart(); Copy-WidgetText $gestureSource
        $measured=$watch.Elapsed.TotalMilliseconds
    } finally {
        $marks=[ReplayObserver]::Finish()
        @{index=$i;frequency=[ReplayObserver]::Frequency;process_id=$process.Id;marks=$marks} | ConvertTo-Json -Depth 5 -Compress | Add-Content (Join-Path $resultDir 'supplement-qpc.jsonl')
    }""")
loop=once(loop,"'widget-source-copy' $watch.Elapsed.TotalMilliseconds","'widget-source-copy' $measured")
supp=(here/'trace.ps1').read_text()+'\n'+loop
boundary="if ((Get-FileHash $asset).Hash -cne $imageHashes[0] -or (Get-FileHash $late).Hash -cne $imageHashes[1])"
probe=once(probe,boundary,'& {\n'+supp+'\n}\n'+boundary)
(src/'widget/probe-matched.ps1').write_text(probe)
driver=src/'widget-native-smoke.ps1'
driver.write_text(once(driver.read_text(),'/widget/probe.ps1','/widget/probe-matched.ps1'))
