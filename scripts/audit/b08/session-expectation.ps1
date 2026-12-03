# Construct the switch result from the source session before opening the picker.
function Get-ExpectedSwitchJson([string]$priorJson,[string]$destination) {
    $old = ConvertFrom-Json -AsHashtable -InputObject $priorJson
    $recent = @($destination; foreach ($path in $old['recent']) {
        if ($path -cne $destination) { $path }
    })
    $state = [ordered]@{
        vault = $destination
        recent = @($recent | Select-Object -First 10)
        tabs = @()
        active = 0
        sidebar_width = if ($old.Contains('sidebar_width')) { $old['sidebar_width'] } else { 256.0 }
        sidebar_visible = if ($old.Contains('sidebar_visible')) { $old['sidebar_visible'] } else { $true }
    }
    ConvertTo-Json -InputObject $state -Compress
}

function Test-PublishedSwitch([string]$sessionPath,[string]$expectedJson) {
    $published = Read-SmokeSnapshot $sessionPath
    if (!$published) { return $false }
    # Deep equality compares object members, JSON value types and array order.
    # Parse the publication as written so absent fields can never acquire defaults.
    [System.Text.Json.Nodes.JsonNode]::DeepEquals(
        [System.Text.Json.Nodes.JsonNode]::Parse($published),
        [System.Text.Json.Nodes.JsonNode]::Parse($expectedJson))
}
