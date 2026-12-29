// ANCHOR: state
//! The encyclopedia: every cartridge, foe, item, and material with its numbers.
//!
//! Numbers come from the constants and tables that the simulation uses, so that the
//! pages cannot disagree with the game.

use crate::{
    actors::*,
    gun::*,
    level::{self, Place},
    mat::{Kind, Mat},
    sim::{RACK, Screen, TANK_CAP},
    view::{fill, text, text_width},
};
use clione::{char_width, prelude::*};

type Rgb = [u8; 3];
const GOLD: Rgb = [255, 206, 66];
const PALE: Rgb = [226, 228, 236];
const DIM: Rgb = [138, 144, 160];
const BLUE: Rgb = [150, 220, 255];
const PANEL: Rgb = [15, 17, 25];

const TABS: [&str; 4] = ["カートリッジ", "敵", "アイテム", "物質"];
/// Items that are not refits, in the order of the list.
const THINGS: [&str; 7] = ["ノズル", "備品箱", "動力核", "修理台", "ハッチ", "心火", "タンク"];
/// First row and column of the list, and the column of the page.
const TOP: i32 = 2;
const LIST_W: i32 = 23;
const PAGE_X: i32 = 26;

/// What the encyclopedia shows.
pub struct Codex {
    pub tab: usize,
    rows: [usize; TABS.len()],
    /// The screen to return to.
    pub back: Screen,
}

impl Default for Codex {
    fn default() -> Self {
        Self { tab: 0, rows: [0; TABS.len()], back: Screen::Title }
    }
}

impl Codex {
    pub fn show(&mut self, c: Cart) {
        self.tab = 0;
        self.rows[0] = c as usize;
    }
    #[cfg(test)]
    pub fn row(&self) -> usize {
        self.rows[self.tab]
    }
    pub fn turn(&mut self, by: i32) {
        self.tab = (self.tab as i32 + by).rem_euclid(TABS.len() as i32) as usize;
    }
    pub fn scroll(&mut self, by: i32) {
        let row = &mut self.rows[self.tab];
        *row = (*row as i32 + by).rem_euclid(count(self.tab) as i32) as usize;
    }
    pub fn click(&mut self, at: Vec2i, rows: i32) {
        if at.y == 0 {
            if let Some(i) = (0..TABS.len()).find(|i| (tab_x(*i)..tab_x(i + 1) - 1).contains(&at.x)) {
                self.tab = i;
            }
        } else if at.x < LIST_W && (TOP..TOP + list_h(rows)).contains(&at.y) {
            let i = self.first(rows) + (at.y - TOP) as usize;
            if i < count(self.tab) {
                self.rows[self.tab] = i;
            }
        }
    }
    /// First visible entry; the selected one stays near the middle.
    fn first(&self, rows: i32) -> usize {
        let h = list_h(rows).max(1) as usize;
        self.rows[self.tab].saturating_sub(h / 2).min(count(self.tab).saturating_sub(h))
    }
}

fn list_h(rows: i32) -> i32 {
    rows - TOP - 1
}

fn tab_label(i: usize) -> String {
    format!(" {} {} ", i + 1, TABS[i])
}

fn tab_x(i: usize) -> i32 {
    1 + (0..i).map(|i| text_width(&tab_label(i)) + 1).sum::<i32>()
}

fn count(tab: usize) -> usize {
    match tab {
        0 => Cart::ALL.len(),
        1 => Breed::FOES.len(),
        2 => THINGS.len() + Refit::ALL.len(),
        _ => Mat::ALL.len() - 1, // without air
    }
}
// ANCHOR_END: state

// ANCHOR: page
struct Page {
    name: &'static str,
    icon: char,
    color: Rgb,
    sprite: &'static [&'static str],
    stats: Vec<(&'static str, String)>,
    notes: Vec<String>,
}

fn page(tab: usize, i: usize) -> Page {
    match tab {
        0 => cart_page(Cart::ALL[i]),
        1 => foe_page(Breed::FOES[i]),
        2 if i < THINGS.len() => thing_page(i),
        2 => refit_page(Refit::ALL[i - THINGS.len()]),
        _ => mat_page(Mat::ALL[i + 1]),
    }
}
// ANCHOR_END: page

