// ANCHOR: struct
//! The world of one level: a `clione_pxphysics` world plus what the game adds to it.
//!
//! `PixelWorld` moves the matter, lets it react, and flies debris. This wrapper speaks
//! in `Mat`, and adds fog of war, conduction, creeping moss, and delayed detonations.

use crate::{
    mat::{Kind, Mat, Substances},
    rng::Rng,
};
use clione::prelude::*;
use clione_pxphysics::{Explosion, Particle, PixelWorld};
use std::collections::{HashSet, VecDeque};

/// Fog-of-war resolution in cells.
pub const FOG: i32 = 4;

pub struct Grid {
    pub w: i32,
    pub h: i32,
    /// Selects the rock palette.
    pub zone: usize,
    px: PixelWorld,
    ids: Substances,
    pub rng: Rng,
    pub explored: Vec<bool>,
    /// Detonations requested by burning explosives: `(x, y)`.
    pub detonations: Vec<(i32, i32)>,
}

const N4: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn v(x: i32, y: i32) -> Vec2i {
    Vec2i::new(x, y)
}

impl Grid {
    pub fn new(w: i32, h: i32, zone: usize, seed: u64) -> Self {
        let (materials, ids) = Substances::new(zone);
        let mut px = PixelWorld::new(w as u32, h as u32, materials, seed);
        px.particle_gravity = 0.045;
        Self {
            w,
            h,
            zone,
            px,
            ids,
            rng: Rng::new(seed),
            explored: vec![false; ((w / FOG + 1) * (h / FOG + 1)) as usize],
            detonations: Vec::new(),
        }
    }
// ANCHOR_END: struct

// ANCHOR: access
    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        self.px.contains(v(x, y))
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Mat {
        self.px.get(v(x, y)).map_or(Mat::Bedrock, Mat::from_id)
    }
    #[inline]
    pub fn blocks(&self, x: i32, y: i32) -> bool {
        self.px.is_solid(v(x, y))
    }
    /// The color of a cell including its random variation. Air has none.
    #[inline]
    pub fn color(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        match self.px.color(v(x, y)) {
            Color::Rgb { r, g, b } => Some([r, g, b]),
            _ => None,
        }
    }
    /// Debris in flight.
    pub fn debris(&self) -> impl Iterator<Item = (f32, f32, Mat)> {
        self.px.particles().iter().map(|p| (p.position.x, p.position.y, Mat::from_id(p.material)))
    }

    pub fn fog_index(&self, x: i32, y: i32) -> usize {
        let x = x.clamp(0, self.w - 1) / FOG;
        let y = y.clamp(0, self.h - 1) / FOG;
        (y * (self.w / FOG + 1) + x) as usize
    }
// ANCHOR_END: access

// ANCHOR: change
    pub fn set(&mut self, x: i32, y: i32, m: Mat) {
        self.px.set(v(x, y), self.ids.of(m));
    }

    /// Lights a small flame that soon goes out.
    pub fn flame(&mut self, x: i32, y: i32) {
        self.px.set(v(x, y), self.ids.flame);
    }

