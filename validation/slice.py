from pathlib import Path

# Only disposable launches. This preflight begins at the new menu fixture.
# The failing vertical-movement assertion requires the corrected binary and
# remains mandatory in the full smoke job. No part of this job qualifies it.
scripts = Path('scripts')
smoke = (scripts/'windows-smoke.ps1').read_text()
image = (scripts/'windows-images-smoke.ps1').read_text()
edit = (scripts/'windows-editor-smoke.ps1').read_text()
start = smoke[:smoke.index('    if ($LocalFragment)')]
helpers = image[:image.index('$imagesVault=')]
setup = edit[:edit.index("Open-EditorFixture 0 '01 Preview.md'")]
table = edit[edit.index("Open-EditorFixture 1 '02 Table.md'"):edit.index("# A byte column")]
gesture = edit[edit.index('# Tab is cell navigation'):edit.index('# Graphite red vertical')]
rest = edit[edit.index('$tableWithoutRow ='):edit.index("'PASS: rapid formatting-boundary")]
other = smoke[smoke.index('    . "$PSScriptRoot/windows-selection-smoke'):smoke.index('    # Confirm completion callbacks')]
finish = smoke[smoke.index('    if (!$process.CloseMainWindow()',smoke.index('    # Confirm completion callbacks')):smoke.index('    $probe=Start-Process')]
catch = smoke[smoke.index('} catch {',smoke.index('    $probe=Start-Process')):]
(scripts/'tail.ps1').write_text('\n'.join([start, helpers, setup, table, gesture,
        Path('validation/row.ps1').read_text(), rest, other, finish, catch]))
