# 13. 弾

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:projectiles}}
```

追尾は、向きだけを変えて速さを保ちます。速さを戻さないと、曲がるたびに加速してしまいます。

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/sim.rs:trail}}
```

## すり抜けない移動

速い弾は1ステップで4ピクセル以上進みます。一度に動かすと薄い壁を飛び越えるので、1ピクセルずつ進めて毎回調べます。

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:collide}}
```

壁に当たったときの優先順位は、**掘る → 跳ね返る → 着弾**です。掘る弾は予算 `dig` を使い切ると普通の弾に戻ります。跳ね返りは、横だけ、縦だけ動かした位置を調べて、どちらの向きの壁かを判断します。

## 着弾

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/sim.rs:impact}}
```

`p.dead` を先に立てるのは、削除の命令が後で効くからです。凍結弾は水を氷に、溶岩を岩に変え、雷撃は `conduct` でつながった水や鋼材に触れている全員へ届きます。自分も含みます。

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/sim.rs:released}}
```

信管の中身は、弾の列を処理し終えてから放ちます。転移は、着弾点の近くで体が入る空きを探してから移動します。