// ANCHOR: power
/// Seconds of a number of steps.
fn secs(steps: i32) -> String {
    format!("{:.1}秒", steps as f32 / 60.0)
}

/// A number without needless decimals.
fn num(v: f32) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.1}") }
}

/// Damage per second of a damage per step.
fn per_sec(v: f32) -> String {
    format!("毎秒 {}", num(v * 60.0))
}

/// Damage in short form, with a space behind it. Empty if the cartridge does none by itself.
pub fn power(c: Cart) -> String {
    if c.info().role != Role::Shot || c.jet().is_some() {
        return String::new();
    }
    let hit = num(c.flight().dmg);
    match c {
        Cart::Bomb => format!("威力{hit}+爆発{} ", num(BOMB_BLAST.1)),
        Cart::Arc => format!("威力{hit}+放電{} ", num(ARC_SHOCK.0)),
        _ => format!("威力{hit} "),
    }
}

fn blast_text((r, dmg): (f32, f32)) -> String {
    format!("最大 {} (半径 {}マス)", num(dmg), num(r))
}
// ANCHOR_END: power

// ANCHOR: carts
fn cart_page(c: Cart) -> Page {
    let i = c.info();
    let f = c.flight();
    let mut stats = Vec::new();
    stats.push(("種類", match i.role {
        Role::Shot if c.jet().is_some() => "弾(物質を噴射)".into(),
        Role::Shot => "弾".into(),
        Role::Mod => "修飾".into(),
        Role::Link(n) => format!("連結({n}発同時)"),
        Role::Fuse => "信管".into(),
    }));
    if i.role == Role::Shot {
        if let Some(m) = c.jet() {
            stats.push(("直撃", "なし".into()));
            stats.push(("噴射量", format!("{} {}マス/回", m.info().name, num(JET_DROPS))));
        } else {
            stats.push(("直撃", num(f.dmg)));
            match c {
                Cart::Bomb => stats.push(("爆発", blast_text(BOMB_BLAST))),
                Cart::Arc => stats.push(("放電", format!("{} (自分には {})", num(ARC_SHOCK.0), num(ARC_SHOCK.1)))),
                Cart::Acid => stats.push(("飛散", format!("酸 {ACID_DROPS}マス"))),
                Cart::Magma => stats.push(("飛散", format!("溶岩 {MAGMA_DROPS}マス"))),
                Cart::Flame => stats.push(("延焼", format!("{} を1.7秒", per_sec(BURN_HARM)))),
                _ => {}
            }
            stats.push(("速度", format!("{:.0}マス/秒", f.speed * 60.0)));
            stats.push(if f.gravity > 0.0 {
                ("飛び方", format!("落ちていく (最長 {})", secs(f.life)))
            } else {
                ("射程", format!("約{:.0}マス", f.speed * f.life as f32))
            });
            if f.bounce > 0 {
                stats.push(("反射", format!("{}回", f.bounce)));
            }
        }
    }
    stats.push(("圧力", num(i.cost)));
    stats.push(("発射間隔", format!("{:+.2}秒", i.delay as f32 / 60.0)));
    stats.push(("値段", format!("燐砂 {} (分解で +{})", i.price, i.price / 5)));
    stats.push(("出現", if i.tier == 0 { "第1層から".into() } else { format!("第{}層から (箱と店は1層早い)", i.tier + 1) }));

    let more = match c {
        Cart::Spark => "当たった場所のまわりの燃える物に火をつける。飛ぶ途中で触れた油やガスにも引火する。".into(),
        Cart::Drill => "掘れる量を使い切るまで岩を貫き、敵も貫通する。緻密岩は少ししか削れず、鋼材と基岩は掘れない。".into(),
        Cart::Bomb => format!("爆発は中心から離れるほど弱く、端で約3割になる。自分も爆発ダメージの{:.0}%を受ける。", BLAST_ON_DIVER * 100.0),
        Cart::Water => "延焼を消し、敵を濡らす。濡れた敵には雷撃がよく効く。熔ナメクジと大釜には水そのものが大きなダメージになる。".into(),
        Cart::Oil => "それだけでは無害。敵の足元にまいてから火花弾や火炎で燃やす。".into(),
        Cart::Acid => format!("飛び散った酸に触れた敵は{}〜{}のダメージを受け続ける。増圧で増えるのは直撃だけ。", per_sec(acid_harm(1)), num(acid_harm(ACID_CELLS) * 60.0)),
        Cart::Flame => format!("水に触れるまで敵を燃やす。熔ナメクジと大釜は燃えず、直撃も{:.0}%になる。", FLAME_ON_HOT * 100.0),
        Cart::Frost => format!("敵の動きを約3秒間半分にする。熔ナメクジと大釜には直撃が{}倍。着弾点から半径5マスの水は氷、溶岩は岩になり、火は消える。", num(FROST_ON_HOT)),
        Cart::Arc => format!("着弾点につながった水、酸、毒泥、鋼材を伝って放電し、触れている者すべてに当たる。濡れた敵には直撃が{}倍。同じ水に浸かっていると自分も感電する。", num(ARC_ON_WET)),
        Cart::Bounce => "狭い坑道で撃つと、跳ね返って角の向こうまで届く。".into(),
        Cart::Seeker => format!("{}マス以内で一番近い敵へ曲がる。壁はよけない。", num(HOMING_RANGE)),
        Cart::Magma => format!("溶岩に触れた者は{}のダメージを受け、燃え上がる。増圧で増えるのは直撃だけ。", per_sec(LAVA_HARM)),
        Cart::Warp => "着弾するか射程の端に着くと、その場所へ移動する。体が入らないときは近くの空きを探す。".into(),
        Cart::Sand => "砂は積もって足場になる。溶岩や酸の池を埋めるのにも使える。".into(),
        Cart::Twin | Cart::Triple => "弾は少し広がって飛ぶ。連結と同じ引き金で先に効いた修飾は、同時に出る弾すべてにかかる。".into(),
        Cart::Force => "直撃と、その弾が起こす爆発や放電の威力が増える。重ねると掛け算で強くなる。放水などの噴射では量が増える。".into(),
        Cart::Haste => "重ねると掛け算で速くなる。放物線の弾は遠くまで届くようになる。".into(),
        Cart::Homing => format!("{}マス以内で一番近い敵へ曲がる。放水などの噴射には効かない。", num(HOMING_RANGE)),
        Cart::Fuse => "着弾するか寿命が尽きると、抱えた弾を放つ。壁や敵に当たったときは来た方向へ跳ね返すように出る。抱えた弾を強めたいときは、修飾を1発目の後ろに置く。".into(),
        Cart::Burst => format!("爆発は{}。増圧も効く。近くで使うと自分も巻き込まれる。放水などの噴射には効かない。", blast_text(BURST_BLAST)),
        Cart::OilTrail => "弾が通った空気のマスを油に変える。あとから火をつけると軌跡ごと燃える。".into(),
        Cart::FireTrail => "弾が通った空気のマスに火を置く。木材や油の近くでは燃え広がるので注意。".into(),
        Cart::Rapid => "圧力を使わない。ノズルの間隔と合わせて、最短で1/60秒まで縮む。".into(),
        Cart::Bore => format!("掘削弾の約{:.0}%の量を掘り、掘れる間は敵も貫く。", BORE_DIG as f32 / Cart::Drill.flight().dig as f32 * 100.0),
        Cart::Rubber => format!("重ねると{RUBBER_BOUNCES}回ずつ増える。反射弾にも足される。"),
    };
    Page { name: i.name, icon: i.icon, color: i.color, sprite: &[], stats, notes: vec![format!("{}。", i.desc), more] }
}
// ANCHOR_END: carts

