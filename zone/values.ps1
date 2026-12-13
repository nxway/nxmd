$sub='SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings'
$pol='SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\Internet Settings'
$zone="$sub\ZoneMap"
$names=@('ProxyBypass','IntranetName','UNCAsIntranet','AutoDetect')
$cu=[Microsoft.Win32.Registry]::CurrentUser
$lm=[Microsoft.Win32.Registry]::LocalMachine
function Receipt($tag,$fields){
    [ordered]@{at=[datetime]::UtcNow.ToString('o');stage=$tag;seed=$Seed;route=$Route;data=$fields}|
        ConvertTo-Json -Depth 10 -Compress|Add-Content -LiteralPath $audit -Encoding utf8NoBOM
}
function Read-Zone($hive,$subkey,$items) {
    $k=$hive.OpenSubKey($subkey,$false)
    $state=[ordered]@{keyExists=($null -ne $k);lastWrite=$null;values=[ordered]@{}}
    try {
        if($k){ $state.lastWrite=[ZoneWitness]::Last($k.Handle).ToString() }
        foreach($n in $items){
            $entry=[ordered]@{exists=$false;type=$null;unsigned=$null;hex=$null}
            if($k -and $null -ne $k.GetValue($n,$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)){
                $entry.exists=$true
                $entry.type=$k.GetValueKind($n).ToString()
                if($entry.type -eq 'DWord'){
                    $v=[BitConverter]::ToUInt32([BitConverter]::GetBytes([int]$k.GetValue($n)),0)
                    $entry.unsigned=$v
                    $entry.hex='0x{0:X8}' -f $v
                }
            }
            $state.values[$n]=$entry
        }
        if($k -and $state.lastWrite -ne [ZoneWitness]::Last($k.Handle).ToString()){throw 'Key changed during sample'}
    } finally { if($k){$k.Dispose()} }
    return $state
}
function Mark-Zone($tag){ Receipt $tag (Read-Zone $cu $zone $names) }
function Policy($tag){
    $res=[ordered]@{}
    foreach($h in $cu,$lm){
        $res[$h.Name]=[ordered]@{
            policyZoneMap=Read-Zone $h "$pol\ZoneMap" $names
            machineOnly=Read-Zone $h $pol @('Security_HKLM_only')
            localMachineOnly=Read-Zone $h $sub @('Security_HKLM_only')
        }
    }
    $res.machineZoneMap=Read-Zone $lm $zone $names
    Receipt $tag $res
}
function Prepare-User($vector){
    # Only the four named DWORDs in this one disposable HKCU.
    $k=$cu.CreateSubKey($zone)
    try{
        foreach($n in $names){
            if($null -eq $vector[$n]){$k.DeleteValue($n,$false)}
            else{$k.SetValue($n,[int]$vector[$n],[Microsoft.Win32.RegistryValueKind]::DWord)}
        }
    }finally{$k.Dispose()}
}
$original=Read-Zone $cu $zone $names
$before=@{}
$vector=@{}
foreach($n in $names){
    $entry=$original.values[$n]
    if($entry.exists -and ($entry.type -ne 'DWord' -or $entry.unsigned -notin 0,1)){throw "Unexpected original $n"}
    $before[$n]=$entry.unsigned
    $value=[int]($n -ne 'AutoDetect')
    $vector[$n]=switch($Seed){'matching'{$value} 'different'{1-$value} default{$null}}
}
