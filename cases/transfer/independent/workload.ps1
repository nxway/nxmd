# Window coordinate basis and Ctrl+, from the historical corrective desktop
# driver. All path-field input is delivered to the main GPUI window.
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -Path "$PSScriptRoot/Observe.cs"
[void][S5Observation]::SetThreadDpiAwarenessContext([IntPtr](-4))

function Write-ZoneSample([string]$Stage) {
    $record=[ordered]@{
        stage=$Stage; utc=[DateTime]::UtcNow.ToString('o')
        state=[S5Observation]::ObserveZone()
    }
    $record | ConvertTo-Json -Compress -Depth 7 | Add-Content "$evidence/zone.jsonl" -Encoding utf8NoBOM
}

function Confirm-Workspace {
    if ($actor.HasExited -or ![S5Observation]::OnlyWorkspace($hwnd,$actor.Id)) {
        throw 'Expected one visible, foreground workspace for this PID'
    }
}

function Save-Observation([string]$Label) {
    Start-Sleep -Milliseconds 330
    Confirm-Workspace
    Write-ZoneSample $Label
    $bitmap=[Drawing.Bitmap]::new($client.r,$client.b)
    $graphics=[Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($origin.x,$origin.y,0,0,$bitmap.Size)
        $canvas=$bitmap.GetPixel($client.r-32,$client.b-64).Name.Substring(2).ToUpper()
        $bitmap.Save("$output/$Label.png",[Drawing.Imaging.ImageFormat]::Png)
        $actor.Refresh()
        [ordered]@{
            stage=$Label; utc=[DateTime]::UtcNow.ToString('o'); pid=$actor.Id; hwnd=$hwnd.ToInt64()
            dpi=[S5Observation]::GetDpiForWindow($hwnd); width=$client.r; height=$client.b
            canvas=$canvas; handles=$actor.HandleCount; threads=$actor.Threads.Count
            user=[S5Observation]::GetGuiResources($actor.Handle,1)
            gdi=[S5Observation]::GetGuiResources($actor.Handle,0)
            privateBytes=$actor.PrivateMemorySize64; singleForegroundWorkspace=$true
            sha256=(Get-FileHash "$output/$Label.png").Hash
        } | ConvertTo-Json -Compress | Add-Content "$output/frames.jsonl" -Encoding utf8NoBOM
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
}

function Send-WorkspaceKey([string]$Gesture) {
    Confirm-Workspace
    [Windows.Forms.SendKeys]::SendWait($Gesture)
    Start-Sleep -Milliseconds 160
}

function Press-Panel([int]$X,[int]$Y) {
    Confirm-Workspace
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($left+$X),($top+$Y))
    Start-Sleep -Milliseconds 72
    [S5Observation]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 44
    [S5Observation]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($display.Right-2),($display.Bottom-2))
    Start-Sleep -Milliseconds 180
}