    pub fn ignite(&mut self, x: i32, y: i32) {
        self.px.ignite(v(x, y));
    }
// ANCHOR_END: change

// ANCHOR: step
    /// Advances the whole world by one step.
    pub fn step(&mut self) {
        self.px.step();
        // Explosives burn down into primers, which go off here.
        if self.px.count(self.ids.primer) > 0 {
            for y in 0..self.h {
                for x in 0..self.w {
                    if self.px.get(v(x, y)) == Some(self.ids.primer) {
                        self.set(x, y, Mat::Air);
                        self.detonations.push((x, y));
                    }
                }
            }
        }
        // Moss creeps over damp rock. A few random cells per step are enough.
        for _ in 0..8 {
            let (x, y) = (self.rng.int(0, self.w), self.rng.int(0, self.h));
            if self.get(x, y) == Mat::Moss && N4.iter().any(|(dx, dy)| self.get(x + dx, y + dy) == Mat::Water) {
                let (gx, gy) = (x + self.rng.int(-1, 2), y + self.rng.int(-1, 2));
                if self.get(gx, gy) == Mat::Rock {
                    self.set(gx, gy, Mat::Moss);
                }
            }
        }
    }
// ANCHOR_END: step

// ANCHOR: dig
    /// Digs a hole. Most matter is ground to dust, but glim and liquids always survive.
    /// `(px, py)` is the direction in which the debris flies.
    pub fn dig(&mut self, cx: i32, cy: i32, r: i32, power: f32, (px, py): (f32, f32)) {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d2 = (x - cx).pow(2) + (y - cy).pow(2);
                if d2 > r * r || !self.inside(x, y) {
                    continue;
                }
                let m = self.get(x, y);
                let fall = 1.0 - (d2 as f32).sqrt() / (r as f32 + 1.0);
                let hard = m.info().hard;
                if !matches!(m.kind(), Kind::Solid | Kind::Powder | Kind::Liquid)
                    || hard == 255
                    || f32::from(hard) > power * (0.35 + fall)
                {
                    continue;
                }
                self.set(x, y, Mat::Air);
                let thrown = if m.kind() == Kind::Solid { Mat::Rubble } else { m };
                if m == Mat::Glim || m.kind() == Kind::Liquid || self.rng.chance(0.055) {
                    let (vx, vy) = (self.rng.range(-0.5, 0.5) + px, self.rng.range(-0.8, 0.1) + py);
                    self.px.spawn_particle(Particle {
                        position: Vec2::new(x as f32 + 0.5, y as f32 + 0.5),
                        velocity: Vec2::new(vx, vy),
                        material: self.ids.of(thrown),
                    });
                }
            }
        }
        self.px.collapse_fragments(v(cx, cy), r as u32 + 2);
    }

    /// A hot explosion: throws matter away, ignites it, and drops what lost its support.
    pub fn blast(&mut self, cx: i32, cy: i32, r: i32, power: f32) {
        self.px.explode(Explosion::new(v(cx, cy), r as u32, power).with_fire(self.ids.flame).with_throw_speed(1.2));
    }
// ANCHOR_END: dig

