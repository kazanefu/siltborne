# 15. 世界を描く

<!-- file: src/view.rs new -->
**`src/view.rs`** — 新規作成

```rust,ignore
{{#include ../../code/src/view.rs:view}}
```

## 文字と塗り

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:text}}
```

全角文字は2マスを使います。左のマスに文字を、右のマスに `Cell::WIDE_TAIL` を置くと、エンジンが列をそろえます。背景を指定しない文字は、下の絵の背景色を引き継ぎます。

## 物質の色

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:color}}
```

ピクセルごとの色むらはエンジンが持っています。ここで足すのは3つです。空気の奥に見えるれんが模様、液体のゆらぎ、地面の上端の明るい縁。縁があるだけで、足場がはっきり見えます。

## 光

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:light}}
```

全ピクセルに光線を飛ばすと重いので、近似します。

1. 2x2 ピクセルを1マスとし、光源の明るさを置く
2. 左上から右下へ、右下から左上へと交互に4回なめ、隣の明るさから減衰を引いた値で更新する
3. 減衰は空気で小さく(0.019)、固体で大きい(0.15)

壁の向こうは暗くなり、曲がり角には光が回り込みます。

## カメラ

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:camera}}
```

照準の方向へ少し先を見せ、毎フレーム16%ずつ近づけます。面が変わったときは `snap` で一気に移します。

## 全体の描画

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:world}}
```

動く物をすべて光源の候補として集めます。続いて、地形を塗ります。

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:compose}}
```

- 一度照らした場所は `explored` になり、離れても薄く見えます。
- 明るさを14段階に丸めます。端末へは変わったマスだけが送られるので、なめらかに変化させると、全マスが毎フレーム変わって遅くなります。**見た目ではなく、通信量のための工夫です。**

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:effects}}
```

最後に、上下2ピクセルを1マスにまとめます。

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:halfblock}}
```

## 生き物とアイテム

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:creature}}
```

状態異常は体の色で示します。小さな絵では、アイコンより色の方が伝わります。

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:item}}
```

## 地図

<!-- file: src/view.rs add -->
**`src/view.rs`** — 続きに追加

```rust,ignore
{{#include ../../code/src/view.rs:map}}
```

世界全体を画面に収まる倍率で間引いて描きます。未探索の場所は隠します。

`src/main.rs` に1行足します。

<!-- mod: view -->
**`src/main.rs`** — `mod` の並びの最後に追加

```rust,ignore
mod view;
```

**ここで確認**

<!-- run: cargo build -->
```console
cargo build
```
