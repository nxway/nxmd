$ErrorActionPreference='Stop'
if($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows'){throw 'Only for a disposable GitHub runner'}
$root=Join-Path $env:RUNNER_TEMP ("nx-identity-"+[Guid]::NewGuid().ToString('N'))
$null=New-Item $root -ItemType Directory
$disk=Join-Path $root 'temporary.vhdx'
$reports=Join-Path $PWD 'results'
$null=New-Item -ItemType Directory $reports -Force
$letter='R'
if(Test-Path 'R:\'){throw 'R occupied'}
# File-backed virtual drive only. Do not select any physical disk, existing volume or partition.
$commands=@(
  "create vdisk file=`"$disk`" maximum=256 type=expandable",
  "select vdisk file=`"$disk`"",
  'attach vdisk'
)
$commands|Set-Content "$root\create.txt" -Encoding ASCII
try{
  diskpart /s "$root\create.txt" | Tee-Object "$reports\virtual-disk.txt"
  if($LASTEXITCODE -or !(Test-Path $disk)){throw 'Virtual disk unavailable'}
  $img=Get-DiskImage -ImagePath $disk
  if(!$img.Attached -or $img.ImagePath -ine $disk){throw 'Image is not attached'}
  $d=$img|Get-Disk
  $d | Select-Object Number,BusType,PartitionStyle,Size,FriendlyName,IsBoot,IsSystem | ConvertTo-Json | Tee-Object "$reports\disk.json"
  if(@($d).Count -ne 1 -or $d.IsBoot -or $d.IsSystem -or $d.Size -ne 256MB -or $d.Number -eq 0 -or $d.PartitionStyle -ne 'RAW' -or $d.BusType -notin @('File Backed Virtual','FileBackedVirtual','Virtual','15')){throw 'Unexpected virtual disk'}
  $d | Initialize-Disk -PartitionStyle MBR
  $part=$d | New-Partition -UseMaximumSize -DriveLetter $letter
  if($part.DiskNumber -ne $d.Number -or $part.DriveLetter -ne $letter -or $part.Size -gt 256MB){throw 'Unexpected partition'}
  $part | Format-Volume -FileSystem exFAT -NewFileSystemLabel NXMDTEST -Confirm:$false
  if((Get-Volume -DriveLetter $letter).FileSystem -ne 'exFAT' -or (Get-Partition -DriveLetter $letter).DiskNumber -ne $d.Number){throw 'Unexpected filesystem'}
  $ntfs=Join-Path $root 'ntfs'
  $null=New-Item -ItemType Directory -Path $ntfs
  $failures=@()
  foreach($pair in @(@('exfat','R:\'),@('ntfs',$ntfs))){
    $fs=$pair[0];$base=$pair[1];$r=Join-Path $reports $fs
    $null=New-Item -ItemType Directory -Path $r
    $env:NXMD_PROBE=(New-Item -ItemType Directory -Path (Join-Path $base 'Cases')).FullName
    Write-Output $fs
    cargo test --locked --no-default-features --test drive -- --nocapture --test-threads=1 2>&1 | Tee-Object "$r/results.log"
    if($LASTEXITCODE){$failures+="storage-$fs"}
    $originalTmp=$env:TMP
    $originalTemp=$env:TEMP
    try {
      $env:TMP=$env:NXMD_PROBE
      $env:TEMP=$env:NXMD_PROBE
      if ([IO.Path]::GetTempPath().TrimEnd([char]92) -ne $env:NXMD_PROBE) {throw 'Expected disposable scratch'}
      cargo test --locked --no-default-features --lib refused_replacement_allows_retry -- --nocapture 2>&1 | Tee-Object "$r/denied.log"
      if($LASTEXITCODE -or !(Select-String '1 passed' "$r/denied.log")){$failures+="denied-$fs"}
      cargo test --locked --no-default-features --test storage checked_inline_creation -- --nocapture 2>&1 | Tee-Object "$r/inline.log"
      if($LASTEXITCODE -or !(Select-String '1 passed' "$r/inline.log")){$failures+="inline-$fs"}
    } finally { $env:TMP=$originalTmp; $env:TEMP=$originalTemp }
  }
  if($failures.Count){throw "Unexpected results: $failures"}
} finally {
  if(Test-Path $disk){
    $img=Get-DiskImage -ImagePath $disk
    if($img.Attached -and $img.ImagePath -ieq $disk){Dismount-DiskImage -ImagePath $disk}
  }
}
