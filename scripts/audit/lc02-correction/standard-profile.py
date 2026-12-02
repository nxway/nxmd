"""Supplemental launch control for a disposable standard account inheriting an admin environment."""
from pathlib import Path

p = Path("scripts/audit/f4-standard-lifecycle.ps1")
s = p.read_text(encoding="utf-8")
marker = " $env:RUNNER_TEMP=$Lab"
assert s.count(marker) == 1
p.write_text(s.replace(marker, marker + r"""
 $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
 $homeDir=(Get-ItemProperty "HKLM:/SOFTWARE/Microsoft/Windows NT/CurrentVersion/ProfileList/$sid").ProfileImagePath
 if(!$homeDir -or !(Test-Path $homeDir)){throw "Disposable token profile missing"}
 $before=[Environment]::GetFolderPath('DesktopDirectory')
 $env:USERPROFILE=$homeDir
 $env:HOMEDRIVE=[IO.Path]::GetPathRoot($homeDir).TrimEnd('\')
 $env:HOMEPATH=$homeDir.Substring($env:HOMEDRIVE.Length)
 $env:APPDATA=Join-Path $homeDir 'AppData/Roaming'
 $env:LOCALAPPDATA=Join-Path $homeDir 'AppData/Local'
 $env:TEMP=$Lab
 $env:TMP=$Lab
 $desktop=Join-Path $homeDir 'Desktop'
 New-Item -ItemType Directory -Force $desktop | Out-Null
 # Limit the change to this disposable standard SID and its own accessible Desktop.
 $folders='HKCU:/Software/Microsoft/Windows/CurrentVersion/Explorer/User Shell Folders'
 New-ItemProperty $folders -Name Desktop -Value $desktop -PropertyType ExpandString -Force | Out-Null
 @{sid=$sid;profile=$homeDir;desktopBefore=$before;desktopAfter=[Environment]::GetFolderPath('DesktopDirectory');ntfs=(Get-Volume -DriveLetter C).FileSystem} |
   ConvertTo-Json | Set-Content "$Lab/profile-receipt.json"
""").replace("'token.json','completion.txt'", "'token.json','completion.txt','profile-receipt.json'"), encoding="utf-8")
