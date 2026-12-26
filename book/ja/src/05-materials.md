# 5. 乱数と物質

## 乱数

外部クレートは使わず、小さな生成器を自分で持ちます。同じシードから同じ地形を作れることが目的です。

<!-- file: src/rng.rs new -->
**`src/rng.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/rng.rs:all}}
```

`new` のかき混ぜ処理には意味があります。xorshift 系は、1、2、3 のような近いシードから始めると最初の数回が似てしまうので、ビットを散らしてから使います。末尾の `| 1` は、状態が0になって永遠に0を返すのを防ぎます。

## 物質の種類

<!-- file: src/mat.rs new -->
**`src/mat.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/mat.rs:enum}}
```

`Kind`(動き方)はエンジンの `MaterialKind` をそのまま別名で使います。`Empty` `Solid` `Powder` `Liquid` `Gas` `Fire` の6種類で、これだけで落ち方が決まります。

次は、1種類あたりの性質です。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:info}}
```

`m` は既定値を埋める補助関数です。`const fn` なので、次の表は実行時の初期化なしで使えます。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:table}}
```

`..m(...)` で「既定値のうち、ここだけ違う」を1行で書けます。新しい物質を足すときに触るのは、ほぼこの表だけです。数値の決め方は次のとおりです。

- **密度**: 大きいほど下に沈む。油(80)は水(100)に浮き、燐砂(230)は何にでも沈む。
- **硬さ**: 爆発や掘削の威力と比べる。基岩の 255 は「絶対に壊れない」という特別な値。
- **引火しやすさ**: 256分の1単位。木材の 9 はじわじわ、ガスの 255 は一瞬で燃える。
- **明るさ**: 0より大きいと、周りを照らす光源になる(15章)。

層ごとに岩の色を変えて、降りた実感を出します。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:rocks}}
```

## エンジンの物質に翻訳する

`clione_pxphysics` は、物質を `MaterialId` という番号で扱います。`Mat` と番号の対応表を作ります。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:substances}}
```

ここに2つの工夫があります。

**番号をそろえる。** 空気(`EMPTY`、番号0)以外を `Mat::ALL` の順に登録するので、番号と `Mat` の並びが一致します。逆引きは配列を1回引くだけです。

**火を4種類に分ける。** ルールから見れば全部「炎」ですが、内部では、普通の炎、すぐ消える小さな炎 `flame`、爆薬の導火線 `fuse`、起爆の目印 `primer` を区別します。爆薬は燃えると `fuse` になり、14ステップ後に9%の確率で `primer` に変わります。世界の側が `primer` を見つけたら爆発させます(6章)。エンジンには「燃え尽きた」という通知がないので、物質の変化で表しています。

燃え方と寿命を設定します。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:decays}}
```

蒸気が60%の確率で水に戻るのは、水を蒸発させても少し残るようにするためです。溶岩は `viscosity`(その場にとどまる確率)を高くして、どろりと流します。

触れたときの反応です。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:reactions}}
```

`add_reaction(A, B, ...)` は「A が隣の B に触れたとき」です。酸は、対象ごとに手で書かず、条件に合う物質すべてに登録します。物質を足しても、酸に溶けるかを考え忘れません。

<!-- file: src/mat.rs cont -->
**`src/mat.rs`** — 直後に追加(空行なし)

```rust,ignore
{{#include ../../code/src/mat.rs:rubble}}
```

`debris` は、支えを失った固体が崩れるときと、爆発で飛び散るときの姿です。

最後に、`Mat` のメソッドを付けます。

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:mat_impl}}
```

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/mat.rs:mat_info}}
```

`from_id` は、24番以降の番号をすべて `Fire` として返します。先ほどの3種類の特別な火が、ルールからは普通の炎に見えるのはこのためです。

ここではまだビルドしません。次の章で世界とつないでから確認します。
