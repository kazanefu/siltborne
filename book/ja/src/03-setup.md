# 3. 最初の画面を出す

## 必要なもの

1. [rustup](https://rustup.rs/) で Rust を入れます。Windows では、案内に従って Visual Studio の C++ ビルドツールも入れてください。
2. `cargo --version` が動くことを確かめます。この本は edition 2024 を使うので、Rust 1.85 より古い場合は `rustup update` を実行してください。
3. Windows Terminal を使います。古いコンソール(`conhost`)では表示が遅くなります。

```console
cargo new siltborne
cd siltborne
```

`cargo new` が作った `Cargo.toml` を、次の内容で置き換えます。

<!-- file: Cargo.toml new -->
**`Cargo.toml`** — 新規作成

```toml
{{#include ../../code/Cargo.toml}}
```

`opt-level = 2` が重要です。シミュレーションは毎秒何十万ものピクセルを調べるので、最適化なしの開発ビルドでは遊べる速さになりません。`lto = "thin"` は、クレートの境界を越えて最適化する設定です。

## 1行だけ表示する

`src/main.rs` を置き換えます。

<!-- file: src/main.rs new -->
**`src/main.rs`** — 新規作成

```rust,ignore
{{#include ../../code/stages/hello.rs}}
```

- `App` にプラグインとシステム(関数)を登録し、`run` で回します。
- `DefaultPlugin` は、入力、描画、端末の切り替え、60fps の制限をまとめて入れます。
- 描画は `OutputFrame` というマス目に `Cell` を書くだけです。1マスは文字、文字色、背景色を持ちます。
- `quit_requested` は Ctrl+C です。端末を元に戻すため、勝手に終了せず `AppExit` を要求します。

**ここで確認**

<!-- run: cargo build -->
```console
cargo build
```

`clione_audio` などが未使用だという警告が出ることがありますが、後の章で使います。

```console
cargo run
```

黄色い文字が出て、`Q` で元の画面に戻れば成功です。終了時に `clione_terminal: input status: ...` という行が出ますが、これはエンジンの正常な報告です。
