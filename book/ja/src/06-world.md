# 6. 世界を動かす

`clione_pxphysics` の `PixelWorld` が、砂や水の移動、反応、破片の飛行を計算します。それを `Grid` で包みます。包む理由は3つです。

- ゲームの言葉(`Mat`)で話せる
- 霧や通電など、ゲーム固有の機能を足せる
- エンジンを替えても、直すのがここだけで済む

<!-- file: src/grid.rs new -->
**`src/grid.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/grid.rs:struct}}
```

`explored` は探索済みの記録で、4x4 ピクセルに1つです。細かくしても見た目はほとんど変わらず、配列だけが大きくなります。

## 読む

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:access}}
```

世界の外は `Bedrock` として返します。こうしておくと、地形の端の判定を呼び出し側に書かずに済みます。

## 書く

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:change}}
```

## 進める

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:step}}
```

エンジンの1ステップの後に、2つの処理を足しています。

- **起爆**: まず `count` で `primer` の有無だけを調べ、あるときだけ位置を探します。普段は軽い数え上げだけで済みます。
- **苔**: 毎回ランダムに8か所だけ見て、濡れた苔なら隣の岩へ広げます。全部を調べなくても、時間がたてば十分に広がります。

エンジンのプラグイン(`PixelPhysicsPlugin`)は使わず、`step` を自分で呼びます。弾や爆発の処理の**後**に進めたいのと、一時停止をゲーム側で決めたいからです。

## 掘ると爆ぜる

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:dig}}
```

`blast` はエンジンの `explode` に任せますが、`dig` は自作です。`explode` は粉を消さずに全部飛ばすので、ドリルに使うと、砂を掘っても砂で埋まり続けます。`dig` は、ほとんどを消して一部だけ飛ばします。例外は燐砂と液体で、必ず残します。お金が消えると、掘るのが損になるからです。

最後の `collapse_fragments` は、支えを失った塊を瓦礫にして落とします。

## 電気を流す

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:conduct}}
```

幅優先探索で、つながった導体のマスを列挙します。`limit` は、大きな湖でも計算量を抑えるための上限です。

## 動く物のための問い合わせ

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:queries}}
```

`walk` は箱を動かして、止まった位置と、壁や床に当たったかを返します。3ピクセルまでの段差を登る処理もエンジンに任せます。

## テスト

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/grid.rs:tests}}
```

水の数が変わらないこと、落ち着いた世界が計算を止めること(`is_at_rest`)、油が浮くことなどを確かめます。眠らない物質が1つでもあると、広い層が一気に重くなるので、2つ目は特に大切です。

## 砂場で遊ぶ

`src/main.rs` を置き換えて、触れるようにします。後で本物のゲームに置き換えます。

<!-- file: src/main.rs new -->
**`src/main.rs`** — 新規作成

```rust,ignore
{{#include ../../code/stages/sandbox.rs}}
```

**ここで確認**

<!-- run: cargo test -->
```console
cargo test
```

7件のテストが通ります。「使われていない」という警告は、まだ呼び出し側がないためで、問題ありません。

```console
cargo run
```

| 操作 | 動作 |
|---|---|
| `1`〜`9` `0` | 砂、水、油、炎、溶岩、酸、爆薬、岩、冷媒、可燃ガス |
| 左クリック | 置く |
| 右クリック | 消す |
| `B` | マウスの位置で爆発 |
| `Esc` | 終了 |

油を溜めて火をつける、岩の橋の両端を爆破して落とす、などを試してください。**この時点で楽しくなければ、先へ進む前に5章の数値を調整する価値があります。** 物質が主役のゲームだからです。
