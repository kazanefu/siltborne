//! Materials: every pixel of the world is one of these.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Mat {
    Air,
    Bedrock,
    Rock,
    Dense,
    Ice,
    Wood,
    Metal,
    Coal,
    Moss,
    Sand,
    Rubble,
    Powder,
    Glim,
    Water,
    Oil,
    Acid,
    Lava,
    Coolant,
    Sludge,
    Verdant,
    Steam,
    Gas,
    Smoke,
    Fire,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Empty,
    Solid,
    Powder,
    Liquid,
    Gas,
    Fire,
}

pub struct Info {
    pub name: &'static str,
    pub kind: Kind,
    /// Heavier liquids and powders sink through lighter ones.
    pub density: u8,
    pub color: [u8; 3],
    /// Random brightness variation per cell.
    pub vary: u8,
    /// Chance per step (in 1/256) to catch fire from a burning neighbour.
    pub burn: u8,
    /// How long the cell burns once ignited.
    pub fuel: u8,
    /// Resistance against digging and blasts. 255 cannot be destroyed.
    pub hard: u8,
    pub glow: f32,
    pub conducts: bool,
}

const fn m(name: &'static str, kind: Kind, density: u8, color: [u8; 3], vary: u8) -> Info {
    Info { name, kind, density, color, vary, burn: 0, fuel: 0, hard: 1, glow: 0.0, conducts: false }
}

static TABLE: [Info; 24] = [
    m("空気", Kind::Empty, 0, [14, 15, 22], 0),
    Info { hard: 255, ..m("基岩", Kind::Solid, 255, [52, 50, 60], 14) },
    Info { hard: 20, ..m("岩", Kind::Solid, 255, [112, 84, 62], 26) },
    Info { hard: 60, ..m("緻密岩", Kind::Solid, 255, [74, 72, 86], 18) },
    Info { hard: 14, ..m("氷", Kind::Solid, 255, [150, 206, 232], 24) },
    Info { hard: 12, burn: 9, fuel: 150, ..m("木材", Kind::Solid, 255, [134, 92, 48], 26) },
    Info { hard: 90, conducts: true, ..m("鋼材", Kind::Solid, 255, [122, 132, 142], 12) },
    Info { hard: 12, burn: 5, fuel: 230, ..m("石炭", Kind::Solid, 255, [38, 36, 42], 14) },
    Info { hard: 4, burn: 40, fuel: 45, ..m("苔", Kind::Solid, 255, [70, 132, 66], 34) },
    m("砂", Kind::Powder, 180, [206, 176, 104], 28),
    m("瓦礫", Kind::Powder, 190, [104, 92, 84], 30),
    Info { burn: 200, fuel: 14, ..m("爆薬", Kind::Powder, 170, [92, 62, 88], 26) },
    Info { glow: 0.28, ..m("燐砂", Kind::Powder, 230, [255, 206, 66], 40) },
    Info { conducts: true, ..m("水", Kind::Liquid, 100, [44, 104, 204], 12) },
    Info { burn: 90, fuel: 60, ..m("油", Kind::Liquid, 80, [92, 66, 36], 10) },
    Info { glow: 0.3, conducts: true, ..m("酸", Kind::Liquid, 110, [168, 236, 40], 22) },
    Info { glow: 0.95, ..m("溶岩", Kind::Liquid, 160, [250, 104, 24], 44) },
    Info { glow: 0.15, ..m("冷媒", Kind::Liquid, 105, [146, 238, 246], 18) },
    Info { conducts: true, ..m("毒泥", Kind::Liquid, 120, [128, 70, 140], 18) },
    Info { glow: 0.45, ..m("翠液", Kind::Liquid, 95, [72, 246, 160], 26) },
    m("蒸気", Kind::Gas, 2, [168, 180, 196], 16),
    Info { burn: 255, fuel: 12, ..m("可燃ガス", Kind::Gas, 1, [122, 142, 70], 14) },
    m("煙", Kind::Gas, 3, [62, 60, 66], 14),
    Info { glow: 0.85, ..m("炎", Kind::Fire, 0, [255, 150, 40], 60) },
];

impl Mat {
    #[inline]
    pub fn info(self) -> &'static Info {
        &TABLE[self as usize]
    }
    #[inline]
    pub fn kind(self) -> Kind {
        self.info().kind
    }
    /// Whether creatures and projectiles collide with it.
    #[inline]
    pub fn blocks(self) -> bool {
        matches!(self.kind(), Kind::Solid | Kind::Powder)
    }
    #[inline]
    pub fn is_open(self) -> bool {
        matches!(self.kind(), Kind::Empty | Kind::Gas | Kind::Fire)
    }
}
