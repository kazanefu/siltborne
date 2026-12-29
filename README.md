# SILTBORNE — 沈泥の潜工

[Clione](https://kazanefu.github.io/clione_docs/ja/) 0.3 と `clione_pxphysics` で作った、ターミナル用の物質シミュレーション・アクションローグライトです。
沈んだ錬金工場を潜水服の作業機械で潜り、4つの層と整備室を抜けて、最深部の「大釜」から心火を取り戻します。
落ちる砂・流れる液体・燃え広がる火を武器にするジャンルのゲームですが、世界観・敵・武器・地形・音はすべてオリジナルです。

## 起動

```sh
cargo run --release
cargo run --release -- --seed 42   # 同じ地形で遊ぶ
cargo run --release -- --mute      # 消音で始める
```

- 対象は Windows Terminal 1.25 以降。80x24 以上が必要で、120x35 以上を推奨します。
- `Ctrl` + `-` で文字を小さくすると視界が広がります(最大 260x80)。
- 日本語入力(IME)はオフにしてください。

## 操作

| 入力 | 動作 |
|---|---|
| `A` `D` / `W` `Space` | 移動 / ジェット |
| マウス、または矢印キー | 照準 |
| 左クリック / `J` | ノズル発射 |
| 右クリック / `K` | タンクの中身を噴射 |
| `F` | 照準先の液体をタンクに吸う |
| `1`〜`4` / `Q` / ホイール | ノズル切替 |
| `E` | 拾う・買う・ハッチに入る |
| `Tab` | カートリッジの組み替え(`X` で分解) |
| `B` | 図鑑(弾・敵・アイテム・物質の数値と解説) |
| `M` / `N` / `Esc` / `Ctrl+C` | 地図 / 消音 / 停止 / 終了 |

ノズルは左の枠から順に作動します。修飾は次の弾に効き、「二連結」は続く2発を同時に、「信管」は次の弾にその次の弾を抱えさせます。

## 構成

| ファイル | 内容 |
|---|---|
| `mat.rs` | 24種の物質と反応を `clione_pxphysics` の `Materials` として定義 |
| `grid.rs` | `PixelWorld` を包む層。霧、通電、苔の成長、爆薬の起爆、掘削を追加 |
| `gun.rs` | ノズルとカートリッジ |
| `actors.rs` `sim.rs` | コンポーネントと `FixedUpdate` のシステム |
| `level.rs` | 地形生成 |
| `view.rs` `ui.rs` | 半ブロック描画・光・霧、HUD と各画面 |
| `codex.rs` | 図鑑。数値はゲームの処理と同じ定数から表示 |
| `sfx.rs` | 起動時に合成する効果音と曲 |

## 作り方

このゲームを空のフォルダーから作る手順書が `docs/` にあります([日本語](docs/ja/index.html) / [English](docs/en/index.html))。原稿は `book/` です。

```sh
mdbook build book/ja && mdbook build book/en   # docs/ に出力
python book/check.py                           # 手順どおりに作れるかを検証
```

自己ベストは `%APPDATA%\siltborne\best.txt` に保存されます。テストは `cargo test`(端末も音声機器も不要)です。
