function Observe-Chooser([string]$stage, [string]$expected) {
    $record = [ordered]@{
        stage = $stage; utc = [DateTime]::UtcNow.ToString('o'); expected = $expected
        foreground = [NativeSmoke]::GetForegroundWindow().ToInt64()
        main = $mainWindow.ToInt64()
        session = Read-SmokeSnapshot (Join-Path $config 'session.json')
    }
    try {
        $h = [NativeSmoke]::Dialog($process.Id)
        $record.dialog = $h.ToInt64()
        if ($h -ne [IntPtr]::Zero) {
            Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
            $shell = [Windows.Automation.AutomationElement]::FromHandle($h)
            $items = $shell.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
            $record.controls = @(foreach ($item in $items) {
                $c = $item.Current
                if ($c.Name) { [ordered]@{name=$c.Name; type=$c.ControlType.ProgrammaticName; id=$c.AutomationId} }
            })
        }
    } catch { $record.observerError = $_.Exception.Message }
    ConvertTo-Json -InputObject $record -Depth 6 -Compress | Add-Content (Join-Path $resultDir 'chooser.jsonl')
}
