"""Configure the diagnostic runner's private driver and a path-only Procmon filter."""
from pathlib import Path
import struct
import sys

mode = int(sys.argv[1])
p = Path('scripts/audit/f4-standard-lifecycle.ps1')
s = p.read_text()
line = next(v for v in s.splitlines() if v.startswith('  if($ReviewOnly){&'))
p.write_text(s.replace(line, '  & "$PSScriptRoot/b08/session.ps1" -SwitchCase -Mode ' + str(mode)))

# Existing versioned PMC uses field 40071 (Path), relation 6 (contains).
base = Path('scripts/audit/lc02/nxmd-sxs.pmc').read_bytes()
rule = struct.pack('<IIB', 40071, 6, 1)
assert rule in base
value = ('\\install\\data\\profile\\' + '\0').encode('utf-16le')
data = b'\x01' + struct.pack('<I', 1) + rule + struct.pack('<I', len(value)) + value + bytes(8)
header = struct.pack('<IIII', 40 + len(data), 16, 40, len(data))
Path('scripts/audit/b08/profile.pmc').write_bytes(base[:56] + header + base[72:96] + data)
