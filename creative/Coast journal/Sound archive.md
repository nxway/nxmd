# Sound archive

## Name each recording

Keep one unedited copy of every take.

```python
from pathlib import Path

for clip in Path("dawn").glob("*.wav"):
    print(clip.stem)
```

Read the field notes in [[West Head]] before editing.
