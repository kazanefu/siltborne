// ANCHOR: enum
//! Materials: every pixel of the world is one of these. The table below is translated
//! into the materials and reactions of `clione_pxphysics`.

use clione::Color;
pub use clione_pxphysics::MaterialKind as Kind;
use clione_pxphysics::{Decay, Flammability, Material, MaterialId, Materials, Reaction};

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
// ANCHOR_END: enum

// ANCHOR: info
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
// ANCHOR_END: info

// ANCHOR: table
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
// ANCHOR_END: table

// ANCHOR: rocks
/// Rock and cave wall colors of each zone.
pub const ROCKS: [[[u8; 3]; 2]; 5] = [
    [[112, 84, 62], [40, 30, 25]],
    [[88, 98, 104], [28, 35, 38]],
    [[92, 124, 164], [25, 37, 58]],
    [[92, 62, 66], [46, 24, 25]],
    [[96, 66, 78], [42, 23, 33]],
];
// ANCHOR_END: rocks

// ANCHOR: substances
/// The engine's identifiers of all materials, including states of fire that the rest
/// of the game does not distinguish.
pub struct Substances {
    ids: [MaterialId; Mat::ALL.len()],
    /// A small flame that goes out quickly.
    pub flame: MaterialId,
    /// What burning explosives sometimes turn into.
    pub primer: MaterialId,
}

impl Substances {
    #[inline]
    pub fn of(&self, m: Mat) -> MaterialId {
        self.ids[m as usize]
    }

    /// Defines everything for a zone, which selects the color of the rock.
    pub fn new(zone: usize) -> (Materials, Self) {
        let mut all = Materials::new();
        // Identifiers follow the order of `Mat`, which `Mat::from_id` relies on.
        let ids = Mat::ALL.map(|m| if m == Mat::Air { MaterialId::EMPTY } else { all.add(m.describe(zone)) });
        let of = |m: Mat| ids[m as usize];
        let fire = |name: &str, steps: (u8, u8), into: MaterialId, chance: f32| Material {
            decay: Some(Decay { min_steps: steps.0, max_steps: steps.1, into, chance }),
            ..Material::fire(name, steps.0, steps.1, rgb(Mat::Fire.info().color))
        };
        let flame = all.add(fire("flame", (8, 14), MaterialId::EMPTY, 0.0));
        let primer = all.add(fire("primer", (2, 2), MaterialId::EMPTY, 0.0));
        let fuse = all.add(fire("fuse", (14, 14), primer, 0.09));
// ANCHOR_END: substances

// ANCHOR: decays
        for m in Mat::ALL {
            let i = m.info();
            if i.burn > 0 {
                all.get_mut(of(m)).unwrap().flammability = Some(Flammability {
                    chance: (f32::from(i.burn) + 1.0) / 256.0,
                    burn_time: i.fuel,
                    fire: if m == Mat::Powder { fuse } else { of(Mat::Fire) },
                });
            }
        }
        let decays = |min_steps, max_steps, into: Mat, chance| Some(Decay { min_steps, max_steps, into: of(into), chance });
        all.get_mut(of(Mat::Steam)).unwrap().decay = decays(160, 250, Mat::Water, 0.6);
        all.get_mut(of(Mat::Smoke)).unwrap().decay = decays(60, 140, Mat::Air, 1.0);
        all.get_mut(of(Mat::Fire)).unwrap().decay = decays(24, 48, Mat::Smoke, 0.3);
        let lava = all.get_mut(of(Mat::Lava)).unwrap();
        (lava.viscosity, lava.flow_distance, lava.ignites) = (0.55, 4, true);
        all.get_mut(of(Mat::Sludge)).unwrap().flow_distance = 4;
// ANCHOR_END: decays

// ANCHOR: reactions
        let to = |chance: f32, m: Mat| Reaction::new(chance).neighbor_becomes(of(m));
        for wet in [Mat::Water, Mat::Coolant, Mat::Sludge] {
            all.add_reaction(of(Mat::Lava), of(wet), to(1.0, Mat::Steam).self_becomes(of(Mat::Rock), 1.0));
        }
        all.add_reaction(of(Mat::Lava), of(Mat::Ice), to(1.0, Mat::Water));
        all.add_reaction(of(Mat::Coolant), of(Mat::Water), to(1.0, Mat::Ice).self_becomes(of(Mat::Ice), 0.3));
        for f in [of(Mat::Fire), flame, fuse, primer] {
            all.add_reaction(f, of(Mat::Ice), to(0.06, Mat::Water));
            all.add_reaction(of(Mat::Water), f, to(1.0, Mat::Steam).self_becomes(of(Mat::Steam), 0.25));
            all.add_reaction(of(Mat::Coolant), f, to(1.0, Mat::Steam));
        }
        for m in Mat::ALL {
            let edible = matches!(m.kind(), Kind::Solid | Kind::Powder | Kind::Liquid)
                && !matches!(m, Mat::Bedrock | Mat::Acid | Mat::Glim | Mat::Lava | Mat::Verdant);
            let r = match m {
                _ if !edible => continue,
                Mat::Water => Reaction::new(0.03).self_becomes(of(Mat::Water), 1.0),
                Mat::Dense | Mat::Metal => to(0.006, Mat::Air).self_becomes(of(Mat::Smoke), 0.55),
                _ => to(0.03, Mat::Air).self_becomes(of(Mat::Smoke), 0.55),
            };
            all.add_reaction(of(Mat::Acid), of(m), r);
        }
// ANCHOR_END: reactions
// ANCHOR: rubble
        // Broken and unsupported solids become rubble.
        for m in Mat::ALL.into_iter().filter(|m| m.kind() == Kind::Solid && *m != Mat::Bedrock) {
            all.get_mut(of(m)).unwrap().debris = Some(of(Mat::Rubble));
        }
        (all, Self { ids, flame, primer })
    }
}
// ANCHOR_END: rubble

// ANCHOR: mat_impl
fn rgb(c: [u8; 3]) -> Color {
    Color::rgb(c[0], c[1], c[2])
}

impl Mat {
    pub const ALL: [Self; 24] = [
        Self::Air, Self::Bedrock, Self::Rock, Self::Dense, Self::Ice, Self::Wood, Self::Metal, Self::Coal,
        Self::Moss, Self::Sand, Self::Rubble, Self::Powder, Self::Glim, Self::Water, Self::Oil, Self::Acid,
        Self::Lava, Self::Coolant, Self::Sludge, Self::Verdant, Self::Steam, Self::Gas, Self::Smoke, Self::Fire,
    ];

    /// Every material after `Fire` is a kind of fire.
    #[inline]
    pub fn from_id(id: MaterialId) -> Self {
        Self::ALL.get(id.index()).copied().unwrap_or(Self::Fire)
    }

    fn describe(self, zone: usize) -> Material {
        let i = self.info();
        let color = rgb(if self == Self::Rock { ROCKS[zone][0] } else { i.color });
        let base = match i.kind {
            Kind::Empty | Kind::Solid => Material::solid(i.name, i.hard, color),
            Kind::Powder => Material::powder(i.name, i.density, color),
            Kind::Liquid => Material::liquid(i.name, i.density, color),
            Kind::Gas => Material::gas(i.name, i.density, color),
            Kind::Fire => Material::fire(i.name, 24, 48, color),
        };
        Material { hardness: i.hard, color_variation: i.vary, ..base }
    }
// ANCHOR_END: mat_impl

// ANCHOR: mat_info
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
// ANCHOR_END: mat_info
