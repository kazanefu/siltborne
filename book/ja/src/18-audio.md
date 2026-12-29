# 18. 音を合成する

音声ファイルは使わず、起動時に波形を計算します。著作権の心配がなく、配布物は exe 1つで済みます。

<!-- file: src/sfx.rs new -->
**`src/sfx.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/sfx.rs:cues}}
```

## 効果音

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sfx.rs:synth}}
```

`sound` は、時間を受け取って波を返す関数から音を作ります。立ち上がりの4ミリ秒で音量を上げるのは、いきなり鳴らすと「プチッ」という雑音が出るためです。

材料は3つです。

| 材料 | 聞こえ方 | 使い道 |
|---|---|---|
| 下がる正弦波 | ピュン、ドン | 発射、爆発の芯 |
| 三角波 | 電子的な音程 | 取得、勝利 |
| ローパスをかけた雑音 | ザー、ゴー | 放水、爆風 |

## 曲

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sfx.rs:music}}
```

音階の中を1〜2段ずつランダムに歩くと、それらしい旋律になります。層ごとに、音階、速さ、根音を変えます。音の余韻が末尾を越えたら先頭に足し込む(`% total`)ので、ループの継ぎ目が聞こえません。

## つなぐ

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sfx.rs:plugin}}
```

図鑑を開いても曲は変えません。タイトルから開いたときも、遊びの途中で開いたときも、流れている曲を続けます。

同じ音は、1フレームに1回だけ鳴らします。散弾が当たるたびに重ねると、音が割れます。

`src/main.rs` を完成形にします。

<!-- file: src/main.rs new -->
**`src/main.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/main.rs:all}}
```

**ここで確認**

<!-- run: cargo build --release -->
```console
cargo build --release
```

`mod tests;` は次の章で作るファイルを指しています。`cfg(test)` が付いているので、通常のビルドには影響しません。
