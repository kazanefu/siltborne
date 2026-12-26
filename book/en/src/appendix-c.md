# Appendix C. Tools for checking

The game does not need either of them. Put them into a folder named `tools`.

## Frames to PNG

This runs in PowerShell 7 on Windows. Chapter 18 shows how to use it.

<!-- file: tools/shot.ps1 new -->
**`tools/shot.ps1`** — new file

```powershell
{{#include ../../code/tools/shot.ps1}}
```

## Driving the real executable

This needs Windows and Python 3, without extra packages. It writes key and mouse records directly to the input with the Windows console API. The only thing it terminates at the end is the console it opened itself. The words it looks for are the Japanese text of the game.

<!-- file: tools/drive.py new -->
**`tools/drive.py`** — new file

```python
{{#include ../../code/tools/drive.py}}
```