// ANCHOR: foes
fn foe_page(b: Breed) -> Page {
    let i = b.info();
    let mut stats = vec![("耐久", num(i.hp))];
    if i.touch > 0.0 {
        stats.push(("接触", num(i.touch)));
    }
    let shot = |(dmg, every): (f32, i32)| format!("{} / {}ごと", num(dmg), secs(every));
    match b {
        Breed::Stalk => stats.push(("胞子", shot(STALK_SPORE))),
        Breed::Slug => stats.push(("溶岩の飛沫", shot(SLUG_SPIT))),
        Breed::Drone => stats.push(("鋲", format!("{} x2発 / {}ごと", num(DRONE_RIVET.0), secs(DRONE_RIVET.1)))),
        Breed::Wisp => stats.push(("凍てつく弾", shot(WISP_CHILL))),
        Breed::Keg => stats.push(("爆発", blast_text(KEG_BLAST))),
        Breed::Boiler => {
            stats.push(("火球", num(BOILER_ORB)));
            stats.push(("飛沫と鋲", num(BOILER_SHOT)));
        }
        _ => {}
    }
    stats.push(("移動", match (i.flies, i.speed) {
        (_, 0.0) => "動かない".into(),
        (true, v) => format!("飛行 {:.0}マス/秒", v * 60.0),
        (false, v) => format!("歩行 {:.0}マス/秒", v * 60.0),
    }));
    let mut proof = Vec::new();
    if b.fireproof() {
        proof.push("炎と溶岩");
    }
    for (m, s) in [(Mat::Acid, "酸"), (Mat::Sludge, "毒泥"), (Mat::Coolant, "冷媒")] {
        if b.immune(m) {
            proof.push(s);
        }
    }
    if !proof.is_empty() {
        stats.push(("効かない", proof.join("、")));
    }
    match b {
        Breed::Slug => stats.push(("弱点", format!("水と冷媒 {}", per_sec(QUENCH_SLUG)))),
        Breed::Boiler => stats.push(("弱点", "水と冷媒".into())),
        _ => {}
    }
    stats.push(("出現", if b == Breed::Boiler {
        Place::Arena.name()
    } else {
        let at: Vec<String> = (0..level::DEPTHS).filter(|d| level::FOES[*d].contains(&b)).map(|d| (d + 1).to_string()).collect();
        format!("第{}層", at.join("、"))
    }));
    stats.push(("落とす物", format!("燐砂 {}、まれに弾 ({:.0}%)", b.glim(), CART_DROP * 100.0)));
    stats.push(("得点", i.score.to_string()));

    let more = match b {
        Breed::Diver => String::new(),
        Breed::Crab => "気づくと地面を走って追い、近づくと跳びかかる。水や穴の向こうからなら安全に撃てる。倒すと毒泥を残す。".into(),
        Breed::Moth => "ふらつきながら近づいてくる。弱いが、倒すと火をまき散らすので、油やガスの近くでは離れて撃つ。".into(),
        Breed::Stalk => format!("その場から山なりに胞子を飛ばす。当たると{}の毒を2.5秒受け、毒泥が飛び散る。壁を挟めば撃ってこない。", per_sec(POISON_HARM)),
        Breed::Jelly => "頭上に寄ってきて酸を垂らす。真下に立たず、横や上から狙う。倒すと酸が飛び散る。".into(),
        Breed::Drone => "一定の距離を保ち、赤く光った直後に鋲を2連射する。光ったら動くか、壁に隠れる。倒すと油を残す。".into(),
        Breed::Wisp => "少し離れて回りながら撃ってくる。当たると1.5秒間、動きが半分になる。倒すと冷媒を残す。".into(),
        Breed::Slug => format!("通った跡に火を残し、溶岩を吐く。凍結弾の直撃は{}倍。放水を浴びせ続けるのが早い。倒すと溶岩が飛び散るので、とどめは離れて。", num(FROST_ON_HOT)),
        Breed::Borer => "岩を食い破って壁の中からまっすぐ来る。ときどき1秒ほど加速する。緻密岩と鋼材は食べられない。".into(),
        Breed::Keg => format!("走ってきて、{}マスまで近づくと自爆する。倒しても爆発するので、遠くで仕留めてほかの敵を巻き込む。自分が受けるのは爆発の{:.0}%。", num(KEG_FUSE), BLAST_ON_DIVER * 100.0),
        Breed::Boiler => format!(
            "放射状の火球、溶岩の飛沫、鋲の3連を順に使い、うなったあとに突進する。耐久が半分を切ると攻撃が速くなり、手下も灯籠蛾から熔ナメクジに変わる。触れている水1マスごとに{}、冷媒ならその2倍のダメージ。天井の貯水槽を壊して浴びせよう。凍結弾の直撃は{}倍。",
            per_sec(QUENCH_BOILER), num(FROST_ON_HOT)
        ),
    };
    Page { name: i.name, icon: ' ', color: [255, 150, 120], sprite: i.sprite, stats, notes: vec![more] }
}
// ANCHOR_END: foes

