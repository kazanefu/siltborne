# 22. 自分のゲームにする

仕組みを使って、次は自分の作品を作ってください。よくある追加の手順をまとめます。

## 物質を足す

例: 触れた水を吸って消える「乾燥剤」。

1. `mat.rs` の `enum Mat` に `Desiccant` を足す。**`Fire` より前**に置く。
2. `TABLE` と `Mat::ALL` の同じ位置にも足し、両方の要素数を `25` にする。
3. `Substances::new` に反応を足す。

```rust,ignore
all.add_reaction(of(Mat::Desiccant), of(Mat::Water), to(0.2, Mat::Air).self_becomes(MaterialId::EMPTY, 0.1));
```

4. `codex.rs` の `mat_page` に解説を1文足す。忘れると、`match` がコンパイルエラーで教えてくれる。
5. `grid.rs` のテスト `matter_keeps_its_identity_in_the_engine` が通れば、番号の対応は正しい。

`Fire` が最後でなければならないのは、`from_id` がそれ以降の番号をすべて火とみなすからです。

## カートリッジを足す

1. `gun.rs` の `enum Cart`、`CARTS`、`Cart::ALL` の同じ位置に足し、要素数を増やす。
2. 弾なら、`gun.rs` の `flight` に速さや威力を、`sim.rs` の `fly_projectiles` の着弾に効果を書く。何も書かなければ、普通の弾として動く。
3. 修飾なら、`Mods` にフィールドを足し、`draw` で設定し、使う場所で読む。
4. `codex.rs` の `cart_page` に解説を足す。
5. `cargo test` が、全修飾との組み合わせを自動で撃つ。

## 敵を足す

1. `actors.rs` の `enum Breed` と `info` に足す。絵の大きさを `w`、`h` に合わせる。
2. `sim.rs` の `drive_foes` に動きを書く。書き忘れると、`match` がコンパイルエラーで教えてくれる。
3. `level.rs` の `FOES` に、出したい層で足す。
4. `Breed::FOES` に足して要素数を増やし、`codex.rs` の `foe_page` に解説を書く。

まず `blood` を考えてください。何を撒くかが、その敵の一番の個性になります。

## 層を足す

`DEPTHS`、`ZONE_NAMES`、`ROCKS`、`FOES`、`depth` の中の層ごとの表、`sfx.rs` の曲を増やします。`ROCKS` と `ZONE_NAMES` の最後の要素はボスの部屋なので、その手前に入れます。`DEPTHS` を使わず `4` と書いている箇所(`Place::name` の `ZONE_NAMES[4]`、`arena` の `Grid::new(w, h, 4, seed)`、`sfx.rs` の曲番号)も直してください。

## 題材を替える

この本のコードを土台にしても、名前、絵、文章、地形、曲を自分のものに替えれば、まったく別の作品になります。まず `Breed::info` の絵と、`gun.rs` の名前から始めるのがお勧めです。2章の「1文」を自分で書くところから、もう一度始めてみてください。
