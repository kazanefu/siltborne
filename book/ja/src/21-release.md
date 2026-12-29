# 21. 公開する

## ゲームを配る

```console
cargo build --release
```

`target\release\siltborne.exe` だけで動きます。画像も音声ファイルも要りません。遊ぶ人には、次の4点を伝えてください。

- Windows Terminal で実行すること
- 80x24 以上、できれば 120x35 以上の広さ
- 日本語入力をオフにすること
- `Ctrl` + `-` で文字を小さくすると視界が広がること

署名のない exe は、Windows が初回に警告を出すことがあります。

## 公開前の確認

- 名前、絵、文章、曲が、自分のものか、使用を許されたものか
- 使っているクレートのライセンス(Clione は MIT または Apache-2.0)
- `cargo test --release` がすべて通ること

## この本を公開する

この本は [mdBook](https://rust-lang.github.io/mdBook/) で作っています。

```text
book/
├ ja/  en/      各言語の原稿と設定
├ code/         本に載せるコード
├ check.py      手順どおりに作れるかの検証
docs/           ビルド結果(公開するのはここ)
├ index.html    言語の選択
└ ja/  en/
```

```console
cargo install mdbook
mdbook build book/ja
mdbook build book/en
```

GitHub Pages で公開する手順は次のとおりです。

1. `docs/` を含めてコミットし、GitHub へ push する
2. リポジトリの **Settings → Pages** を開く
3. Source を **Deploy from a branch**、ブランチを `main`、フォルダーを `/docs` にして保存する

`docs/.nojekyll` は、GitHub が余計な変換をしないための空ファイルです。消さないでください。
