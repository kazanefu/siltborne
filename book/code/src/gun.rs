// ANCHOR: types
//! Nozzles and cartridges: the weapon-building system.
//!
//! A nozzle fires the cartridges in its slots from left to right. Modifiers change
//! the next shot of the same trigger pull, links fire several shots at once, and a
//! fuse stores the following shot inside the previous one until it hits.

use crate::{mat::Mat, rng::Rng};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cart {
    Spark,
    Drill,
    Bomb,
    Water,
    Oil,
    Acid,
    Flame,
    Frost,
    Arc,
    Bounce,
    Seeker,
    Magma,
    Warp,
    Sand,
    Twin,
    Triple,
    Force,
    Haste,
    Homing,
    Fuse,
    Burst,
    OilTrail,
    FireTrail,
    Rapid,
    Bore,
    Rubber,
}
// ANCHOR_END: types

// ANCHOR: numbers
/// Radius and damage of the explosions that shots cause.
pub const BOMB_BLAST: (f32, f32) = (12.0, 42.0);
pub const BURST_BLAST: (f32, f32) = (7.0, 16.0);
/// Damage of a discharge to foes, and to the diver who caused it.
pub const ARC_SHOCK: (f32, f32) = (26.0, 12.0);
/// Factors on direct hits: frost and flames on heat-proof foes, lightning on wet ones.
pub const FROST_ON_HOT: f32 = 2.2;
pub const FLAME_ON_HOT: f32 = 0.2;
pub const ARC_ON_WET: f32 = 1.8;
/// Cells of matter that a jet, an acid shell, and a magma shell release.
pub const JET_DROPS: f32 = 4.0;
pub const ACID_DROPS: i32 = 46;
pub const MAGMA_DROPS: i32 = 30;
/// How far homing shots look for a target.
pub const HOMING_RANGE: f32 = 80.0;
/// Effects of modifiers.
pub const FORCE: f32 = 1.6;
pub const HASTE: f32 = 1.6;
pub const RUBBER_BOUNCES: i32 = 3;
pub const BORE_DIG: i32 = 14;

/// How a shot flies and how hard it hits, before modifiers.
pub struct Flight {
    /// Cells per step.
    pub speed: f32,
    /// Steps until it fizzles out.
    pub life: i32,
    pub dmg: f32,
    pub bounce: i32,
    pub gravity: f32,
    /// How much rock it can bite through.
    pub dig: i32,
}
// ANCHOR_END: numbers

// ANCHOR: info
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Shot,
    Mod,
    Link(usize),
    Fuse,
}

pub struct CartInfo {
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: char,
    pub color: [u8; 3],
    pub role: Role,
    pub cost: f32,
    pub delay: i32,
    pub price: u32,
    /// First depth at which it appears.
    pub tier: usize,
}

const fn c(
    name: &'static str, icon: char, color: [u8; 3], role: Role, cost: f32, delay: i32,
    price: u32, tier: usize, desc: &'static str,
) -> CartInfo {
    CartInfo { name, desc, icon, color, role, cost, delay, price, tier }
}
// ANCHOR_END: info

