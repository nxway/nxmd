"""Verify the shell address on a runner-local copy of the frozen interaction driver."""
from pathlib import Path

p = Path("scripts/audit/f4-interaction.ps1")
s = p.read_text(encoding="utf-8")
# Use the same native focused-EDIT reader as the independently owned file-picker
# control. UI Automation's focused element can be absent while the native edit
# demonstrably has keyboard focus.
native = Path("scripts/audit/lc02-correction/native.ps1").read_text(encoding="utf-8")
helpers = native[:native.index("function Await(")]
a = s.index("  Key '^l'", s.index("function Switch-Vault"))
b = s.index("  $btn=[NativeSmoke]", a)
s = s[:a] + r"""  Key '^l'
  [Windows.Forms.Clipboard]::SetText($vault);Key '^v'
  try {
   Wait-Until {[WindowsIA]::FocusText($dlg) -ceq $vault} 'typed native address equals requested vault'
  } finally {Event 'picker-address-edit' @{wanted=$vault;actual=[WindowsIA]::FocusText($dlg)}}
  Key '{ENTER}'
  Start-Sleep -Milliseconds 800
  # Read the shell's current folder back through its address edit before
  # clicking the existing confirmation button. No second path is submitted.
  Key '^l'
  try {
   Wait-Until {[WindowsIA]::FocusText($dlg) -ieq $vault} 'native shell current folder equals request'
  } finally {Event 'picker-confirm-address' @{wanted=$vault;actual=[WindowsIA]::FocusText($dlg);dialog=$dlg.ToInt64()}}
  Key '{ESC}'
""" + s[b:]
p.write_text(helpers + "\n" + s, encoding="utf-8")
