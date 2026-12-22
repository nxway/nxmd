# Storage-pressure tests run only inside private disposable runner paths.
# Deliberately do not use or change quotas, policies or permissions on a host volume.
function Test-Denied {
    Start-Subject
    Check-Copy $sourceText
    $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
    $where=(Resolve-Path $vault).Path
    if($where -ne "$scratch\Fieldwork"){throw 'Wrong ACL target'}
    $old=Get-Acl -LiteralPath $where
    $restricted=Get-Acl -LiteralPath $where
    $rule=[Security.AccessControl.FileSystemAccessRule]::new($identity.User,[Security.AccessControl.FileSystemRights]::CreateFiles,[Security.AccessControl.AccessControlType]::Deny)
    $restricted.AddAccessRule($rule)
    Set-Acl -LiteralPath $where -AclObject $restricted
    try {
        $proven=$false
        try{[IO.File]::WriteAllText("$vault/no-create.tmp",'deny')}catch [UnauthorizedAccessException]{$proven=$true}
        if(!$proven){throw 'Permission denial not established'}
        Write-Observation 'fixture-directory' @{path=$where;denied=$true}
        Input-Key '^{END}';Paste-Literal $tail;Input-Key '^s'
        $g=Observe-Draft $edited 'locked'
        Check-Veto
        Save-Frame 'acl-failure'
        Require-File $note $sourceHash
        if(!(Log-Count 'os error 5')){throw 'Access denial not observed'}
    }finally{Set-Acl -LiteralPath $where -AclObject $old}
    Save-Bytes $note $edited
    Require-None
    Stop-Subject
}
function Test-LimitedStorage {
    # Never choose a disk or partition from a host inventory. Bind exclusively to
    # a newly created file-backed image. Abort on any missing or ambiguous identity.
    $path=Join-Path $scratch 'disposable.vhd'
    if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or
       !($path.StartsWith("$env:RUNNER_TEMP\",[StringComparison]::OrdinalIgnoreCase)) -or
       $path.Contains('"') -or $path -match '[\r\n]' -or (Test-Path $path) -or $meta.free -lt 3GB){throw 'No private capacity'}
    $spec=Join-Path $scratch 'make.txt'
    [IO.File]::WriteAllText($spec,('create vdisk file="'+$path+'" type=expandable maximum=96'+"`r`nexit`r`n"),[Text.Encoding]::ASCII)
    & diskpart.exe /s $spec > "$out/create-image.txt"
    if($LASTEXITCODE -or !(Test-Path $path)){throw 'Private VHD creation unavailable'}
    $image=Mount-DiskImage -ImagePath $path -NoDriveLetter -PassThru -ErrorAction Stop
    try {
        if(!$image.Attached -or $image.ImagePath -ine $path){throw 'Private image not mounted'}
        $bound=@($image | Get-Disk -ErrorAction Stop)
        if($bound.Count -ne 1){throw 'Private image binding is not unique'}
        $disk=$bound[0]
        if([string]$disk.BusType -notin @('File Backed Virtual','15') -or $disk.IsBoot -or $disk.IsSystem -or $disk.IsReadOnly -or
           $disk.IsOffline -or $disk.PartitionStyle -ne 'RAW' -or
           $disk.Size -gt 96MB -or $disk.Size -lt 90MB -or $disk.NumberOfPartitions -ne 0){
            throw "Not a new empty local file-backed image of the bounded size. Bus $($disk.BusType), size $($disk.Size)"
        }
        Write-Observation 'private-image' @{size=$disk.Size;path=$path;bus="$($disk.BusType)";attached=$image.Attached}
        $disk|Initialize-Disk -PartitionStyle MBR -ErrorAction Stop
        $p=@($image|Get-Disk|New-Partition -UseMaximumSize -AssignDriveLetter -ErrorAction Stop)
        if($p.Count -ne 1 -or $p[0].DiskNumber -ne $disk.Number -or $p[0].Size -gt 96MB -or
           $p[0].IsBoot -or $p[0].IsSystem -or !$p[0].DriveLetter){throw 'Unproven private partition'}
        $vol=Format-Volume -Partition $p[0] -FileSystem NTFS -NewFileSystemLabel 'NXMD-VHD' -Confirm:$false -ErrorAction Stop
        $root="$($p[0].DriveLetter):\"
        $drive=[IO.DriveInfo]::new($root)
        if(($image|Get-Disk).Number -ne $disk.Number -or $drive.VolumeLabel -ne 'NXMD-VHD' -or
           $drive.TotalSize -gt 96MB -or $drive.Name -ne $root -or $drive.AvailableFreeSpace -lt 4MB){
            throw 'Unexpected capacity on mounted volume'
        }
        $vault=(New-Item -ItemType Directory "$root/Fieldwork").FullName
        $note=Join-Path $vault $label
        $sourceText=("`r`nLarge private free-space probe "+('b'*97))*1250
        $sourceHash=Get-Sha $sourceText
        $edited=$sourceText+'v'
        [IO.File]::WriteAllText($note,$sourceText)
        New-Session @($label)
        Start-Subject
        Check-Copy $sourceText
        $reserve=Join-Path $root 'sacrificial.dat'
        $f=[IO.File]::Open($reserve,'CreateNew','Write','None')
        try {
            $bytes=[byte[]]::new(65536)
            [Random]::new(61204).NextBytes($bytes)
            $full=$false
            for($i=0;$i -lt 1536;$i++){
                try{$f.Write($bytes,0,$bytes.Length);$f.Flush()}catch [IO.IOException]{
                    if(($_.Exception.GetBaseException().HResult -band 65535) -ne 112){throw}
                    $full=$true;break
                }
            }
            if(!$full -or $drive.AvailableFreeSpace -ge $sourceText.Length){throw 'Bounded witness did not hit OS error 112'}
            Write-Observation 'space-denial' @{volume=$root;capacity=$drive.TotalSize;available=$drive.AvailableFreeSpace;written=$f.Length;error=112}
        }finally{$f.Dispose()}
        Input-Key '^{END}';Input-Key 'v';Input-Key '^s'
        $g=Observe-Draft $edited 'full'
        Check-Veto
        Save-Frame 'space-failure'
        Require-File $note $sourceHash
        if(!(Log-Count 'os error 112')){throw 'NXMD did not observe a full destination'}
        [IO.File]::Delete($reserve)
        Save-Bytes $note $edited
        Require-None
        Stop-Subject
        Start-Subject
        Check-Copy $edited
        Stop-Subject
        Require-File $note (Get-Sha $edited)
    }finally{
        if($proc -and !$proc.HasExited){Kill-Subject 'private-volume-teardown'}
        Dismount-DiskImage -ImagePath $path -ErrorAction Stop
    }
}
