param([int]$Lane,[ValidateSet("AB","BA")][string]$Order)
$ErrorActionPreference="Stop"
if(!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA'){throw 'Windows interactive STA required'}
. ./native/desktop.ps1
. ./scripts/windows-snapshot.ps1
Add-Type @'
using System.Runtime.InteropServices;
public class PointerReceipt {
 [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
}
'@
if($Lane -eq 2){$width=900;$height=650}
function Fingerprint([string]$s){[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($s)))}
function Read-Selection {
    Send-Keys '^a'
    $sentinel=[guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    $pre=[PointerReceipt]::GetClipboardSequenceNumber()
    $watch=[Diagnostics.Stopwatch]::StartNew()
    Send-Keys '^c'
    do{
        Assert-Focus
        [Windows.Forms.Application]::DoEvents()
        $seq=[PointerReceipt]::GetClipboardSequenceNumber()
        if($pre -ne $seq){
            try{
                $found=[Windows.Forms.Clipboard]::GetText()
                if($found -cne $sentinel){
                    Write-Observation copied @{hash=(Fingerprint $found);ms=$watch.ElapsedMilliseconds;pre=$pre;post=$seq}
                    return $found
                }
            }catch [Runtime.InteropServices.ExternalException]{}
        }
        Start-Sleep -Milliseconds 35
    }while($watch.ElapsedMilliseconds -lt 6000)
    Write-Observation no_change @{ms=$watch.ElapsedMilliseconds;pre=$pre;post=$seq}
}
function Attempt([string]$version,[string]$pattern,[int]$x,[int]$y) {
    $package=if($version -eq 's6'){'artifacts'}else{'baseline'}
    $file=if($version -eq 's6'){'archive'}else{'prior'}
    $auth=Get-Content -Raw "authentication/$file.json"|ConvertFrom-Json
    $case="$version-$pattern-$x-$y"
    $out=(New-Item -ItemType Directory "results/$case").FullName
    $scratch=(New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
    Copy-Item -LiteralPath $package -Destination "$scratch/app" -Recurse
    $install=(Resolve-Path "$scratch/app").Path
    $binary=(Resolve-Path "$install/nxmd.exe").Path
    $ExpectedHash=$auth.exe
    $session="$install/data/profile/session.json"
    New-Item -ItemType Directory -Force "$install/data/profile"|Out-Null
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $note="$vault/East.md"
    $tabs=@('West.md','South.md','East.md','North.md')
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=$tabs
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial|ConvertTo-Json -Depth 6))
    $source=if($pattern -eq 'heading'){"# First`r`n`r`nlast"}else{"First`r`n`r`nlast"}
    foreach($name in $tabs){[IO.File]::WriteAllText("$vault/$name",$name)}
    [IO.File]::WriteAllText($note,$source)
    $result=[ordered]@{pin=$auth;case=$case;version=$version;pattern=$pattern;x=$x;y=$y;lane=$Lane;order=$Order;initial=(Fingerprint $source);expected=(Fingerprint ($source+'xy'));status='INCOMPLETE'}
    $script:proc=$null
    try {
        Start-NativeApp
        $result.pid=$proc.Id
        Send-Keys '^{TAB}';Send-Keys '^{TAB}'
        Wait-Check 'initial tabs' { (Read-SmokeSnapshot $session|ConvertFrom-Json).active -eq 2 }
        if((Read-Selection) -cne $source){throw 'Initial editor unavailable'}
        Send-Keys '^{HOME}'
        Save-Frame 'before'
        if($y -gt 0){Invoke-Click ($client.X+$x) ($client.Y+$y)}
        Send-Keys '^{END}';Send-Keys 'xy'
        $seen=Read-Selection
        Start-Sleep -Milliseconds 1200
        Save-Frame 'observed'
        Copy-Item $note "$out/observed.md"
        $result.observed=(Get-FileHash "$out/observed.md").Hash
        $result.remainedForeground=[S5Gui]::GetForegroundWindow() -eq $hwnd
        if($seen -ceq ($source+'xy')){
            $result.outcome='append'
            Send-Keys '^s'
        }elseif($null -eq $seen -and $result.observed -ceq $result.initial){
            $result.outcome='no-response'
            # Make one affirmative editor focus transfer and test the original input once.
            Invoke-Click ($client.X+315) ($client.Y+135)
            if ((Read-Selection) -cne $source){throw 'Original editor text not intact after refocus'}
            Send-Keys '^{END}';Send-Keys 'xy'
            if ((Read-Selection) -cne ($source+'xy')){throw 'Failure after direct body click'}
            Send-Keys '^s'
            $result.recovered=$true
        }else{throw "Unhandled response $(Fingerprint $seen)"}
        Wait-Check 'post-interaction bytes' {(Read-SmokeSnapshot $note -Hash) -ceq $result.expected}
        Stop-NativeApp
        foreach($name in $tabs){
            if($name -cne 'East.md' -and [IO.File]::ReadAllText("$vault/$name") -cne $name){throw 'Wrong document changed'}
        }
        if((Get-FileHash $note).Hash -cne $result.expected){throw 'Final bytes'}
        if(@(Get-ChildItem "$install/data" -Recurse -Filter draft.json).Count){throw 'Unexpected draft'}
        $result.status='MEASURED'
    }catch{
        $result.status='FAILED';$result.error=$_.Exception.Message;$result.where=$_.ScriptStackTrace
        try{Save-Frame failure}catch{}
    }finally{
        if($proc -and !$proc.HasExited){Stop-Process -Id $proc.Id -Force;$proc.WaitForExit(6000)|Out-Null}
        Copy-Item $session "$out/session-final.json"
        Copy-Item $note "$out/final.md"
        if(Test-Path "$install/data/logs"){Copy-Item "$install/data/logs" "$out/logs" -Recurse}
        $result|ConvertTo-Json -Depth 9|Set-Content "$out/summary.json"
        $cases.Add($result)
    }
}
$cases=[Collections.Generic.List[object]]::new()
New-Item -ItemType Directory results -Force|Out-Null
$variants=if($Order -eq 'AB'){@('s5','s6')}else{@('s6','s5')}
foreach($version in $variants){
    foreach($pattern in 'plain','heading'){
        Attempt $version $pattern 0 0
        foreach($y in 111,142,101,103,121,123){Attempt $version $pattern 500 $y}
    }
    Attempt $version 'plain' 314 142
    Attempt $version 'plain' 500 450
}
$cases|ConvertTo-Json -Depth 9|Set-Content results/summary.json
if(@($cases|Where-Object {$_.status -ne 'MEASURED'}).Count){throw 'Incomplete observations'}
$base=@($cases|Where-Object {$_.version -eq 's5'})
if($base.Count -ne 16 -or @($base|Where-Object {$_.outcome -eq 'no-response'}).Count -ne 6){throw 'Original S6 failure matrix changed'}
$cases=@($cases|Where-Object {$_.version -eq 's6'})
if($cases.Count -ne 16){throw 'Missing candidate cells'}
if(@($cases|Where-Object {$_.outcome -ne 'append'}).Count){throw 'Foreground document clicks did not all deliver text'}