// ANCHOR: things
fn thing_page(i: usize) -> Page {
    let (icon, color, stats, notes): (char, Rgb, Vec<(&str, String)>, Vec<String>) = match i {
        0 => ('/', [200, 210, 226], vec![
            ("持てる数", format!("{RACK}本")),
            ("値段", format!("燐砂 {}〜{} (整備室)", level::nozzle_price(0), level::nozzle_price(level::DEPTHS - 1))),
            ("場所", "廃墟の部屋、整備室".into()),
        ], vec![
            "カートリッジを詰めて撃つ武器の本体。左の枠から順に作動し、最後まで進むと装填に入る。深い層のものほど枠、圧力、回復が良くなりやすい。".into(),
            "間隔: 1回撃つごとの待ち時間。弾の発射間隔が足される。".into(),
            "装填: 最後の枠まで撃ったあとの待ち時間。".into(),
            "圧力: 弾を撃つための力。足りない弾は飛ばされる。".into(),
            "回復: 1秒ごとに戻る圧力。持ち替えている間も回復する。".into(),
        ]),
        1 => ('=', [214, 150, 86], vec![
            ("燐砂", format!("{}〜{}", CHEST_GLIM.0, CHEST_GLIM.1)),
            ("弾", "2個".into()),
            ("場所", "廃墟の部屋".into()),
        ], vec!["開けると燐砂が飛び散り、カートリッジが2つ出る。今の層より1つ深い層のものが混ざることもある。".into()]),
        2 => ('+', [255, 110, 120], vec![
            ("最大耐久", format!("+{}", num(CORE_BOOST.0))),
            ("回復", num(CORE_BOOST.1)),
            ("場所", "廃墟の部屋 (各層に1つ)".into()),
        ], vec!["最大耐久の上昇は潜航が終わるまで続く。危なくなるまで取らずに残し、回復に使う手もある。".into()]),
        3 => ('H', [110, 245, 160], vec![("回復", "全回復".into()), ("値段", "無料 (1回だけ)".into()), ("場所", "整備室".into())],
            vec!["整備室に着くたびに1回使える。部屋の水槽の翠液でも回復でき、タンクに吸って持ち出せる。".into()]),
        4 => ('v', [130, 230, 240], vec![("場所", "各層の底、整備室".into())],
            vec!["次の場所へ降りる。前の場所には戻れないので、降りる前に燐砂と部屋を見て回ろう。".into()]),
        5 => ('*', [255, 170, 80], vec![("得点", format!("+{FLAME_SCORE}")), ("場所", "最深部".into())],
            vec!["大釜を倒すと現れる、工場の火種。回収すれば任務完了。".into()]),
        _ => ('u', [90, 150, 255], vec![("容量", format!("{TANK_CAP}マス")), ("初期", "水 250マス".into())], vec![
            "最初から持っている装備。[F]で照準先の液体を吸い、右クリックか[K]で噴射する。圧力は使わない。".into(),
            "入るのは1種類だけ。別の液体を吸うには、先に使い切る。".into(),
            "水は消火と熱い敵に、油は着火に、酸は壁や敵に、翠液は回復用の持ち歩きに向く。".into(),
        ]),
    };
    Page { name: THINGS[i], icon, color, sprite: &[], stats, notes }
}
// ANCHOR_END: things

