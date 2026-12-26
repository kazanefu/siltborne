# 14. 爆発、飛沫、体への影響

## 爆発

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:detonate}}
```

6章で世界が見つけた起爆点を、1ステップに6個まで爆発に変え、残りは捨てます。火薬庫が燃えたときに、1フレームで全部が爆発して固まるのを防ぎます。

`std::mem::take` で列を取り出してから回すので、爆発で倒れた敵が新しい爆発を積んでも安全です。それは次のステップで処理されます。

## 飛び散る物質

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:sparks}}
```

物質を持つ火花は、地形か体に当たると、そこに1ピクセル置かれます。自分が撃った物は最初の14ステップだけ自分に当たりません。放水した瞬間に自分が濡れるのを防ぎます。

## 触れている物の影響

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:soak}}
```

体の周囲を1ピクセル広く調べ、何に触れているかを数えます。

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/sim.rs:status}}
```

ここで「物質が主役」という柱が形になります。

- 水や冷媒で火が消え、`wet` になる。濡れている間は引火しない
- ボスは、触れた水の量だけ体力が減る
- `killer` に原因を記録し、終了画面に出す

## 死

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:death}}
```

敵は、自分の `blood` の物質と燐砂を撒いて消えます。樽背負いは大爆発を積みます。予備動力があれば、主人公は一度だけ復活します。

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/sim.rs:boss_down}}
```

ボスを倒すと、中央に足場を作って心火を置きます。溶岩の中に落ちて取れない、という終わり方を防ぐためです。

## 終わりと後始末

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/sim.rs:finish}}
```

勝敗が決まっても75ステップは画面を切り替えず、余韻を見せます。

`src/main.rs`(9章の見学用)に1行足して、ビルドを確かめます。

<!-- mod: sim -->
**`src/main.rs`** — `mod` の並びの最後に追加

```rust,ignore
mod sim;
```

**ここで確認**

<!-- run: cargo build -->
```console
cargo build
```

未使用の警告がたくさん出ますが、エラーがなければ成功です。
