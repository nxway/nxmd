function Navigate-Path([string]$path){
        Key '^l'
        [Windows.Forms.Clipboard]::SetText($path);Key '^v';Key '{ENTER}'
        Start-Sleep -Milliseconds 800
        [Windows.Forms.Clipboard]::SetText('sentinel')
        Key '^l';Key '^a';Key '^c'
        Wait-Until {Test-ClipboardText $path} 'folder readback'
        Event 'requested-and-selected' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
        $btn=[NativeSmoke]::GetDlgItem($dlg,1)
        $text=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$text,256)
        if($text.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
        [B13Native]::Folder($dlg,$btn)
        [Windows.Forms.Clipboard]::SetText($path)
        Key '^a';Key '^v'
        Wait-Until {[B13Native]::FocusText($dlg) -ceq $path} 'Folder edit value'
        [Windows.Forms.Clipboard]::SetText('sentinel-folder')
        Key '^a';Key '^c'
        Wait-Until {Test-ClipboardText $path} 'absolute Folder field readback'
        Event 'folder' @{requested=$path;selected=[Windows.Forms.Clipboard]::GetText();hwnd=$dlg.ToInt64()}
        return $btn
}

function Connect-Observer {
    Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'main window'
    $script:h=$app.MainWindowHandle
    [void][F4Window]::SetForegroundWindow($h)
    Wait-Until {[F4Window]::GetForegroundWindow() -eq $h} 'foreground'
    $script:sample=[Resource]::new($app.Id,$h,"$results/res")
}
function Observe-Picker {
    Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'folder picker'
    $script:dlg=[NativeSmoke]::Dialog($app.Id)
    [void][NativeSmoke]::SetForegroundWindow($dlg)
    Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
    $sample.Mark("$tag-opened")
}
function Confirm-Catalog {
    $log=Log-Text
    return ($log -match "catalog $epoch ready" -and $log -match "VaultId\($epoch\).*ready=true" -and
      [regex]::Matches($log,'catalog \d+ initial').Count -eq $epoch -and [regex]::Matches($log,'catalog \d+ retired').Count -eq ($epoch-1))
}
if($Mode -eq 'shell'){
    Guard
    $app=Start-Process (Resolve-Path '.\folder.exe').Path -WorkingDirectory $results -PassThru
    try{
        Connect-Observer
        Wait-Until {Test-Path "$results/classes.csv"} 'calibration'
        Start-Sleep -Milliseconds 600
        for($i=0;$i -lt 12;$i++){
            $tag="s$i"
            $sample.Mark("$tag-before")
            if(![F4Window]::PostMessage($h,0x8001,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'shell control command'}
            if($i -ge 4){
                Observe-Picker
                Key '{ESC}'
                Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0} 'shell cancellation'
                $sample.Mark("$tag-gone")
            }
            Wait-Until {Select-String -Quiet -SimpleMatch ",$i,released," -Path "$results/probe.csv"} 'released'
            $sample.Mark("$tag-released")
            Start-Sleep -Milliseconds 1500
            $sample.Mark("$tag-settled")
        }
        Start-Sleep -Milliseconds 6000
        $sample.Mark('extended')
        $sample.Dispose();$sample=$null
        if(!$app.WaitForExit(15000) -or $app.ExitCode -ne 0){throw 'shell exit'}
        Event 'pass' 'shell'
    }finally{
        if($sample){$sample.Dispose()}
        if(!$app.HasExited){$app.Kill();$app.WaitForExit()}
    }
    return
}
$baseResults=$results
$variant='E'
$identity=$null
$group=Get-Content probes.json -Raw|ConvertFrom-Json
$roleNo=0
foreach($role in @('1-V','2-C','3-C','4-V')){
    $roleNo++
    $build=$role.Split('-')[1]
    $results=(mkdir "$baseResults/$role").FullName
    Guard
    $appDir=(mkdir "$root/$role").FullName
    $exe=(Copy-Item "$build/nxmd.exe" "$appDir/nxmd.exe" -PassThru).FullName
    $env:LOCALAPPDATA=(mkdir "$appDir/isolate").FullName
    $profile=Join-Path $appDir 'data/profile'
    $session=Join-Path $profile 'session.json'
    if((Get-FileHash $exe).Hash -ine $group.$build.exe -or (Test-Path $profile)){throw 'wrong executable or reused session'}
    $va=Join-Path $root "A-$role"
    $vb=Join-Path $root "B-$role"
    Fresh-Tree $va
    Fresh-Tree $vb
    $recent=@();$where=$va;$epoch=1;$n=0;$trace=$null;$watch=$null
    $cancelBlock=@('cancel','cancel','nav-cancel','nav-cancel')
    $confirmBlock=@('same','same','switch','switch','switch','switch')
    $ops=if($roleNo -lt 3){$cancelBlock+$confirmBlock}else{$confirmBlock+$cancelBlock}
    try{
        $app=Start-Process $exe -ArgumentList $va -WorkingDirectory $root -PassThru
        Connect-Observer
        Wait-Until {Confirm-Catalog} 'initial ready'
        Start-Sleep -Milliseconds 1500
        Verify 'start' (Expected $where $recent $true)
        $sample.Mark('initial')
        foreach($task in @('idle','observe','clipboard','capture','sidebar')){
            $sample.Mark("$task-before")
            switch($task){
                'idle' { Start-Sleep -Milliseconds 1000 }
                'observe' {
                    for($i=0;$i -lt 20;$i++){$sample.Mark("inspect-$i")}
                    & "$PSScriptRoot/../scripts/audit/lc02-correction/census.exe" $app.Id names-and-stacks | Set-Content "$results/observer.txt"
                    if($LASTEXITCODE -or !(Select-String -Quiet -Pattern '^OBJECT ' -Path "$results/observer.txt")){throw 'census'}
                }
                'clipboard' {
                    1..3 | ForEach-Object {
                        foreach($text in @($vb,'sentinel',$vb,$vb,'sentinel-folder',$vb)){
                            [Windows.Forms.Clipboard]::SetText($text)
                            Wait-Until {Test-ClipboardText $text} 'clipboard-only'
                        }
                    }
                }
                'capture' {1..3|ForEach-Object{ Frame "frame-$_";[void](Ink 0 56 50) }}
                'sidebar' {
                    $watch=[SwitchClock]::new($h,$session,"$results/side.csv")
                    for($i=1;$i -le 6;$i++){
                        $watch.SendShortcut()
                        Wait-Until {$watch.Count -eq $i} 'toggle'
                        Verify "sidebar-$i" (Expected $where $recent ($i%2 -eq 0))
                        $sample.Mark("toggle-$i")
                        Start-Sleep -Milliseconds 250
                    }
                    $watch.Dispose();$watch=$null
                }
            }
            $sample.Mark("$task-after")
            Start-Sleep -Milliseconds 1500
            $sample.Mark("$task-settled")
            Verify $task (Expected $where $recent $true)
            if(!(Confirm-Catalog)){throw "unexpected lifetime during $task"}
        }
        foreach($op in $ops){
            $n++
            $tag="$n-$op"
            $other=if($where -eq $va){$vb}else{$va}
            $path=if($op -eq 'same'){$where}else{$other}
            $prior=Read-SmokeSnapshot $session -Hash
            $watch=[SwitchClock]::new($h,$session,"$results/$tag.csv")
            $sample.Mark("$tag-before")
            $watch.Mark('ctrl-o')
            Key '^o'
            Observe-Picker
            if($op -ne 'cancel'){
                $btn=Navigate-Path $path
                $sample.Mark("$tag-navigated")
            }
            if($watch.Count){throw 'unexpected prior session mutation'}
            $cancel=$op.EndsWith('cancel')
            $watch.Mark('decision')
            if($op -eq 'nav-cancel'){
                $cancelButton=[NativeSmoke]::GetDlgItem($dlg,2)
                if(!$cancelButton -or ![F4Window]::PostMessage($cancelButton,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'explicit Cancel'}
            }
            elseif($cancel){Key '{ESC}'}
            elseif(![F4Window]::PostMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'confirmation failed'}
            Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0} 'dialog closed'
            $sample.Mark("$tag-gone")
            Wait-Until {[regex]::Matches((Log-Text),'dialog open-vault completed').Count -eq $n -and [F4Window]::GetForegroundWindow() -eq $h -and [NativeSmoke]::IsWindowEnabled($h)} 'callback'
            $sample.Mark("$tag-callback-seen")
            $due=0
            if(!$cancel){
                $due=1
                $where=$path
                $recent=@($where)+@($recent|Where-Object {$_ -ne $where})
                $epoch++
                if($due){Wait-Until {$watch.Count -ge 1} 'published'}
                $sample.Mark("$tag-payload-observed")
            }
            Wait-Until {Confirm-Catalog} 'catalog retirement'
            $sample.Mark("$tag-ready")
            Start-Sleep -Milliseconds 1500
            $sample.Mark("$tag-settled")
            Verify $tag (Expected $where $recent $true)
            Event 'observed' @{epoch=$epoch;tag=$tag;writes=$watch.Count;expected=$due}
            if($watch.Count -ne $due -or (!$due -and (Read-SmokeSnapshot $session -Hash) -cne $prior)){throw "unexpected session change $tag"}
            $watch.Dispose();$watch=$null
        }
        foreach($ms in @(6000,9000,15000)){
            Start-Sleep -Milliseconds $ms
            $sample.Mark("quiet-add-$ms")
        }
        $app.Modules | Where-Object {$_.ModuleName -match '^(shell32|comdlg32|gdi32|gdi32full|combase|win32u|uiautomationcore|user32|windows.storage|explorerframe|windows.ui.fileexplorer|d2d1|dwrite|directmanipulation|dui70|comctl32|themeui|uxtheme)\.dll$'} | Select-Object ModuleName,@{n='version';e={$_.FileVersionInfo.FileVersion}} | Export-Csv "$results/modules.csv" -NoTypeInformation
        $sample.Dispose();$sample=$null
        Close-App
        Verify 'closed' (Expected $where $recent $true)
        Check-Bytes
        $log=Log-Text
        if([regex]::Matches($log,'catalog \d+ retired').Count -ne $epoch -or $log -notmatch 'catalog shutdown joined' -or $log -match 'watcher release unconfirmed|worker panicked|CancelIo failed|[Pp]anic at'){throw 'retirement or log failure'}
        Event 'pass' $role
    }catch{
        Event 'failure' @{details=($_|Out-String);stack=$_.ScriptStackTrace}
        Frame fault
        throw
    }finally{
        if($sample){$sample.Dispose()}
        if($watch){$watch.Dispose()}
        if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
        if($trace){Copy-Item $trace $results}
    }
}
