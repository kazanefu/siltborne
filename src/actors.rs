//! Components and shared data for everything that lives in the grid.

use crate::{
    grid::Grid,
    gun::{Cart, Nozzle, Shot},
    mat::Mat,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breed {
    Diver,
    Crab,
    Moth,
    Stalk,
    Jelly,
    Drone,
    Wisp,
    Slug,
    Borer,
    Keg,
    Boiler,
}

pub struct BreedInfo {
    pub name: &'static str,
    pub hp: f32,
    pub w: i32,
    pub h: i32,
    pub touch: f32,
    pub speed: f32,
    pub flies: bool,
    pub blood: Mat,
    pub score: u32,
    pub sprite: &'static [&'static str],
}

impl Breed {
    pub fn info(self) -> &'static BreedInfo {
        match self {
            Breed::Diver => &BreedInfo { name: "潜工", hp: 100.0, w: 5, h: 7, touch: 0.0, speed: 0.95, flies: false, blood: Mat::Air, score: 0,
                sprite: &[".bbb.", "bbCCb", "bbCCb", ".nnn.", "bnbnb", ".n.n.", ".k.k."] },
            Breed::Crab => &BreedInfo { name: "泥ガニ", hp: 26.0, w: 7, h: 4, touch: 9.0, speed: 0.55, flies: false, blood: Mat::Sludge, score: 10,
                sprite: &["r.y.y.r", "rrrrrrr", ".rRRRr.", "r.r.r.r"] },
            Breed::Moth => &BreedInfo { name: "灯籠蛾", hp: 12.0, w: 5, h: 4, touch: 4.0, speed: 0.6, flies: true, blood: Mat::Fire, score: 12,
                sprite: &["p...p", "ppYpp", ".pYp.", "..Y.."] },
            Breed::Stalk => &BreedInfo { name: "噴き茸", hp: 24.0, w: 5, h: 7, touch: 5.0, speed: 0.0, flies: false, blood: Mat::Sludge, score: 14,
                sprite: &[".mmm.", "mMmMm", "mmmmm", "..w..", "..w..", "..w..", ".www."] },
            Breed::Jelly => &BreedInfo { name: "酸クラゲ", hp: 30.0, w: 7, h: 6, touch: 7.0, speed: 0.32, flies: true, blood: Mat::Acid, score: 18,
                sprite: &[".ggggg.", "gGgGgGg", "ggggggg", "g.g.g.g", ".g.g.g.", "g...g.."] },
            Breed::Drone => &BreedInfo { name: "鋲打ち機", hp: 28.0, w: 7, h: 4, touch: 6.0, speed: 0.6, flies: true, blood: Mat::Oil, score: 18,
                sprite: &["kk.k.kk", ".sssss.", "ssRssss", ".s...s."] },
            Breed::Wisp => &BreedInfo { name: "霜だま", hp: 24.0, w: 5, h: 5, touch: 7.0, speed: 0.5, flies: true, blood: Mat::Coolant, score: 20,
                sprite: &[".ccc.", "cCCCc", "cCkCc", "cCCCc", ".ccc."] },
            Breed::Slug => &BreedInfo { name: "熔ナメクジ", hp: 48.0, w: 9, h: 4, touch: 12.0, speed: 0.3, flies: false, blood: Mat::Lava, score: 24,
                sprite: &["......o.o", "..kkkkooo", ".koOkOkoo", "ooooooooo"] },
            Breed::Borer => &BreedInfo { name: "岩食い", hp: 42.0, w: 5, h: 5, touch: 11.0, speed: 0.55, flies: true, blood: Mat::Sludge, score: 24,
                sprite: &["s.w.s", ".wnw.", "wnRnw", ".wnw.", "s.w.s"] },
            Breed::Keg => &BreedInfo { name: "樽背負い", hp: 14.0, w: 6, h: 5, touch: 0.0, speed: 0.85, flies: false, blood: Mat::Powder, score: 16,
                sprite: &[".nnnn.", "nRnnRn", "nnnnnn", ".rrrr.", "r.r..r"] },
            Breed::Boiler => &BreedInfo { name: "炉心の主「大釜」", hp: 1100.0, w: 23, h: 17, touch: 18.0, speed: 0.35, flies: true, blood: Mat::Oil, score: 1000,
                sprite: &[
                    ".....kkk.......kkk.....",
                    ".....sks.......sks.....",
                    "....sssssssssssssss....",
                    "..sssssssssssssssssss..",
                    ".ssskkkkkssssskkkkksss.",
                    ".sskYYYYkkssskkYYYYkss.",
                    "sssskYYYYkssskYYYYkssss",
                    "ssssskkkkkssskkkkksssss",
                    "bbbbbbbbbbbbbbbbbbbbbbb",
                    "sssskkkkkkkkkkkkkkkssss",
                    "ssskOoOoOoOoOoOoOoOksss",
                    "ssskoOoOoOoOoOoOoOoksss",
                    ".ssskkOoOoOoOoOoOkksss.",
                    ".sssssskkkkkkkkkssssss.",
                    "..sssssssssssssssssss..",
                    "....sssssssssssssss....",
                    "......kkk.....kkk......",
                ] },
        }
    }

    pub fn fireproof(self) -> bool {
        matches!(self, Breed::Slug | Breed::Boiler)
    }
}

