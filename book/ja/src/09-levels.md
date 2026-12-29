# 9. 地形を生成する

4つの層、整備室、ボスの部屋を作ります。

<!-- file: src/level.rs new -->
**`src/level.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/level.rs:place}}
```

`FOES` は、層ごとの敵の出現表です。同じ敵を2回書くと、2倍出やすくなります。

`next` が進行のすべてです。層 → 整備室 → 次の層と進み、最後は `Arena` になります。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:level}}
```

## なめらかな乱数

洞窟には、隣同士が似た値になる乱数が必要です。格子点に乱数を置き、間を補間します。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:noise}}
```

`fbm` は、粗さの違う3枚を重ねたものです。大きな洞窟の形に、壁の細かな凹凸が加わります。

## 筆

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:brushes}}
```

`disc` は、処理を関数で受け取ります。掘る、注ぐ、通路を開け直す、のどれにも使えます。

## 必ず通れる道

ノイズだけでは、出口まで通れる保証がありません。そこで、目的地へ向かってふらつきながら進む「掘り手」を走らせます。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:tunnel}}
```

`d * 0.16` が目的地へ曲がる強さ、`±0.42` がふらつきです。前者を強くすると直線に、弱くすると迷路になります。通った点を返すのは、後で掘り直すためです。

## 層を作る

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:depth}}
```

ノイズを3枚使います。`caves` が空洞、`veins` が鉱脈の位置、`kinds` が鉱脈の種類です。`v < 0.245` が燐砂の量を決めます。最初は 0.2 で、買い物ができない層ができました。

以降は同じ関数の続きです。開始から出口までの道と、脇道を掘ります。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:route}}
```

壊すと中身があふれるタンクを埋めます。道の上には置きません。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:tanks}}
```

空洞に液体を置きます。落ち着く先はシミュレーションに任せます。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:pools}}
```

報酬のある部屋を7つ作ります。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:rooms}}
```

部屋の壁が道をふさぐことがあるので、`reopen` で掘り直します。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:settle}}
```

ここが一番の要点です。**260ステップ進めて世界を落ち着かせてから**、もう一度 `reopen` します。流れた水が冷媒に触れて凍り、道をふさぐことがあるからです。遊び始めた瞬間に液体が暴れるのも防げます。

敵は最後に置きます。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:foes}}
```

開始地点から60ピクセル以内には置かず、歩く敵は床まで下ろし、液体の中には置きません。

## 整備室とボスの部屋

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:workshop}}
```

改造は3つ並び、選べるのは1つです。`swap_remove` を使うので、同じ物は並びません。

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:arena}}
```

天井の水槽は攻略の道具です。撃ち抜けば水がボスに降り注ぎます。左下の翠液は回復用です。

## 到達できることを証明する

<!-- file: src/level.rs add -->
**`src/level.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/level.rs:tests}}
```

12個のシード × 4層のすべてで、主人公(5x7)とほぼ同じ 5x6 の箱が出口まで行けることを幅優先探索で確かめます。生成は、見た目の確認だけでは信用できません。**1000回に1回の行き止まりは、必ず誰かが引きます。**

## 見て回る

<!-- file: src/main.rs new -->
**`src/main.rs`** — 新規作成

```rust,ignore
{{#include ../../code/stages/viewer.rs}}
```

**ここで確認**

<!-- run: cargo test -->
```console
cargo test
```

テストは13件になります。続いて `cargo run` で見て回れます。

| 操作 | 動作 |
|---|---|
| 矢印キー | 移動 |
| `Enter` | 次の場所 |
| `R` | 別のシードで作り直す |
| `Esc` | 終了 |

赤い点が敵、水色の点がアイテムです。
