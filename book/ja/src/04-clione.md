# 4. エンジンの基礎

この本で使う Clione の知識は、この章で全部です。詳しくは[公式ドキュメント](https://kazanefu.github.io/clione_docs/ja/)を見てください。

## ECS を3行で

- **リソース**: 型ごとに1つだけある値。この本では世界 `Grid`、進行 `Run`、入力 `Controls` など。
- **エンティティとコンポーネント**: たくさんある物。この本では `Creature`(生き物)、`Proj`(弾)、`Item`(拾える物)の3種類だけ。
- **システム**: 毎フレーム呼ばれる関数。`&mut SystemContext` から必要な物を取り出して使う。

## 1フレームの順番

```text
FixedUpdate(0回以上) → PreInput → Input → PreUpdate → Update
    → PostUpdate → RenderPrepare → Render
```

| ステージ | この本で置くもの |
|---|---|
| `FixedUpdate` | ゲームのルールすべて(毎秒60回の固定間隔) |
| `Update` | 入力を `Controls` に翻訳、効果音と曲 |
| `RenderPrepare` | 世界と HUD の描画 |

`FixedUpdate` が入力より**前**に走る点に注意してください。ルールが見るのは前のフレームの入力です。1フレームに2回走ることも、0回のこともあります。そのため「押した瞬間」の入力を直接読むと、取りこぼしや二重処理が起きます。10章で、`Controls` に溜めて消費する形で解決します。

## 必ず守る規則

**1つのシステムは、同じ型を2回要求できません。** 片方が可変なら、もう片方が読み取りでも、起動後にパニックになります。

```rust,ignore
fn bad(ctx: &mut SystemContext) {
    let a = ctx.resource_mut::<Grid>().unwrap();
    let b = ctx.resource::<Grid>().unwrap(); // ここで止まる
}
```

避け方は2つです。最初に1回だけ取り出して、ほかの関数には引数で渡す。または、システムを分ける。この本の描画が `draw_scene` と `draw_overlay` に分かれているのはこのためです。

**生成と削除は後で反映されます。** `ctx.spawn()` は番号をすぐ返しますが、`ctx.commands()` への命令が効くのはシステムが終わった後です。そのため、消すと決めた弾を同じフレーム内で二度処理しないように、弾に `dead` フラグを持たせます。

`&mut World` を受け取るシステムなら、すぐに反映されます。面の読み込みのように、全部を入れ替える処理に使います。

## 状態

画面の切り替えには `State<Screen>` を使います。`set` で変更を予約すると、`OnEnter(Screen::Dead)` に登録したシステムが、その状態に入ったときに1回だけ動きます。

## ファイルの構成

```text
main.rs   組み立てと起動
 ├ ui.rs      入力の翻訳、HUD、各画面
 ├ view.rs    世界の描画
 ├ sfx.rs     音
 └ sim.rs     ルール
    ├ level.rs   地形生成
    ├ actors.rs  生き物、弾、アイテムのデータ
    ├ gun.rs     武器
    └ grid.rs    世界
       ├ mat.rs   物質
       └ rng.rs   乱数
```

`ui.rs` は `sim.rs` のデータを読みますが、`sim.rs` は `ui.rs` を知りません。だから、端末なしでルールだけをテストできます。