// ANCHOR: refits
fn refit_page(r: Refit) -> Page {
    let (name, desc) = r.text();
    let more = match r {
        Refit::Armor => "修理も兼ねるので、耐久が減っているときほど得になる。".into(),
        Refit::FireSuit => format!("溶岩に触れたときのダメージが{}から{}に下がる。", per_sec(LAVA_HARM), num(LAVA_IN_SUIT * 60.0)),
        Refit::FuelTank => "燃料が100から200になる。着地したときの回復の速さは変わらない。".into(),
        Refit::BlastPlate => format!("受ける爆発ダメージが{:.0}%から{:.0}%に下がる。榴弾や爆裂化を近くで使いやすくなる。", BLAST_ON_DIVER * 100.0, BLAST_ON_PLATE * 100.0),
        Refit::AcidCoat => "液体に触れたときだけでなく、池に浸かっても平気になる。胞子が当たったときの毒は防げない。".into(),
        Refit::Salvage => format!("1体につき{}。弱い敵でも同じだけ回復する。", num(SALVAGE_HEAL)),
        Refit::Magnet => "届く距離が2マスから14マスに広がる。壁の中の燐砂も拾える。".into(),
        Refit::Furnace => "手に持っていないノズルにも効く。圧力の重い弾ほど役に立つ。".into(),
        Refit::Servo => "地上でも空中でも効く。".into(),
        Refit::Spare => "最大耐久の半分で復帰し、2.5秒間は敵の弾と接触を受けない。使うとなくなる。".into(),
        Refit::Lamp => "暗い層で敵や燐砂を早く見つけられる。".into(),
        Refit::Insulator => "自分の雷撃で感電しなくなる。凍えの時間は、冷媒で1/4、凍てつく弾で約1/4になる。".into(),
    };
    Page {
        name, icon: '&', color: [255, 176, 90], sprite: &[],
        stats: vec![("種類", "改造".into()), ("値段", "無料 (3つから1つ)".into()), ("場所", "整備室".into())],
        notes: vec![format!("{desc}。"), more],
    }
}
// ANCHOR_END: refits

