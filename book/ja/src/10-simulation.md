# 10. ルールの土台

ここから14章まで、`src/sim.rs` を続けて書きます。**この5章は、14章の最後まで書いてからビルドが通ります。**

## 画面と効果音の種類

<!-- file: src/sim.rs new -->
**`src/sim.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/sim.rs:screen}}
```

`Cue` は「鳴らしたい音の種類」です。ルールは音を直接鳴らさず、合図を積むだけにします。そのため、音声機器のないテスト環境でも同じコードが動きます。

## 入力

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:controls}}
```

4章の「押した瞬間」問題への答えです。`left` のような押しっぱなしの入力は、毎フレーム上書きします。`interact` や `cycle` のような1回きりの入力は溜めておき、ルール側が使ったときに消します。これで、取りこぼしも二重処理も起きません。

## 進行

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:run}}
```

面をまたいで残るものは、すべて `Run` に入れます。やり直しは `Run::new` を代入するだけで、消し忘れが起きません。`ending` は、0が進行中、正なら勝利、負なら敗北の経過ステップです。

## 効果

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:fx}}
```

爆発は、その場で起こさず `blasts` に積みます。弾の処理中に地形と生き物を同時に書き換えるのを避けられ、爆発が爆発を呼ぶ連鎖も自然に書けます。火花には2500個の上限があります。

## 実行の順番

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:install}}
```

登録した順に動きます。

1. `load_level` — 面の切り替え
2. `drive_player` → `drive_foes` — 意思決定と移動
3. `fly_projectiles` → `detonate` → `fly_sparks` — 弾、爆発、飛び散る物質
4. `soak_creatures` — 触れている物質の影響と死亡
5. `finish_run`、`settle_items`
6. `step_grid` — 最後に世界を1ステップ進める

ほとんどのシステムは `running` で、遊んでいる最中かを確かめます。編集画面、地図、図鑑を開くと、世界が止まります。

## 面を読み込む

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:load}}
```

`&mut World` を受け取るシステムなので、削除と生成がすぐ反映されます。主人公だけは残し、体力や改造を引き継ぎます。`steps > 0` の条件は、新しい挑戦のときに古い主人公を捨てるためです。

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:helpers}}
```
