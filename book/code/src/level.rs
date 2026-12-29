// ANCHOR: place
//! Procedural generation of the depths, the workshops between them, and the arena.

use crate::{
    actors::{Breed, Item, Loot, Refit},
    grid::Grid,
    gun::{Cart, Nozzle},
    mat::{Kind, Mat},
    rng::Rng,
};

pub const DEPTHS: usize = 4;
/// What lives at each depth. Repeated entries are more common.
pub const FOES: [&[Breed]; DEPTHS] = [
    &[Breed::Crab, Breed::Crab, Breed::Moth, Breed::Stalk],
    &[Breed::Crab, Breed::Moth, Breed::Drone, Breed::Keg, Breed::Drone],
    &[Breed::Wisp, Breed::Jelly, Breed::Borer, Breed::Wisp, Breed::Crab],
    &[Breed::Slug, Breed::Drone, Breed::Keg, Breed::Borer, Breed::Slug, Breed::Jelly],
];
pub const ZONE_NAMES: [&str; 5] = ["沈泥坑道", "油槽街区", "霜晶洞", "熔鉱底", "炉心"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Depth(usize),
    /// The workshop reached after the given depth.
    Workshop(usize),
    Arena,
}

impl Place {
    pub fn next(self) -> Place {
        match self {
            Place::Depth(d) => Place::Workshop(d),
            Place::Workshop(d) if d + 1 < DEPTHS => Place::Depth(d + 1),
            _ => Place::Arena,
        }
    }
    pub fn name(self) -> String {
        match self {
            Place::Depth(d) => format!("第{}層 {}", d + 1, ZONE_NAMES[d]),
            Place::Workshop(_) => "整備室".into(),
            Place::Arena => format!("最深部 {}", ZONE_NAMES[4]),
        }
    }
    pub fn tier(self) -> usize {
        match self {
            Place::Depth(d) | Place::Workshop(d) => d,
            Place::Arena => DEPTHS,
        }
    }
}
// ANCHOR_END: place

// ANCHOR: level
pub struct Level {
    pub grid: Grid,
    pub start: (f32, f32),
    /// Where the hatch is; used to verify that it can be reached.
    #[cfg_attr(not(test), expect(dead_code))]
    pub exit: (f32, f32),
    pub foes: Vec<(Breed, f32, f32)>,
    pub items: Vec<Item>,
}

fn item(loot: Loot, x: f32, y: f32, price: u32) -> Item {
    Item { loot, x, y, vy: 0.0, price }
}
// ANCHOR_END: level

// ANCHOR: noise
/// Smooth value noise in `0.0..1.0`.
struct Noise {
    seed: u32,
}

impl Noise {
    fn lattice(&self, x: i32, y: i32) -> f32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ self.seed;
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        ((h ^ (h >> 15)) >> 8) as f32 / (1u32 << 24) as f32
    }
    fn at(&self, x: f32, y: f32) -> f32 {
        let (ix, iy) = (x.floor(), y.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (fx, fy) = (s(x - ix), s(y - iy));
        let (ix, iy) = (ix as i32, iy as i32);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        mix(
            mix(self.lattice(ix, iy), self.lattice(ix + 1, iy), fx),
            mix(self.lattice(ix, iy + 1), self.lattice(ix + 1, iy + 1), fx),
            fy,
        )
    }
    fn fbm(&self, x: f32, y: f32) -> f32 {
        self.at(x, y) * 0.55 + self.at(x * 2.1 + 9.0, y * 2.1) * 0.3 + self.at(x * 4.3, y * 4.3 + 5.0) * 0.15
    }
}
// ANCHOR_END: noise

// ANCHOR: brushes
fn disc(g: &mut Grid, cx: f32, cy: f32, r: f32, mut f: impl FnMut(&mut Grid, i32, i32)) {
    for y in (cy - r) as i32..=(cy + r) as i32 {
        for x in (cx - r) as i32..=(cx + r) as i32 {
            if (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) <= r * r && g.get(x, y) != Mat::Bedrock {
                f(g, x, y);
            }
        }
    }
}