// ANCHOR: table
static CARTS: [CartInfo; 26] = [
    c("火花弾", '*', [255, 220, 120], Role::Shot, 4.0, 6, 40, 0, "素直に飛ぶ基本弾。油やガスに引火する"),
    c("掘削弾", 'D', [210, 170, 120], Role::Shot, 5.0, 4, 60, 0, "短射程。岩を大きく削って進む"),
    c("榴弾", 'O', [255, 130, 70], Role::Shot, 26.0, 26, 90, 0, "放物線を描き、着弾で爆発する"),
    c("放水", 'w', [80, 150, 255], Role::Shot, 3.0, 2, 50, 0, "水を噴射。消火、冷却、導電に"),
    c("放油", 'o', [170, 120, 60], Role::Shot, 3.0, 2, 50, 0, "油を噴射。火種と組み合わせよう"),
    c("酸弾", 'a', [170, 240, 50], Role::Shot, 14.0, 14, 110, 1, "破裂して酸をまき散らす。岩も溶ける"),
    c("火炎", 'f', [255, 150, 40], Role::Shot, 3.0, 2, 80, 0, "短射程の火炎放射"),
    c("凍結弾", 'F', [160, 235, 255], Role::Shot, 9.0, 10, 100, 1, "敵を鈍らせ、水を凍らせ溶岩を固める"),
    c("雷撃", 'z', [190, 190, 255], Role::Shot, 16.0, 14, 140, 1, "着弾点につながる水や鋼材へ放電する"),
    c("反射弾", '%', [150, 255, 160], Role::Shot, 5.0, 7, 70, 0, "壁で何度も跳ね返る"),
    c("追尾虫", '@', [255, 140, 220], Role::Shot, 9.0, 11, 120, 1, "敵を探して曲がる生体弾"),
    c("溶岩弾", 'L', [255, 100, 30], Role::Shot, 22.0, 22, 160, 2, "着弾点に溶岩を残す。足元注意"),
    c("転移弾", 'T', [220, 110, 255], Role::Shot, 24.0, 16, 170, 1, "着弾点へ自分が移動する"),
    c("砂壁", 's', [220, 190, 120], Role::Shot, 6.0, 3, 40, 0, "砂を噴射。足場や埋め立てに"),
    c("二連結", '2', [240, 240, 240], Role::Link(2), 2.0, 2, 110, 0, "続く2発を同時に撃つ"),
    c("三連結", '3', [240, 240, 240], Role::Link(3), 5.0, 5, 190, 2, "続く3発を同時に撃つ"),
    c("増圧", '+', [255, 110, 110], Role::Mod, 5.0, 3, 90, 0, "次の弾の威力 +60%"),
    c("加速", '>', [140, 220, 255], Role::Mod, 1.0, 0, 50, 0, "次の弾の速度 +60%、射程も伸びる"),
    c("誘導", '?', [255, 160, 220], Role::Mod, 5.0, 2, 130, 1, "次の弾が敵へ曲がる"),
    c("信管", '!', [255, 200, 90], Role::Fuse, 4.0, 2, 150, 1, "次の弾が、その次の弾を抱えて着弾時に放つ"),
    c("爆裂化", 'X', [255, 120, 50], Role::Mod, 14.0, 10, 170, 1, "次の弾が着弾で小爆発する"),
    c("油の尾", '~', [160, 110, 60], Role::Mod, 3.0, 1, 70, 0, "次の弾が軌跡に油を残す"),
    c("火の尾", '^', [255, 140, 50], Role::Mod, 5.0, 1, 100, 1, "次の弾が軌跡に火を残す"),
    c("速射", '-', [200, 255, 200], Role::Mod, 0.0, -5, 120, 0, "次の弾の発射間隔を縮める"),
    c("穿孔", '=', [210, 180, 140], Role::Mod, 6.0, 3, 140, 1, "次の弾が岩を掘り、敵を貫く"),
    c("ゴム被覆", 'b', [150, 255, 170], Role::Mod, 1.0, 0, 60, 0, "次の弾が3回跳ねる"),
];
// ANCHOR_END: table

// ANCHOR: cart
impl Cart {
    pub const ALL: [Cart; 26] = [
        Cart::Spark, Cart::Drill, Cart::Bomb, Cart::Water, Cart::Oil, Cart::Acid, Cart::Flame,
        Cart::Frost, Cart::Arc, Cart::Bounce, Cart::Seeker, Cart::Magma, Cart::Warp, Cart::Sand,
        Cart::Twin, Cart::Triple, Cart::Force, Cart::Haste, Cart::Homing, Cart::Fuse, Cart::Burst,
        Cart::OilTrail, Cart::FireTrail, Cart::Rapid, Cart::Bore, Cart::Rubber,
    ];
    pub fn info(self) -> &'static CartInfo {
        &CARTS[self as usize]
    }
    pub fn random(rng: &mut Rng, depth: usize) -> Cart {
        loop {
            let c = rng.pick(&Self::ALL);
            if c.info().tier <= depth {
                return c;
            }
        }
    }
    pub fn flight(self) -> Flight {
        let f = |speed, life, dmg| Flight { speed, life, dmg, bounce: 0, gravity: 0.0, dig: 0 };
        match self {
            Cart::Drill => Flight { dig: 16, ..f(2.6, 9, 3.0) },
            Cart::Bomb => Flight { gravity: 0.035, ..f(1.7, 200, 14.0) },
            Cart::Acid => Flight { gravity: 0.035, ..f(1.8, 160, 8.0) },
            Cart::Flame => f(1.9, 20, 2.2),
            Cart::Frost => f(2.4, 90, 7.0),
            Cart::Arc => f(4.0, 40, 14.0),
            Cart::Bounce => Flight { bounce: 6, gravity: 0.012, ..f(2.2, 170, 7.0) },
            Cart::Seeker => f(1.4, 170, 9.0),
            Cart::Magma => Flight { gravity: 0.035, ..f(1.5, 200, 14.0) },
            Cart::Warp => f(3.0, 60, 2.0),
            _ => f(2.8, 75, 7.0),
        }
    }
    /// The liquid or powder that jet cartridges spray directly.
    pub fn jet(self) -> Option<Mat> {
        match self {
            Cart::Water => Some(Mat::Water),
            Cart::Oil => Some(Mat::Oil),
            Cart::Sand => Some(Mat::Sand),
            _ => None,
        }
    }
}
// ANCHOR_END: cart

