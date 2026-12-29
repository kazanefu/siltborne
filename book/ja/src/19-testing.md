# 19. 確かめる

## 端末なしで最後まで遊ぶテスト

<!-- file: src/tests.rs new -->
**`src/tests.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/tests.rs:helpers}}
```

`update_with_delta` で、時間を自分で進めます。実際の1分間のプレイが1秒もかからず終わり、結果は毎回同じです。

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/tests.rs:screens}}
```

極端に小さい画面、大きい画面、サイズ0の画面でも止まらないことを確かめます。

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/tests.rs:descent}}
```

本物のキー入力で、タイトルから結末まで通します。ただし、出口までの移動とボスの体力は、テストが直接書き換えます。**このテストが示すのは「最後までつながっていること」で、「人が勝てる難しさ」ではありません。**

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/tests.rs:workshop}}
```

全カートリッジ × 全修飾の組み合わせも撃ちます。組み合わせで遊ぶゲームは、組み合わせで壊れるからです。

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/tests.rs:codex}}
```

図鑑をタイトル、プレイ中、編集画面から開き、全ページを描いて、元の画面に戻ることを確かめます。開いている間にゲームの時間が進まないことと、ホイールの向きも調べます。

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/tests.rs:bots}}
```

でたらめに動くボットを各面で3000ステップ走らせます。`--release` のときだけ、1ステップの平均が12ミリ秒未満であることも確かめます。

**ここで確認**

<!-- run: cargo test -->
```console
cargo test
```

<!-- run: cargo test --release -->
```console
cargo test --release
```

22件すべてが通れば、ゲームは完成です。

## 画面を画像で見る

`shot` は、環境変数があるときだけ画面を書き出します。付録 C の `shot.ps1` で PNG にできます。

```powershell
$env:SILT_SHOTS = "target/shots"
cargo test --release
./tools/shot.ps1 -Dir target/shots -Names play_140,arena
```

この本の画像も、この方法で作りました。

![第2層で戦うボット](images/bot.png)

## 本物の exe を操作する

テストは、端末との境目を通りません。付録 C の `drive.py` は、非表示のコンソールで exe を起動し、キーとマウスを送り、画面の文字を読み取ります。終了コードと、端末の設定が元に戻ったことも調べます。

```console
cargo build --release
python tools/drive.py target\release\siltborne.exe target\drive.log
```

`target\drive.log` の最後の行が、すべて `True` なら成功です。

## それでも残るもの

次の3つは、人が確かめるしかありません。

- Windows Terminal での実際のなめらかさ
- 音の聞こえ方と音量のつり合い
- 難しさと面白さ