fn rect(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, m: Mat) {
    for yy in y..y + h {
        for xx in x..x + w {
            g.set(xx, yy, m);
        }
    }
}
// ANCHOR_END: brushes

// ANCHOR: tunnel
fn tunnel(g: &mut Grid, rng: &mut Rng, from: (f32, f32), to: (f32, f32), r: f32) -> Vec<(f32, f32)> {
    let mut path = Vec::new();
    let (mut x, mut y) = from;
    let mut a = (to.1 - y).atan2(to.0 - x);
    let mut r2 = r;
    for _ in 0..4000 {
        let want = (to.1 - y).atan2(to.0 - x);
        let mut d = want - a;
        while d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        }
        while d < -std::f32::consts::PI {
            d += std::f32::consts::TAU;
        }
        a += d * 0.16 + rng.range(-0.42, 0.42);
        r2 = (r2 + rng.range(-0.6, 0.6)).clamp(r * 0.75, r * 1.5);
        x = (x + a.cos() * 2.5).clamp(12.0, g.w as f32 - 13.0);
        y = (y + a.sin() * 2.5).clamp(12.0, g.h as f32 - 13.0);
        disc(g, x, y, r2, |g, x, y| g.set(x, y, Mat::Air));
        path.push((x, y));
        if (x - to.0).hypot(y - to.1) < 5.0 {
            break;
        }
    }
    path
}

fn reopen(g: &mut Grid, route: &[(f32, f32)]) {
    for (x, y) in route {
        disc(g, *x, *y, 5.0, |g, x, y| {
            if g.get(x, y).kind() == Kind::Solid {
                g.set(x, y, Mat::Air);
            }
        });
    }
}
// ANCHOR_END: tunnel

// ANCHOR: depth
pub fn build(place: Place, seed: u64) -> Level {
    match place {
        Place::Depth(d) => depth(d, seed ^ (d as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407)),
        Place::Workshop(d) => workshop(d, seed ^ (d as u64 + 77).wrapping_mul(0x9FB2_1C65_1E98_DF25)),
        Place::Arena => arena(seed ^ 0x5151),
    }
}

