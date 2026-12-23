$ErrorActionPreference='Stop'
New-Item -ItemType Directory -Force receipts | Out-Null
$version=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$hostDetails=[ordered]@{
  image=$env:ImageVersion;run=$env:GITHUB_RUN_ID;lane=$env:LANE
  windows=$version.ProductName;build=$version.CurrentBuildNumber;ubr=$version.UBR
  cpus=@(Get-CimInstance Win32_Processor|Select-Object Name,NumberOfLogicalProcessors)
  display=@(Get-CimInstance Win32_VideoController|Select-Object Name,AdapterRam,DriverVersion,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution)
  storage=@(Get-Volume -DriveLetter "$($env:RUNNER_TEMP[0])"|Select-Object FileSystem,Size,SizeRemaining)
  locale=(Get-Culture).Name;policy=(& powercfg /getactivescheme)
  python=(& python --version);session=[Diagnostics.Process]::GetCurrentProcess().SessionId
}
$hostDetails|ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM receipts/runner.json