pub fn palette(c: char) -> Option<[u8; 3]> {
    Some(match c {
        'b' => [206, 158, 72],
        'n' => [138, 92, 50],
        'k' => [44, 42, 50],
        'C' => [170, 250, 255],
        'c' => [110, 180, 230],
        'r' => [196, 74, 58],
        'R' => [255, 60, 60],
        'y' | 'Y' => [255, 226, 110],
        'p' => [150, 110, 160],
        'm' => [168, 76, 150],
        'M' => [240, 190, 230],
        'w' => [218, 208, 184],
        'g' => [104, 176, 44],
        'G' => [206, 255, 110],
        's' => [124, 132, 146],
        'o' => [226, 88, 28],
        'O' => [255, 196, 80],
        'v' => [72, 246, 160],
        _ => return None,
    })
}

/// A living (or at least moving) thing, including the player.
pub struct Creature {
    pub breed: Breed,
    /// Top-left corner in cells.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max: f32,
    pub grounded: bool,
    pub submerged: bool,
    pub face: f32,
    pub burn: i32,
    pub wet: i32,
    pub chill: i32,
    pub poison: i32,
    pub flash: i32,
    pub grace: i32,
    /// Behaviour timers.
    pub t: i32,
    pub phase: i32,
    pub alert: bool,
    pub walk: f32,
}

impl Creature {
    pub fn new(breed: Breed, x: f32, y: f32) -> Self {
        let hp = breed.info().hp;
        Self {
            breed, x, y, vx: 0.0, vy: 0.0, hp, max: hp, grounded: false, submerged: false, face: 1.0,
            burn: 0, wet: 0, chill: 0, poison: 0, flash: 0, grace: 0, t: 0, phase: 0, alert: false, walk: 0.0,
        }
    }
    pub fn size(&self) -> (i32, i32) {
        let i = self.breed.info();
        (i.w, i.h)
    }
    pub fn center(&self) -> (f32, f32) {
        let (w, h) = self.size();
        (self.x + w as f32 / 2.0, self.y + h as f32 / 2.0)
    }
    pub fn contains(&self, x: f32, y: f32, pad: f32) -> bool {
        let (w, h) = self.size();
        x >= self.x - pad && y >= self.y - pad && x < self.x + w as f32 + pad && y < self.y + h as f32 + pad
    }
    pub fn is_player(&self) -> bool {
        self.breed == Breed::Diver
    }

    /// Moves by the current velocity, colliding with solid cells one cell at a time.
    pub fn slide(&mut self, g: &mut Grid) {
        self.unbury(g);
        let (w, h) = self.size();
        let slow = if self.chill > 0 { 0.5 } else { 1.0 };
        let (mut left, dir) = ((self.vx * slow).abs(), self.vx.signum());
        while left > 0.0 {
            let d = left.min(1.0);
            left -= d;
            let nx = self.x + dir * d;
            if g.box_free(nx.floor() as i32, self.y.floor() as i32, w, h) {
                self.x = nx;
                continue;
            }
            let climb = (1..=3).find(|up| {
                g.box_free(nx.floor() as i32, self.y.floor() as i32 - up, w, h)
                    && g.box_free(self.x.floor() as i32, self.y.floor() as i32 - up, w, h)
            });
            match climb {
                Some(up) => {
                    self.x = nx;
                    self.y -= up as f32;
                }
                None => {
                    self.vx = 0.0;
                    break;
                }
            }
        }
        let (mut left, dir) = ((self.vy * slow).abs(), self.vy.signum());
        self.grounded = false;
        while left > 0.0 {
            let d = left.min(1.0);
            left -= d;
            let ny = self.y + dir * d;
            if g.box_free(self.x.floor() as i32, ny.floor() as i32, w, h) {
                self.y = ny;
            } else {
                if dir > 0.0 {
                    self.grounded = true;
                    self.y = self.y.floor();
                }
                self.vy = 0.0;
                break;
            }
        }
    }