// ANCHOR: shot
#[derive(Clone, Debug)]
pub struct Mods {
    pub dmg: f32,
    pub speed: f32,
    pub homing: bool,
    pub burst: bool,
    pub bore: bool,
    pub bounce: i32,
    pub trail: Option<Mat>,
}

impl Default for Mods {
    fn default() -> Self {
        Self { dmg: 1.0, speed: 1.0, homing: false, burst: false, bore: false, bounce: 0, trail: None }
    }
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub cart: Cart,
    pub mods: Mods,
    pub payload: Vec<Shot>,
}

#[derive(Clone)]
pub struct Nozzle {
    pub name: String,
    pub slots: Vec<Option<Cart>>,
    /// Steps between trigger pulls and after the last cartridge.
    pub delay: i32,
    pub reload: i32,
    pub pmax: f32,
    pub regen: f32,
    pub spread: f32,
    pub pressure: f32,
    pub cooldown: i32,
    pub next: usize,
}

pub enum Fired {
    /// Still cooling down, or nothing loaded.
    Nothing,
    /// The pressure is too low for the next cartridge.
    Starved,
    Shots(Vec<Shot>),
}
// ANCHOR_END: shot

// ANCHOR: nozzle
impl Nozzle {
    pub fn new(name: &str, slots: usize, load: &[Cart]) -> Self {
        let mut v: Vec<_> = load.iter().copied().map(Some).collect();
        v.resize(slots.max(load.len()), None);
        Self {
            name: name.into(), slots: v, delay: 6, reload: 22, pmax: 100.0, regen: 0.45,
            spread: 0.04, pressure: 100.0, cooldown: 0, next: 0,
        }
    }

    pub fn random(rng: &mut Rng, depth: usize) -> Self {
        const A: [&str; 8] = ["錆びた", "双子の", "磨かれた", "唸る", "沈んだ", "鉛の", "青銅の", "無銘の"];
        const B: [&str; 6] = ["噴射管", "長筒", "調合銃", "圧搾器", "渦巻筒", "放出器"];
        let name = format!("{}{}", rng.pick(&A), rng.pick(&B));
        let q = depth as f32;
        let slots = (3 + rng.int(0, 3) + depth as i32).min(9) as usize;
        let mut n = Self::new(&name, slots, &[]);
        n.delay = (rng.int(2, 14) - depth as i32).max(1);
        n.reload = (rng.int(12, 46) - 4 * depth as i32).max(6);
        n.pmax = (rng.range(80.0, 170.0) + 45.0 * q).round();
        n.regen = rng.range(0.35, 0.8) + 0.18 * q;
        n.spread = rng.range(0.0, 0.14);
        n.pressure = n.pmax;
        let shots: Vec<Cart> = Cart::ALL.into_iter()
            .filter(|c| c.info().role == Role::Shot && c.info().tier <= depth && *c != Cart::Warp)
            .collect();
        let main = rng.pick(&shots);
        let count = rng.int(1, slots as i32) as usize;
        let mut i = 0;
        if rng.chance(0.55) && slots > 2 {
            let m = Cart::random(rng, depth);
            if m.info().role != Role::Shot {
                n.slots[0] = Some(m);
                i = 1;
            }
        }
        for s in n.slots.iter_mut().skip(i).take(count) {
            *s = Some(if rng.chance(0.8) { main } else { rng.pick(&shots) });
        }
        n
    }
// ANCHOR_END: nozzle

// ANCHOR: fire
    pub fn tick(&mut self, boost: f32) {
        self.cooldown = (self.cooldown - 1).max(0);
        self.pressure = (self.pressure + self.regen * boost).min(self.pmax);
    }

