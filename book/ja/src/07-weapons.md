# 7. 武器を組み立てる仕組み

武器は**ノズル**(銃本体)と**カートリッジ**(部品)でできています。ノズルの枠に並べた部品を左から順に読み、弾になる部品まで進んだら発射します。

```text
[増圧] [二連結] [火花弾] [榴弾]
   │       │       └───┴─ この2発が同時に出る
   │       └ 続く2発をまとめる
   └ 以降の弾の威力 +60%
```

部品の役割は4つだけです。

| 役割 | 働き |
|---|---|
| `Shot` | 弾を1発作る |
| `Mod` | 同じ発射の中の、以降の弾を強化する |
| `Link(n)` | 必要な弾の数を n-1 増やす |
| `Fuse` | 次の弾の中に、その次の弾を入れる。着弾時に放たれる |

<!-- file: src/gun.rs new -->
**`src/gun.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/gun.rs:types}}
```

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:numbers}}
```

`Flight` は弾の飛び方と直撃の威力です。威力や半径は、使う場所に直接書かず、ここに名前を付けて集めます。13章の処理と16章の図鑑が同じ値を読むので、調整しても説明がずれません。

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:info}}
```

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:table}}
```

`tier` は出現し始める層です。強い部品や事故を起こしやすい部品を後ろに回します。

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:cart}}
```

`CARTS[self as usize]` は、`enum` と表の順番が同じことに頼っています。ずれると別の部品の説明が出るので、テストで守ります。

## 弾とノズルのデータ

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:shot}}
```

`Shot` が `Vec<Shot>` を持つのが要点です。信管で「弾の中の弾」を作れます。撃つ瞬間に中身がすべて決まり、着弾側は取り出すだけです。

## 作る

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:nozzle}}
```

ランダム生成では、8割を同じ弾でそろえます。全部を完全な乱数にすると、まとまりのない武器ばかりになるためです。転移弾は、拾った直後に撃つと事故になるので、初期装填から外します。

## 撃つ

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:fire}}
```

最後の部品まで読んだら先頭に戻り、`delay` ではなく長い `reload` を待ちます。部品が少ないほど早く一周するので、短い構成にも意味が生まれます。

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:draw}}
```

`need` は「あと何発必要か」です。連結はこれを増やし、弾は減らします。信管を読んだ後の弾は、`draw` を再帰で呼んで中身を引きます。中身には、外側の強化を引き継ぎません。引き継ぐと、1つの強化が何重にも効いてしまいます。

圧力が足りない部品は飛ばされ、`starved` に記録されます。空撃ちの音を鳴らすためです。

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/gun.rs:tests}}
```

`src/main.rs` の `mod` の並びの最後に、1行足します。

<!-- mod: gun -->
**`src/main.rs`** — `mod` の並びの最後に追加

```rust,ignore
mod gun;
```

**ここで確認**

<!-- run: cargo test -->
```console
cargo test
```

テストは11件になります。