fn depth(d: usize, seed: u64) -> Level {
    let (w, h) = (300, 360 + 20 * d as i32);
    let mut rng = Rng::new(seed);
    let mut g = Grid::new(w, h, d, seed ^ 0xABCD);
    let caves = Noise { seed: rng.next() };
    let veins = Noise { seed: rng.next() };
    let kinds = Noise { seed: rng.next() };
    let fill = [
        [Mat::Sand, Mat::Coal, Mat::Dense, Mat::Moss],
        [Mat::Dense, Mat::Powder, Mat::Metal, Mat::Coal],
        [Mat::Ice, Mat::Ice, Mat::Dense, Mat::Sand],
        [Mat::Dense, Mat::Coal, Mat::Powder, Mat::Metal],
    ][d];
    for y in 0..h {
        for x in 0..w {
            let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
            if edge < 6 + (caves.at(x as f32 * 0.2, y as f32 * 0.2) * 4.0) as i32 {
                g.set(x, y, Mat::Bedrock);
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            if caves.fbm(fx / 34.0, fy / 22.0) > 0.565 {
                continue;
            }
            let v = veins.fbm(fx / 15.0, fy / 12.0);
            let m = if v > 0.66 {
                fill[(kinds.at(fx / 40.0, fy / 40.0) * 3.99) as usize]
            } else if v < 0.245 {
                Mat::Glim
            } else {
                Mat::Rock
            };
            g.set(x, y, m);
        }
    }
    let start = (rng.range(40.0, w as f32 - 40.0), 26.0);
    let exit = (rng.range(40.0, w as f32 - 40.0), h as f32 - 30.0);
// ANCHOR_END: depth

// ANCHOR: route
    // A guaranteed route down, plus side tunnels.
    let mut route = Vec::new();
    let mut at = start;
    let legs = 5;
    for i in 1..=legs {
        let to = if i == legs {
            exit
        } else {
            (rng.range(30.0, w as f32 - 30.0), start.1 + (exit.1 - start.1) * i as f32 / legs as f32)
        };
        route.extend(tunnel(&mut g, &mut rng, at, to, 6.5));
        let side = (rng.range(24.0, w as f32 - 24.0), to.1 + rng.range(-30.0, 20.0));
        tunnel(&mut g, &mut rng, to, side, 5.0);
        at = to;
    }
// ANCHOR_END: route

// ANCHOR: tanks
    // Sealed tanks that spill when breached.
    let tanks: &[(Mat, Mat)] = match d {
        0 => &[(Mat::Dense, Mat::Water), (Mat::Wood, Mat::Water), (Mat::Dense, Mat::Oil)],
        1 => &[(Mat::Metal, Mat::Oil), (Mat::Metal, Mat::Gas), (Mat::Metal, Mat::Oil), (Mat::Metal, Mat::Water)],
        2 => &[(Mat::Ice, Mat::Coolant), (Mat::Ice, Mat::Water), (Mat::Dense, Mat::Acid)],
        _ => &[(Mat::Dense, Mat::Lava), (Mat::Dense, Mat::Lava), (Mat::Metal, Mat::Acid), (Mat::Metal, Mat::Water)],
    };
    for _ in 0..30 {
        let (shell, liquid) = rng.pick(tanks);
        let (tw, th) = (rng.int(14, 30), rng.int(9, 18));
        let (tx, ty) = (rng.int(14, w - 14 - tw), rng.int(60, h - 60 - th));
        let on_route = route.iter().any(|(x, y)| {
            *x > tx as f32 - 7.0 && *x < (tx + tw) as f32 + 7.0 && *y > ty as f32 - 7.0 && *y < (ty + th) as f32 + 7.0
        });
        if on_route {
            continue;
        }
        rect(&mut g, tx, ty, tw, th, shell);
        rect(&mut g, tx + 2, ty + 2, tw - 4, th - 4, liquid);
    }
// ANCHOR_END: tanks

// ANCHOR: pools
    // Loose pools: drop blobs into open space and let them settle below.
    let pools: &[Mat] = match d {
        0 => &[Mat::Water, Mat::Water, Mat::Sludge, Mat::Oil],
        1 => &[Mat::Oil, Mat::Oil, Mat::Water, Mat::Sludge],
        2 => &[Mat::Water, Mat::Coolant, Mat::Water, Mat::Acid],
        _ => &[Mat::Lava, Mat::Lava, Mat::Oil, Mat::Acid],
    };
    let pour = |g: &mut Grid, rng: &mut Rng, m: Mat, r: f32| {
        for _ in 0..60 {
            let (x, y) = (rng.int(12, w - 12), rng.int(70, h - 50));
            if g.get(x, y) == Mat::Air {
                disc(g, x as f32, y as f32, r, |g, x, y| {
                    if g.get(x, y) == Mat::Air {
                        g.set(x, y, m);
                    }
                });
                return;
            }
        }
    };
    for i in 0..18 {
        let r = rng.range(5.0, 9.5);
        pour(&mut g, &mut rng, pools[i % pools.len()], r);
    }
    for _ in 0..2 {
        pour(&mut g, &mut rng, Mat::Verdant, 3.6);
    }
// ANCHOR_END: pools

// ANCHOR: rooms
    // Ruined rooms with something worth finding.
    let mut items = Vec::new();
    for i in 0..7 {
        let (rw, rh) = (rng.int(26, 38), rng.int(15, 20));
        let (rx, ry) = (rng.int(14, w - 14 - rw), 58 + (h - 130) * i / 7 + rng.int(0, 16));
        let wall = if d == 0 { Mat::Wood } else { Mat::Metal };
        rect(&mut g, rx, ry, rw, rh, wall);
        rect(&mut g, rx + 2, ry + 2, rw - 4, rh - 4, Mat::Air);
        // Doorways on both sides, opened into the surroundings.
        for dx in [-7, rw - 2] {
            rect(&mut g, rx + dx.max(-6), ry + rh - 13, 9, 11, Mat::Air);
        }
        let shelf = rng.int(6, rw - 14);
        rect(&mut g, rx + shelf, ry + rh / 2, 8, 1, Mat::Wood);
        let (ix, iy) = ((rx + rw / 2) as f32, (ry + rh - 6) as f32);
        let loot = match i {
            0 | 4 => Loot::Nozzle(Box::new(Nozzle::random(&mut rng, d))),
            2 => Loot::Core,
            _ => Loot::Chest,
        };
        items.push(item(loot, ix, iy, 0));
        if rng.chance(0.5) {
            let crate_mat = if d == 1 || d == 3 { Mat::Powder } else { Mat::Coal };
            rect(&mut g, rx + 4, ry + rh - 6, 4, 4, crate_mat);
        }
    }
    // Rooms may have been built across the route: break through their walls.
    reopen(&mut g, &route);
    for _ in 0..4 {
        for _ in 0..50 {
            let (x, y) = (rng.int(14, w - 14), rng.int(60, h - 50));
            if g.box_free(x, y, 6, 6) {
                items.push(item(Loot::Cart(Cart::random(&mut rng, d)), x as f32, y as f32, 0));
                break;
            }
        }
    }
// ANCHOR_END: rooms

// ANCHOR: settle
    // Landing platform and the hatch, both kept clear.
    // The start floats in an open shaft so that both of its sides lead down.
    let (sx, sy) = (start.0 as i32, start.1 as i32);
    rect(&mut g, sx - 18, sy - 9, 37, 30, Mat::Air);
    rect(&mut g, sx - 9, sy + 7, 19, 2, Mat::Bedrock);
    let (ex, ey) = (exit.0 as i32, exit.1 as i32);
    rect(&mut g, ex - 12, ey - 9, 25, 16, Mat::Air);
    rect(&mut g, ex - 14, ey + 7, 29, 3, Mat::Bedrock);

    for _ in 0..260 {
        g.step();
    }
    // Liquids may have frozen or hardened in the way while settling.
    reopen(&mut g, &route);
// ANCHOR_END: settle

// ANCHOR: foes
    let mut foes = Vec::new();
    let want = 24 + 5 * d;
    for _ in 0..6000 {
        if foes.len() >= want {
            break;
        }
        let b = rng.pick(FOES[d]);
        let i = b.info();
        let (x, mut y) = (rng.int(12, w - 20), rng.int(50, h - 24));
        if !g.box_free(x, y, i.w, i.h) || (x as f32 - start.0).hypot(y as f32 - start.1) < 60.0 {
            continue;
        }
        if !i.flies {
            while g.box_free(x, y + 1, i.w, i.h) {
                y += 1;
            }
        }
        let bad = (0..i.h).any(|dy| g.get(x + 2, y + dy).kind() == Kind::Liquid);
        if !bad {
            foes.push((b, x as f32, y as f32));
        }
    }
    items.push(item(Loot::Hatch, exit.0, exit.1 + 1.0, 0));
    Level { grid: g, start: (start.0 - 2.0, start.1 - 1.0), exit, foes, items }
}

/// What the workshop after depth `d` asks for a nozzle.
pub fn nozzle_price(d: usize) -> u32 {
    180 + 70 * d as u32
}
// ANCHOR_END: foes

// ANCHOR: workshop
fn workshop(d: usize, seed: u64) -> Level {
    let (w, h) = (190, 70);
    let mut rng = Rng::new(seed);
    let mut g = Grid::new(w, h, d, seed);
    rect(&mut g, 0, 0, w, h, Mat::Bedrock);
    rect(&mut g, 10, 20, w - 20, 36, Mat::Air);
    rect(&mut g, 10, 56, w - 20, 2, Mat::Metal);
    // A small healing basin and some greenery.
    rect(&mut g, 26, 56, 14, 4, Mat::Verdant);
    for x in (12..w - 12).step_by(3) {
        let len = rng.int(1, 6);
        rect(&mut g, x, 20, 2, len, Mat::Moss);
    }
    let y = 50.0;
    let mut items = vec![item(Loot::Repair, 50.0, y, 0)];
    let mut refits = Refit::ALL.to_vec();
    for i in 0..3 {
        let k = rng.int(0, refits.len() as i32) as usize;
        items.push(item(Loot::Refit(refits.swap_remove(k)), 68.0 + 12.0 * i as f32, y, 0));
    }
    let tier = (d + 1).min(DEPTHS - 1);
    for i in 0..4 {
        let c = Cart::random(&mut rng, tier);
        items.push(item(Loot::Cart(c), 108.0 + 11.0 * i as f32, y, c.info().price));
    }
    let n = Nozzle::random(&mut rng, tier);
    items.push(item(Loot::Nozzle(Box::new(n)), 154.0, y, nozzle_price(d)));
    items.push(item(Loot::Hatch, 171.0, y, 0));
    Level { grid: g, start: (16.0, 46.0), exit: (171.0, y), foes: vec![], items }
}
// ANCHOR_END: workshop

// ANCHOR: arena
fn arena(seed: u64) -> Level {
    let (w, h) = (230, 120);
    let mut g = Grid::new(w, h, 4, seed);
    rect(&mut g, 0, 0, w, h, Mat::Bedrock);
    rect(&mut g, 10, 14, w - 20, 84, Mat::Air);
    // Lava trenches in the floor.
    for x in [34, 96, 158] {
        rect(&mut g, x, 98, 36, 9, Mat::Lava);
    }
    // Perches.
    for (x, y, l) in [(26, 78, 26), (100, 74, 30), (176, 78, 26), (62, 56, 24), (142, 56, 24)] {
        rect(&mut g, x, y, l, 2, Mat::Metal);
    }
    // Cisterns below the ceiling: breach them to douse the boss.
    for x in [46, 100, 154] {
        rect(&mut g, x, 14, 32, 16, Mat::Rock);
        rect(&mut g, x + 2, 14, 28, 14, Mat::Water);
    }
    rect(&mut g, 12, 92, 8, 6, Mat::Verdant);
    rect(&mut g, 20, 92, 1, 6, Mat::Metal);
    Level {
        grid: g,
        start: (26.0, 68.0),
        exit: (115.0, 60.0),
        foes: vec![(Breed::Boiler, 150.0, 48.0)],
        items: vec![],
    }
}
// ANCHOR_END: arena

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn every_depth_has_an_open_route() {
        for seed in 0..12 {
            for d in 0..DEPTHS {
                let l = build(Place::Depth(d), seed);
                let glim = l.grid.count(Mat::Glim);
                assert!((300..6000).contains(&glim), "seed {seed} depth {d}: {glim} glim");
                if seed < 3 {
                    eprintln!("seed {seed} depth {d}: {glim} glim, {} foes", l.foes.len());
                }
                assert!(l.foes.len() >= 15, "seed {seed} depth {d}: {} foes", l.foes.len());
                // The diver-sized body must reach the hatch; loose powder can be dug or pushed.
                let g = &l.grid;
                let free = |x: i32, y: i32| (y..y + 6).all(|yy| (x..x + 5).all(|xx| g.get(xx, yy).kind() != Kind::Solid));
                let (sx, sy) = (l.start.0 as i32, l.start.1 as i32);
                assert!(free(sx, sy));
                let mut seen = vec![false; (g.w * g.h) as usize];
                let mut q = VecDeque::from([(sx, sy)]);
                let mut ok = false;
                while let Some((x, y)) = q.pop_front() {
                    if (x as f32 - l.exit.0).abs() < 8.0 && (y as f32 - l.exit.1).abs() < 8.0 {
                        ok = true;
                        break;
                    }
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x + dx, y + dy);
                        if g.inside(nx, ny) && free(nx, ny) && !std::mem::replace(&mut seen[(ny * g.w + nx) as usize], true) {
                            q.push_back((nx, ny));
                        }
                    }
                }
                assert!(ok, "seed {seed} depth {d}: hatch unreachable");
                assert!(g.get(l.exit.0 as i32, l.exit.1 as i32 + 7) == Mat::Bedrock);
            }
        }
    }

    #[test]
    fn places_lead_to_the_arena() {
        let mut p = Place::Depth(0);
        for _ in 0..DEPTHS * 2 {
            p = p.next();
        }
        assert_eq!(p, Place::Arena);
    }
}
// ANCHOR_END: tests
