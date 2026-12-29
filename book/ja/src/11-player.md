# 11. 主人公

1つの長い関数を、役割ごとに分けて載せます。順に続けて貼ってください。

## 移動

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:player}}
```

- 横は、目標の速さに一定の割合で近づけます。`grip` を空中で小さくすると、慣性が出ます。
- ジェットは燃料を使います。着地で素早く、空中でわずかに回復します。着地の回復が主なので、足場を探す動機が生まれます。
- 水中では重力と最高速が下がり、燃料を使わずに泳げます。

## 燐砂を拾う

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:glim}}
```

お金は地形の一部です。触れた燐砂のピクセルを消して、数を足します。

## タンク

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:tank}}
```

タンクに入るのは1種類だけです。放水は `fling` で物質を飛ばすだけで、専用の水の弾はありません。水なら火が消え、油なら燃える。効果は物質が決めます。

## 撃つ

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:weapons}}
```

銃口が壁に入っているときは、体に近い空きまで引き戻します。これがないと、壁に密着して撃ったときに弾が壁の中から出ます。

## 調べる

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:interact}}
```

`std::mem::take(&mut ctl.interact)` が「溜めて消費する」入力です。持ちきれないノズルは、手元の物をその場に置いて交換します。

## 弾を作る

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:launch}}
```

放水、放油、砂は、弾ではなく物質を直接飛ばします。それ以外は、7章の `flight` の値に修飾を掛けて `Proj` を作ります。
