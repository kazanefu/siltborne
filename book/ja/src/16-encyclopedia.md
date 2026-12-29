# 16. 図鑑を作る

組み合わせで遊ぶゲームでは、数値が見えることも遊びの一部です。弾、敵、アイテム、物質を4つの分類に分けて一覧にし、選んだもののページを横に出します。

![敵のページ](images/codex.png)

## 説明を嘘にしない

図鑑で一番難しいのは、描画ではなく**正しさ**です。威力を調整したのに説明が古いまま、という事故は必ず起きます。そこで、数値を文章として書き写さず、7章と8章で作った定数と表から組み立てます。

```text
gun.rs / actors.rs の定数 ─┬→ sim.rs    ルールが使う
                           └→ codex.rs  図鑑が表示する
```

## 開いているページ

<!-- file: src/codex.rs new -->
**`src/codex.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/codex.rs:state}}
```

`back` は、閉じたときに戻る画面です。`rows` を分類ごとに持つので、分類を行き来しても選んだ位置を忘れません。

一覧の位置は `first` だけが計算し、描画とクリック判定の両方で使います。

## 1ページの形

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:page}}
```

どの分類も同じ `Page` に変換します。描く側は、相手が弾か敵かを知りません。分類を増やすときも、`Page` を作る関数を1つ足すだけです。

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:power}}
```

内部の値は1ステップあたりなので、読む人のために1秒あたりへ直します。`power` は短い表記で、次の章の編集画面と、落ちている弾の説明でも使います。

## カートリッジ

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:carts}}
```

弾の種類によって、意味のある行だけを出します。噴射には射程がなく、修飾には直撃がありません。

`match` に `_` を使っていないことに注目してください。カートリッジを足すと、解説を書くまでコンパイルが通りません。**書き忘れを、人ではなくコンパイラに見つけさせます。**

## 敵

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:foes}}
```

出る層は `level::FOES` から、効かない物質は `immune` から求めます。出現表を変えれば、図鑑も変わります。

## アイテムと改造

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:things}}
```

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:refits}}
```

## 物質

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:mats}}
```

燃えやすさは 1/256 単位の数字より、言葉の方が伝わります。どこで区切るかだけを決めて、言葉に置き換えます。

## 並べて描く

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:layout}}
```

日本語には空白がないので、折り返しは文字の幅を足しながら行います。句読点や閉じ括弧が行の先頭に来ないよう、右の余白にはみ出させます。

敵の絵は、15章と同じ `▀` で上下2ピクセルを1マスにまとめます。

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:draw}}
```

## 収まることを確かめる

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/codex.rs:tests}}
```

一番小さい窓(76x22)で、全ページが下にはみ出さないこと、数値が絵や右端にぶつからないことを調べます。文章を直すたびに78ページを目で見る必要はありません。

`src/main.rs` に1行足します。

<!-- mod: codex -->
**`src/main.rs`** — `mod` の並びの最後に追加

```rust,ignore
mod codex;
```

**ここで確認**

<!-- run: cargo test -->
```console
cargo test
```

テストは15件になります。図鑑を開くキーは、次の章でつなぎます。