    /// Call after editing the slots.
    pub fn reset(&mut self) {
        self.next = 0;
        self.cooldown = self.cooldown.max(self.reload / 2);
    }

    pub fn fire(&mut self) -> Fired {
        if self.cooldown > 0 || self.slots.iter().all(Option::is_none) {
            return Fired::Nothing;
        }
        let mut out = Vec::new();
        let mut delay = self.delay;
        let mut starved = false;
        self.draw(1, Mods::default(), &mut out, &mut delay, &mut starved);
        self.cooldown = delay.max(1);
        if self.slots[self.next.min(self.slots.len())..].iter().all(Option::is_none) {
            self.next = 0;
            self.cooldown = self.cooldown.max(self.reload);
        }
        if out.is_empty() {
            if starved { Fired::Starved } else { Fired::Nothing }
        } else {
            Fired::Shots(out)
        }
    }
// ANCHOR_END: fire

// ANCHOR: draw
    fn draw(&mut self, mut need: usize, mut mods: Mods, out: &mut Vec<Shot>, delay: &mut i32, starved: &mut bool) {
        let mut fuse = false;
        while need > 0 && self.next < self.slots.len() {
            let slot = self.slots[self.next];
            self.next += 1;
            let Some(cart) = slot else { continue };
            let info = cart.info();
            if self.pressure < info.cost {
                *starved = true;
                continue;
            }
            self.pressure -= info.cost;
            *delay += info.delay;
            match info.role {
                Role::Link(n) => need += n - 1,
                Role::Fuse => fuse = true,
                Role::Mod => match cart {
                    Cart::Force => mods.dmg *= FORCE,
                    Cart::Haste => mods.speed *= HASTE,
                    Cart::Homing => mods.homing = true,
                    Cart::Burst => mods.burst = true,
                    Cart::Bore => mods.bore = true,
                    Cart::Rubber => mods.bounce += RUBBER_BOUNCES,
                    Cart::OilTrail => mods.trail = Some(Mat::Oil),
                    Cart::FireTrail => mods.trail = Some(Mat::Fire),
                    _ => {}
                },
                Role::Shot => {
                    let mut shot = Shot { cart, mods: mods.clone(), payload: Vec::new() };
                    if std::mem::take(&mut fuse) {
                        self.draw(1, Mods::default(), &mut shot.payload, delay, starved);
                    }
                    out.push(shot);
                    need -= 1;
                }
            }
        }
    }
}
// ANCHOR_END: draw

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    fn shots(n: &mut Nozzle) -> Vec<Shot> {
        n.cooldown = 0;
        match n.fire() {
            Fired::Shots(s) => s,
            _ => vec![],
        }
    }

    #[test]
    fn cartridges_run_left_to_right_and_reload() {
        let mut n = Nozzle::new("t", 4, &[Cart::Spark, Cart::Bounce]);
        assert_eq!(shots(&mut n)[0].cart, Cart::Spark);
        assert_eq!(shots(&mut n)[0].cart, Cart::Bounce);
        assert!(n.cooldown >= n.reload);
        assert_eq!(shots(&mut n)[0].cart, Cart::Spark);
    }

    #[test]
    fn links_modifiers_and_fuses_combine() {
        let mut n = Nozzle::new("t", 6, &[Cart::Twin, Cart::Force, Cart::Fuse, Cart::Spark, Cart::Bomb, Cart::Spark]);
        let s = shots(&mut n);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].payload[0].cart, Cart::Bomb);
        assert!(s[0].mods.dmg > 1.5 && s[1].mods.dmg > 1.5);
        assert!((s[0].payload[0].mods.dmg - 1.0).abs() < 0.01);
    }

    #[test]
    fn empty_pressure_starves() {
        let mut n = Nozzle::new("t", 1, &[Cart::Bomb]);
        n.pressure = 1.0;
        assert!(matches!(n.fire(), Fired::Starved));
    }

    #[test]
    fn table_matches_enum() {
        for (i, c) in Cart::ALL.iter().enumerate() {
            assert_eq!(*c as usize, i);
        }
        let mut r = Rng::new(3);
        for d in 0..4 {
            for _ in 0..200 {
                assert!(Nozzle::random(&mut r, d).slots.iter().any(Option::is_some));
            }
        }
    }
}
// ANCHOR_END: tests