// ANCHOR: mats
fn mat_page(m: Mat) -> Page {
    let i = m.info();
    let mut stats = vec![("種類", match i.kind {
        Kind::Solid => "固体",
        Kind::Powder => "粉",
        Kind::Liquid => "液体",
        Kind::Gas => "気体",
        _ => "火",
    }.to_string())];
    match i.kind {
        Kind::Solid if i.hard == 255 => stats.push(("硬さ", "壊せない".into())),
        Kind::Solid => stats.push(("硬さ", i.hard.to_string())),
        Kind::Powder | Kind::Liquid => stats.push(("重さ", format!("{} (水は{})", i.density, Mat::Water.info().density))),
        _ => {}
    }
    stats.push(("燃え方", match i.burn {
        0 => "燃えない",
        1..40 => "ゆっくり燃える",
        40..200 => "燃えやすい",
        _ => "一瞬で燃え広がる",
    }.into()));
    stats.push(("電気", if i.conducts { "通す" } else { "通さない" }.into()));
    match m {
        Mat::Acid => stats.push(("接触", format!("{}〜{}", per_sec(acid_harm(1)), num(acid_harm(ACID_CELLS) * 60.0)))),
        Mat::Lava => stats.push(("接触", format!("{} + 延焼", per_sec(LAVA_HARM)))),
        Mat::Fire => stats.push(("延焼", per_sec(BURN_HARM))),
        Mat::Sludge => stats.push(("毒", per_sec(POISON_HARM))),
        Mat::Verdant => stats.push(("回復", format!("1マスで {}", num(VERDANT_HEAL)))),
        Mat::Powder => stats.push(("爆発", blast_text(POWDER_BLAST))),
        _ => {}
    }
    let note = match m {
        Mat::Air => "",
        Mat::Bedrock => "世界の外枠と、出発点やハッチの足場。どんな方法でも壊せない。",
        Mat::Rock => "一番よくある壁。掘削弾で掘れ、爆発や酸でも崩れる。支えを失うと瓦礫になって落ちる。",
        Mat::Dense => "硬い岩。掘削弾では少しずつしか削れないので、爆発を使うか、よけて掘る。",
        Mat::Ice => "火で溶け、溶岩に触れると水になる。冷媒が水に触れるとできる。",
        Mat::Wood => "坑道の部屋や棚の材料。火がつくと長く燃える。",
        Mat::Metal => "掘削弾では掘れない。爆発の中心近くなら壊せ、酸でゆっくり溶ける。電気を通すので雷撃に注意。",
        Mat::Coal => "火がつきにくいが、一度つくと一番長く燃え続ける。",
        Mat::Moss => "水のそばの岩に少しずつ広がる。火がつくとすぐ燃え尽きる。",
        Mat::Sand => "崩れて積もる。水や油には沈む。砂壁のカートリッジで出せる。",
        Mat::Rubble => "壊れた固体のかけら。掘削弾で簡単にどかせる。",
        Mat::Powder => "火がつくと連鎖して爆発する。木箱のように積まれていたら、離れて火花弾を1発。",
        Mat::Glim => "お金になる黄色い砂。触れると1粒で燐砂1になる。掘っても酸をかけても失われない。",
        Mat::Water => "火と延焼を消し、溶岩を岩に変える。浴びると1.5秒濡れ、その間は燃えないが、雷撃に弱くなる。",
        Mat::Oil => "水に浮く。火がつくと水面でも燃え広がる。",
        Mat::Acid => "基岩、燐砂、溶岩、翠液のほかは、ほとんどの物を溶かして減っていく。水に触れると薄まって水になる。触れる量が多いほど痛い。",
        Mat::Lava => "まわりの燃える物に火をつける。水、冷媒、毒泥に触れると岩に固まる。",
        Mat::Coolant => "水を凍らせ、溶岩を固め、火を消す。触れると約1秒、動きが半分になる。大釜には水の2倍効く。",
        Mat::Sludge => "触れると毒を受け、離れても約1秒続く。泥ガニ、噴き茸、岩食いには効かない。",
        Mat::Verdant => "浸かると吸収して耐久が戻り、毒も消える。各層に2か所ほどあり、タンクで持ち運べる。",
        Mat::Steam => "上へ昇り、冷えると半分ほどが水に戻る。触れても害はない。",
        Mat::Gas => "天井にたまる。火花1つで一気に燃え上がるので、火を使う前に確かめる。",
        Mat::Smoke => "燃えたり溶けたりした跡に出る。しばらくすると消える。害はない。",
        Mat::Fire => "まわりの燃える物に移っていく。燃え移った体は水に触れると消える。",
    };
    Page { name: i.name, icon: '#', color: i.color.map(|v| v.max(70)), sprite: &[], stats, notes: vec![note.into()] }
}
// ANCHOR_END: mats

