# 付録 C. 確認用の道具

どちらもゲームの動作には不要です。`tools` フォルダーを作って置いてください。

## 画面を PNG にする

Windows の PowerShell 7 で動きます。使い方は18章にあります。

<!-- file: tools/shot.ps1 new -->
**`tools/shot.ps1`** — 新規作成

```powershell
{{#include ../../code/tools/shot.ps1}}
```

## 本物の exe を操作する

Windows と Python 3 が必要です。追加のパッケージは使いません。Windows のコンソール API で、キーとマウスの記録を入力へ直接書き込みます。最後に終了させるのは、このスクリプト自身が開いたコンソールだけです。

<!-- file: tools/drive.py new -->
**`tools/drive.py`** — 新規作成

```python
{{#include ../../code/tools/drive.py}}
```
