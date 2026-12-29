# 8. 生き物とアイテム

この章はデータの定義が中心です。動きは11章以降で付けます。

<!-- file: src/actors.rs new -->
**`src/actors.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/actors.rs:numbers}}
```

敵の攻撃、体への影響、回復などの値です。武器と同じく、ルールと図鑑の両方がここを読みます。`BURN_HARM` のような値は1ステップあたりなので、60倍すると1秒あたりのダメージになります。

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:breed}}
```

主人公も敵も同じ `Creature` です。種類ごとの違いは表に置きます。

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:breeds}}
```

絵は文字の並びで、1文字が1ピクセル、`.` は透明です。画像ファイルを使わないので、コードの差分で絵の変更も読めます。**絵の幅と高さは `w` と `h` に合わせてください。** 当たり判定は `w` と `h` で決まります。

`immune` は「触れても平気な液体」です。種類ごとの例外を、ルールの中に散らさず1か所に集めます。

`blood` は倒したときに飛び散る物質です。灯籠蛾は炎、酸クラゲは酸、鋲打ち機は油。油まみれの場所で蛾を倒せば火事になります。敵の個性を、専用の処理ではなく物質で作っています。

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:palette}}
```

## 生き物の状態

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:creature}}
```

`burn` や `chill` は、効果の残りステップ数です。0になれば終わりなので、開始と終了の管理が要りません。`grace` は被弾直後の無敵時間です。

## 地形に沿って動く

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:slide}}
```

位置は小数で持ち、当たり判定は切り捨てた整数で行います。小数のまま判定すると、横にわずかにずれただけで体の幅が1ピクセル増え、ぴったりの隙間に入れなくなるからです。横に動いてから縦に動く順番も重要で、同時に動かすと角に引っかかります。

## 埋まったとき

落ちる砂の世界では、体の上に砂が降り、周りの水が凍ります。

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:unbury}}
```

まず体と重なる物をどけ、粉なら頭の上へ移します。消してしまうと、埋まるたびに砂が減ってしまいます。それでも基岩と重なるときだけ、近い空きへ移します。

## 弾、改造、アイテム

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:proj}}
```

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:refit}}
```

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/actors.rs:loot}}
```

`Spark` は火花と、飛んでいる物質を兼ねます。`mat` が `Some` なら、落ちた場所でその物質になります。

`src/main.rs` に1行足します。

<!-- mod: actors -->
**`src/main.rs`** — `mod` の並びの最後に追加

```rust,ignore
mod actors;
```

**ここで確認**

<!-- run: cargo build -->
```console
cargo build
```