// ANCHOR: layout
/// Splits text into lines of at most `width` columns.
fn wrap(s: &str, width: i32) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut x = 0;
    for c in s.chars() {
        let w = i32::from(char_width(c));
        // Closing punctuation hangs over the margin rather than starting a line.
        if x + w > width - 2 && !"、。)」%".contains(c) {
            lines.push(String::new());
            x = 0;
        }
        lines.last_mut().unwrap().push(c);
        x += w;
    }
    lines
}

fn draw_sprite(f: &mut Frame, x0: i32, y0: i32, sprite: &[&str]) {
    let at = |x: usize, y: usize| sprite.get(y).and_then(|r| palette(r.as_bytes()[x] as char)).unwrap_or(PANEL);
    let color = |c: Rgb| Color::rgb(c[0], c[1], c[2]);
    for y in (0..sprite.len()).step_by(2) {
        for x in 0..sprite[0].len() {
            let cell = Cell { glyph: Some('▀'), foreground: color(at(x, y)), background: color(at(x, y + 1)) };
            f.set(Vec2i::new(x0 + x as i32, y0 + y as i32 / 2), cell);
        }
    }
}

/// Draws a page and returns the row below it.
fn draw_page(f: &mut Frame, p: &Page, x: i32, y: i32, width: i32) -> i32 {
    let head = if p.icon == ' ' { p.name.to_string() } else { format!("{} {}", p.icon, p.name) };
    text(f, x, y, &head, p.color, None);
    let mut y = y + 2;
    // The picture stands to the right of the numbers.
    if let Some(row) = p.sprite.first() {
        draw_sprite(f, x + width - row.len() as i32, y - 1, p.sprite);
    }
    let floor = y - 1 + (p.sprite.len() as i32 + 1) / 2;
    for (k, v) in &p.stats {
        text(f, x, y, k, BLUE, None);
        text(f, x + 11, y, v, PALE, None);
        y += 1;
    }
    y = y.max(floor) + 1;
    for n in &p.notes {
        for line in wrap(n, width) {
            text(f, x, y, &line, PALE, None);
            y += 1;
        }
    }
    y
}
// ANCHOR_END: layout