    /// Frees a body that matter has fallen onto or frozen around.
    fn unbury(&mut self, g: &mut Grid) {
        let (w, h) = self.size();
        let (x, y) = (self.x.floor() as i32, self.y.floor() as i32);
        if g.box_free(x, y, w, h) {
            return;
        }
        for yy in y..y + h {
            for xx in x..x + w {
                let m = g.get(xx, yy);
                if !m.blocks() || m == Mat::Bedrock {
                    continue;
                }
                g.set(xx, yy, Mat::Air);
                // Push loose matter above the head instead of deleting it.
                if m.kind() == crate::mat::Kind::Powder
                    && let Some(up) = (1..12).map(|i| y - i).find(|u| g.get(xx, *u) == Mat::Air)
                {
                    g.set(xx, up, m);
                }
            }
        }
        // Only bedrock can still overlap: step towards the nearest free spot.
        if !g.box_free(x, y, w, h) {
            'search: for r in 1..24i32 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx.abs().max(dy.abs()) == r && g.box_free(x + dx, y + dy, w, h) {
                            self.x = (x + dx) as f32;
                            self.y = (y + dy) as f32;
                            break 'search;
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum Ammo {
    Player(Shot),
    Spore,
    Rivet,
    Chill,
    Spit,
    Orb,
}

pub struct Proj {
    pub ammo: Ammo,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
    pub age: i32,
    pub dmg: f32,
    pub bounce: i32,
    pub dig: i32,
    pub dead: bool,
    /// Steps before a piercing shot can hurt again.
    pub rest: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refit {
    Armor,
    FireSuit,
    FuelTank,
    BlastPlate,
    AcidCoat,
    Salvage,
    Magnet,
    Furnace,
    Servo,
    Spare,
    Lamp,
    Insulator,
}

impl Refit {
    pub const ALL: [Refit; 12] = [
        Refit::Armor, Refit::FireSuit, Refit::FuelTank, Refit::BlastPlate, Refit::AcidCoat, Refit::Salvage,
        Refit::Magnet, Refit::Furnace, Refit::Servo, Refit::Spare, Refit::Lamp, Refit::Insulator,
    ];
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Refit::Armor => ("増加装甲", "最大耐久 +40、その分を修理"),
            Refit::FireSuit => ("耐火服", "延焼しない。溶岩のダメージ半減"),
            Refit::FuelTank => ("噴射燃料増槽", "ジェットの燃料が約2倍"),
            Refit::BlastPlate => ("防爆板", "爆発ダメージを75%軽減"),
            Refit::AcidCoat => ("耐蝕塗装", "酸と毒泥が効かない"),
            Refit::Salvage => ("部品回収", "敵を倒すたび耐久を3回復"),
            Refit::Magnet => ("燐砂磁石", "周囲の燐砂を吸い寄せる"),
            Refit::Furnace => ("増圧炉", "ノズルの圧力回復 +60%"),
            Refit::Servo => ("高速サーボ", "移動速度 +25%"),
            Refit::Spare => ("予備動力", "一度だけ全壊から復帰する"),
            Refit::Lamp => ("大型探照灯", "照らせる範囲が大きく広がる"),
            Refit::Insulator => ("絶縁体", "放電で傷つかず、凍結も短い"),
        }
    }
}

#[derive(Clone)]
pub enum Loot {
    Cart(Cart),
    Nozzle(Box<Nozzle>),
    Refit(Refit),
    Chest,
    Core,
    Repair,
    Hatch,
    Flame,
}

/// Something the player can interact with by standing next to it.
pub struct Item {
    pub loot: Loot,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub price: u32,
}

/// Visual or material particle. With `mat`, it becomes a cell where it lands.
pub struct Spark {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
    pub age: i32,
    pub color: [u8; 3],
    pub mat: Option<Mat>,
    pub from_player: bool,
}

pub struct Blast {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub dmg: f32,
}