// ANCHOR: conduct
    /// Cells connected to the start through conductive matter.
    pub fn conduct(&self, x: i32, y: i32, limit: usize) -> Vec<(i32, i32)> {
        let mut seen = HashSet::new();
        let mut order = Vec::new();
        let mut queue = VecDeque::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = (x + dx, y + dy);
                if self.get(p.0, p.1).info().conducts && seen.insert(p) {
                    queue.push_back(p);
                }
            }
        }
        while let Some(p) = queue.pop_front() {
            order.push(p);
            if order.len() >= limit {
                break;
            }
            for (dx, dy) in N4 {
                let n = (p.0 + dx, p.1 + dy);
                if self.get(n.0, n.1).info().conducts && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        order
    }
// ANCHOR_END: conduct

// ANCHOR: queries
    /// Whether nothing solid lies between two points.
    pub fn sees(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        self.px.raycast(Vec2::new(x0, y0), Vec2::new(x1, y1)).is_none()
    }

    pub fn box_free(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        !self.px.is_box_blocked(Vec2::new(x as f32, y as f32), Vec2::new(w as f32, h as f32))
    }

    /// Moves a box by whole cells, climbing low steps. Returns its corner and what it hit.
    pub fn walk(&self, (x, y): (i32, i32), (w, h): (i32, i32), (dx, dy): (i32, i32), climb: u32) -> (i32, i32, bool, bool) {
        let f = |x: i32, y: i32| Vec2::new(x as f32, y as f32);
        let m = self.px.move_box(f(x, y), f(w, h), f(dx, dy), climb);
        (m.position.x.round() as i32, m.position.y.round() as i32, m.hit_x, m.hit_y)
    }

    #[cfg(test)]
    pub fn count(&self, m: Mat) -> usize {
        self.px.count(self.ids.of(m))
    }
}
// ANCHOR_END: queries

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(w: i32, h: i32) -> Grid {
        let mut g = Grid::new(w, h, 0, 7);
        for x in 0..w {
            g.set(x, h - 1, Mat::Bedrock);
            g.set(x, 0, Mat::Bedrock);
        }
        for y in 0..h {
            g.set(0, y, Mat::Bedrock);
            g.set(w - 1, y, Mat::Bedrock);
        }
        g
    }

    #[test]
    fn sand_falls_and_water_is_conserved_and_sleeps() {
        let mut g = boxed(64, 64);
        g.set(30, 5, Mat::Sand);
        for i in 0..20 {
            for j in 0..8 {
                g.set(20 + i, 10 + j, Mat::Water);
            }
        }
        for _ in 0..900 {
            g.step();
        }
        assert_eq!(g.count(Mat::Water), 160);
        assert_eq!(g.count(Mat::Sand), 1);
        assert_eq!((1..63).filter(|x| g.get(*x, 62) == Mat::Sand).count(), 1);
        assert!(g.px.is_at_rest(), "a settled world must sleep");
    }

    #[test]
    fn oil_floats_on_water() {
        let mut g = boxed(12, 40);
        for x in 1..11 {
            for y in 20..25 {
                g.set(x, y, Mat::Water);
                g.set(x, y + 5, Mat::Oil);
            }
        }
        for _ in 0..1500 {
            g.step();
        }
        assert!((1..11).all(|x| g.get(x, 38) == Mat::Water), "water sinks");
    }

    #[test]
    fn lava_and_water_make_rock_and_fire_burns_oil() {
        let mut g = boxed(20, 20);
        for x in 1..19 {
            g.set(x, 18, Mat::Lava);
            g.set(x, 10, Mat::Water);
        }
        for _ in 0..200 {
            g.step();
        }
        assert!(g.count(Mat::Rock) > 5);

        let mut g = boxed(20, 20);
        for x in 1..19 {
            g.set(x, 18, Mat::Oil);
        }
        g.set(5, 17, Mat::Fire);
        for _ in 0..900 {
            g.step();
        }
        assert_eq!(g.count(Mat::Oil), 0);
    }

    #[test]
    fn floating_fragments_collapse_but_bedrock_holds() {
        let mut g = boxed(60, 60);
        for x in 1..59 {
            g.set(x, 30, Mat::Rock);
        }
        g.dig(20, 30, 4, 100.0, (0.0, 0.0));
        g.dig(40, 30, 4, 100.0, (0.0, 0.0));
        assert_eq!(g.get(30, 30), Mat::Rubble);
        assert_eq!(g.get(3, 30), Mat::Rock);
        g.dig(0, 30, 5, 1000.0, (0.0, 0.0));
        assert_eq!(g.get(0, 30), Mat::Bedrock);
    }

    #[test]
    fn matter_keeps_its_identity_in_the_engine() {
        let mut g = Grid::new(30, 1, 0, 1);
        for (i, m) in Mat::ALL.into_iter().enumerate() {
            g.set(i as i32, 0, m);
            assert_eq!(g.get(i as i32, 0), m);
            assert_eq!(g.blocks(i as i32, 0), m.blocks(), "{m:?}");
        }
    }

    #[test]
    fn burning_explosives_detonate() {
        let mut g = boxed(40, 40);
        for y in 20..39 {
            for x in 1..39 {
                g.set(x, y, Mat::Powder);
            }
        }
        g.ignite(20, 20);
        for _ in 0..400 {
            g.step();
        }
        assert!(g.detonations.len() > 5, "{}", g.detonations.len());
        assert_eq!(g.count(Mat::Powder), 0);
    }

    #[test]
    fn digging_keeps_glim_and_blasts_leave_a_hole() {
        let mut g = boxed(60, 60);
        for y in 30..59 {
            for x in 1..59 {
                g.set(x, y, if x < 30 { Mat::Glim } else { Mat::Rock });
            }
        }
        let before = g.count(Mat::Glim);
        g.dig(15, 35, 4, 62.0, (0.0, -0.3));
        for _ in 0..600 {
            g.step();
        }
        assert_eq!(g.count(Mat::Glim), before);
        let rock = g.count(Mat::Rock);
        g.blast(45, 35, 8, 97.0);
        assert!(rock - g.count(Mat::Rock) > 120);
    }
}
// ANCHOR_END: tests
