$ErrorActionPreference='Stop'
function Check-Tests([string[]]$cases) {
    $fail=@()
    foreach($test in $cases){
        pwsh -NoLogo -NoProfile -STA -File ./verification/run.ps1 -Case $test
        if($LASTEXITCODE){$fail+=$test}
    }
    if($fail.Count){throw "Failed controls $fail"}
}
if($env:TRACK -eq 'performance'){Check-Tests @('paired','cycles');return}
if($env:TRACK -eq 'editing'){Check-Tests @('cold','warm','narrow','retention','prompt','transfer','replace');return}
if($env:TRACK -eq 'safety'){Check-Tests @('recovery','interrupted','journal','identity','choice','parallel','switching');return}
if($env:TRACK -eq 'local'){Check-Tests @('lifecycle');return}
if($env:TRACK -notmatch 'external'){throw 'Unknown role'}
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
  $env:NXMD_TRIAL=(New-Item -Type Directory -Path 'R:\Disposable').FullName
  if($env:TRACK -match '^quiet'){Check-Tests @('quiet')}else{Check-Tests @('lifecycle')}
} finally {
  if(Test-Path $disk){
    $img=Get-DiskImage -ImagePath $disk
    if($img.Attached -and $img.ImagePath -ieq $disk){Dismount-DiskImage -ImagePath $disk}
  }
}