// ANCHOR: draw
pub fn draw(f: &mut Frame, c: &Codex, cols: i32, rows: i32) {
    fill(f, 0, 0, cols, rows, PANEL);
    for i in 0..TABS.len() {
        let (fg, bg) = if i == c.tab { ([20, 18, 14], GOLD) } else { (DIM, [30, 33, 44]) };
        text(f, tab_x(i), 0, &tab_label(i), fg, Some(bg));
    }
    let first = c.first(rows);
    for (y, i) in (first..count(c.tab)).take(list_h(rows).max(0) as usize).enumerate() {
        let p = page(c.tab, i);
        let on = i == c.rows[c.tab];
        let y = TOP + y as i32;
        if on {
            fill(f, 0, y, LIST_W, 1, [62, 54, 34]);
        }
        text(f, 1, y, &p.icon.to_string(), p.color, None);
        text(f, 3, y, p.name, if on { GOLD } else { PALE }, None);
    }
    // More entries above or below.
    if first > 0 {
        text(f, LIST_W, TOP, "^", DIM, None);
    }
    if first + (list_h(rows).max(0) as usize) < count(c.tab) {
        text(f, LIST_W, rows - 2, "v", DIM, None);
    }
    draw_page(f, &page(c.tab, c.rows[c.tab]), PAGE_X, TOP, (cols - PAGE_X - 1).min(72));
    text(f, 1, rows - 1, "[W/S] 選ぶ  [A/D] 分類  [B] 閉じる  1マス=横1文字、縦は半文字", DIM, None);
}
// ANCHOR_END: draw

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_fits_the_smallest_window() {
        let (cols, rows) = (76, 22);
        for tab in 0..TABS.len() {
            for i in 0..count(tab) {
                let p = page(tab, i);
                let mut f = Frame::new(Size::new(cols as u16, rows as u16));
                let width = cols - PAGE_X - 1;
                let end = draw_page(&mut f, &p, PAGE_X, TOP, width);
                assert!(end < rows, "{} needs {end} rows", p.name);
                assert!(text_width(p.name) + 3 <= LIST_W, "{}", p.name);
                // Numbers must neither leave the window nor touch the picture.
                let art = p.sprite.first().map_or(0, |r| r.len() as i32 + 1);
                for (n, (k, v)) in p.stats.iter().enumerate() {
                    let beside = (n as i32) < p.sprite.len() as i32 / 2;
                    let room = width - 11 - if beside { art } else { 0 };
                    assert!(text_width(k) <= 10 && text_width(v) <= room, "{}: {k} {v}", p.name);
                }
            }
        }
    }

    #[test]
    fn lists_scroll_and_react_to_clicks() {
        let mut c = Codex::default();
        c.scroll(-1);
        assert_eq!(c.rows[0], Cart::ALL.len() - 1);
        let first = c.first(24);
        c.click(Vec2i::new(5, TOP), 24);
        assert_eq!(c.rows[0], first);
        c.click(Vec2i::new(tab_x(3) + 1, 0), 24);
        assert_eq!(c.tab, 3);
        c.click(Vec2i::new(5, TOP + 1), 24);
        assert_eq!(c.rows[3], 1);
        c.turn(1);
        assert_eq!(c.tab, 0);
        c.show(Cart::Arc);
        assert_eq!(page(c.tab, c.rows[0]).name, Cart::Arc.info().name);
    }
}
// ANCHOR_END: tests