function Open-Custom {
    Confirm-Workspace
    [S5Observation]::keybd_event(17,0,0,[UIntPtr]::Zero)
    [S5Observation]::keybd_event(188,0,0,[UIntPtr]::Zero)
    [S5Observation]::keybd_event(188,0,2,[UIntPtr]::Zero)
    [S5Observation]::keybd_event(17,0,2,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 280
    Press-Panel 738 138
}

function Enter-Path([string]$Path) {
    Confirm-Workspace
    [Windows.Forms.Clipboard]::SetText($Path)
    Send-WorkspaceKey '^a'
    Send-WorkspaceKey '^v'
}

function Confirm-Input([string]$Path,[string]$Reference) {
    if ((Get-FileHash -LiteralPath $Path).Hash -cne (Get-FileHash -LiteralPath $Reference).Hash) {
        throw "Changed expected bytes at $Path"
    }
}

function Confirm-TransferFiles($Output,$Directory,$Root) {
    Confirm-Input "$Directory/settings.json" "$Output/imported.json"
    Confirm-Input "$Root/explicit.json" "$Output/export.json"
    foreach ($file in 'incoming.json','occupied.json','invalid.json') {
        Confirm-Input "$Root/$file" "$Output/$file"
    }
    if ((Test-Path "$Root/cancelled.json") -or (Test-Path "$Directory/profile/injected.json")) {
        throw 'Cancelled or protected file was created'
    }
    Copy-Item "$Directory/profile/session.json" "$Output/session.json"
}

function Invoke-SettingsWalk($Actor,$Output,$Directory,$Root) {
    $hwnd=$actor.MainWindowHandle
    $display=[Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    [void][S5Observation]::ShowWindow($hwnd,9)
    [void][S5Observation]::SetForegroundWindow($hwnd)
    if (![S5Observation]::MoveWindow($hwnd,3,3,[Math]::Min(1100,$display.Width-10),
        [Math]::Min(854,$display.Height-10),$true)) {throw 'Failed to place workspace'}
    Start-Sleep -Milliseconds 800
    $origin=New-Object 'S5Observation+Point'
    $client=New-Object 'S5Observation+Rect'
    if (![S5Observation]::GetClientRect($hwnd,[ref]$client) -or
        ![S5Observation]::ClientToScreen($hwnd,[ref]$origin) -or
        [S5Observation]::GetDpiForWindow($hwnd) -ne 96 -or
        $client.r -lt 864 -or $client.b -lt 604) {throw 'Desktop layout unavailable'}
    $left=[int]($origin.x+($client.r-840)/2)
    $top=[int]($origin.y+($client.b-580)/2)
    $settings=Join-Path $directory 'settings.json'
    if (Test-Path $settings) {throw 'Implicit preference publication'}
    Save-Observation 'launched'
    $theme=Get-Content "$PSScriptRoot/graphite.json" -Raw | ConvertFrom-Json
    $theme.colors.canvas='#243728'
    $theme.colors.selection_rgba='#9370EC6A'
    $theme | ConvertTo-Json -Depth 6 | Set-Content "$output/incoming.json" -Encoding utf8NoBOM
    '{"occupied":"must survive"}' | Set-Content "$output/occupied.json" -Encoding utf8NoBOM
    Copy-Item "$PSScriptRoot/invalid.json" "$output/invalid.json"
    foreach ($file in 'incoming.json','occupied.json','invalid.json') {
        Copy-Item -LiteralPath "$output/$file" -Destination "$root/$file"
    }

    Open-Custom
    Save-Observation 'custom'
    Send-WorkspaceKey '^s'
    Save-Observation 'saved-first'
    Copy-Item $settings "$output/initial.json"
    Open-Custom
    # Cancel an export to a new name, then an import of a valid changed palette.
    Press-Panel 698 201
    Save-Observation 'open-export'
    Enter-Path "$Root\cancelled.json"
    Save-Observation 'pending-export'
    Send-WorkspaceKey '{ESC}'
    Save-Observation 'cancel-export'
    if (Test-Path "$Root/cancelled.json") {throw 'Cancelled export created a file'}
    Press-Panel 596 201
    Save-Observation 'open-import'
    Enter-Path "$Root\incoming.json"
    Save-Observation 'pending-import'
    Send-WorkspaceKey '{ESC}'
    Save-Observation 'cancel-import'
    # The archived IA-01 input is a positional array accepted by the rejected build.
    Press-Panel 596 201
    Enter-Path "$Root\invalid.json"
    Send-WorkspaceKey '{ENTER}'
    Save-Observation 'invalid'
    Send-WorkspaceKey '{ESC}'

    Press-Panel 698 201
    Enter-Path "$Directory\profile\injected.json"
    Send-WorkspaceKey '{ENTER}'
    Save-Observation 'protected'
    if (Test-Path "$Directory/profile/injected.json") {throw 'Export entered portable profile'}
    Enter-Path "$Root\occupied.json"
    Send-WorkspaceKey '{ENTER}'
    Save-Observation 'occupied'
    Confirm-Input "$Root/occupied.json" "$Output/occupied.json"
    Enter-Path "$Root\explicit.json"
    Save-Observation 'requested-export'
    Send-WorkspaceKey '{ENTER}'
    Save-Observation 'exported'
    Copy-Item "$Root/explicit.json" "$Output/export.json"

    Press-Panel 596 201
    Enter-Path "$Root\incoming.json"
    Save-Observation 'requested-import'
    Send-WorkspaceKey '{ENTER}'
    Save-Observation 'imported-preview'
    Confirm-Input $settings "$Output/initial.json"
    Send-WorkspaceKey '^s'
    Save-Observation 'saved-final'
    Copy-Item $settings "$Output/imported.json"
    Start-Sleep -Milliseconds 1400
    Save-Observation 'settled'
}
