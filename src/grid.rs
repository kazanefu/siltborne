//! The falling-matter world. Every cell is simulated; resting chunks sleep.

use crate::{
    mat::{Kind, Mat},
    rng::Rng,
};
use std::collections::{HashMap, HashSet, VecDeque};

pub const CHUNK: i32 = 32;
/// Fog-of-war resolution in cells.
pub const FOG: i32 = 4;

#[derive(Clone, Copy)]
pub struct Cell {
    pub m: Mat,
    pub shade: u8,
    pub life: u8,
    tick: u8,
}

const AIR: Cell = Cell { m: Mat::Air, shade: 128, life: 0, tick: 0 };
const WALL: Cell = Cell { m: Mat::Bedrock, shade: 128, life: 0, tick: 0 };

/// A cell knocked loose by a blast, to be turned into a flying particle.
pub struct Ejecta {
    pub x: i32,
    pub y: i32,
    pub m: Mat,
}

pub struct Grid {
    pub w: i32,
    pub h: i32,
    /// Selects the rock palette.
    pub zone: usize,
    cells: Vec<Cell>,
    awake: Vec<bool>,
    next: Vec<bool>,
    cw: i32,
    ch: i32,
    tick: u8,
    pub rng: Rng,
    pub explored: Vec<bool>,
    /// Detonations requested by burning explosives: `(x, y)`.
    pub detonations: Vec<(i32, i32)>,
}

const N4: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

impl Grid {
    pub fn new(w: i32, h: i32, seed: u64) -> Self {
        let (cw, ch) = ((w + CHUNK - 1) / CHUNK, (h + CHUNK - 1) / CHUNK);
        Self {
            w,
            h,
            zone: 0,
            cells: vec![AIR; (w * h) as usize],
            awake: vec![true; (cw * ch) as usize],
            next: vec![true; (cw * ch) as usize],
            cw,
            ch,
            tick: 0,
            rng: Rng::new(seed),
            explored: vec![false; ((w / FOG + 1) * (h / FOG + 1)) as usize],
            detonations: Vec::new(),
        }
    }

    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    #[inline]
    fn at(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }
    #[inline]
    pub fn cell(&self, x: i32, y: i32) -> Cell {
        if self.inside(x, y) { self.cells[self.at(x, y)] } else { WALL }
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Mat {
        self.cell(x, y).m
    }
    #[inline]
    pub fn blocks(&self, x: i32, y: i32) -> bool {
        self.get(x, y).blocks()
    }

    pub fn fog_index(&self, x: i32, y: i32) -> usize {
        let x = x.clamp(0, self.w - 1) / FOG;
        let y = y.clamp(0, self.h - 1) / FOG;
        (y * (self.w / FOG + 1) + x) as usize
    }

    pub fn set(&mut self, x: i32, y: i32, m: Mat) {
        let life = match m {
            Mat::Fire => 24 + (self.rng.next() % 24) as u8,
            Mat::Steam => 160 + (self.rng.next() % 90) as u8,
            Mat::Smoke => 60 + (self.rng.next() % 80) as u8,
            _ => 0,
        };
        self.set_life(x, y, m, life);
    }

    pub fn set_life(&mut self, x: i32, y: i32, m: Mat, life: u8) {
        if !self.inside(x, y) {
            return;
        }
        let i = self.at(x, y);
        self.cells[i] = Cell { m, shade: self.rng.next() as u8, life, tick: self.tick };
        self.wake(x, y);
    }

    #[inline]
    fn wake(&mut self, x: i32, y: i32) {
        // Neighbouring chunks matter only when the cell lies on a border.
        let (x0, x1) = (((x - 1).max(0)) / CHUNK, ((x + 1).min(self.w - 1)) / CHUNK);
        let (y0, y1) = (((y - 1).max(0)) / CHUNK, ((y + 1).min(self.h - 1)) / CHUNK);
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                self.next[(cy * self.cw + cx) as usize] = true;
            }
        }
    }

    #[inline]
    fn swap(&mut self, x: i32, y: i32, nx: i32, ny: i32) {
        let (a, b) = (self.at(x, y), self.at(nx, ny));
        self.cells.swap(a, b);
        self.cells[b].tick = self.tick;
        self.cells[a].tick = self.tick;
        self.wake(x, y);
        self.wake(nx, ny);
    }

    /// Whether matter of the given kind and density may move into the cell.
    #[inline]
    fn yields(&self, x: i32, y: i32, density: u8) -> bool {
        let m = self.get(x, y);
        match m.kind() {
            Kind::Empty | Kind::Gas | Kind::Fire => true,
            Kind::Liquid => m.info().density < density,
            _ => false,
        }
    }

    #[cfg(test)]
    pub fn awake_chunks(&self) -> usize {
        self.next.iter().filter(|a| **a).count()
    }

    /// Advances the whole world by one step.
    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        std::mem::swap(&mut self.awake, &mut self.next);
        self.next.fill(false);
        for cy in (0..self.ch).rev() {
            if !(0..self.cw).any(|cx| self.awake[(cy * self.cw + cx) as usize]) {
                continue;
            }
            for y in ((cy * CHUNK)..((cy + 1) * CHUNK).min(self.h)).rev() {
                let ltr = self.rng.next() & 1 == 0;
                for k in 0..self.cw {
                    let cx = if ltr { k } else { self.cw - 1 - k };
                    if !self.awake[(cy * self.cw + cx) as usize] {
                        continue;
                    }
                    let (x0, x1) = (cx * CHUNK, ((cx + 1) * CHUNK).min(self.w));
                    for j in 0..(x1 - x0) {
                        let x = if ltr { x0 + j } else { x1 - 1 - j };
                        let c = self.cells[self.at(x, y)];
                        if c.tick == self.tick {
                            continue;
                        }
                        match c.m.kind() {
                            Kind::Empty | Kind::Solid => {}
                            Kind::Powder => self.step_powder(x, y, c),
                            Kind::Liquid => self.step_liquid(x, y, c),
                            Kind::Gas => self.step_gas(x, y, c),
                            Kind::Fire => self.step_fire(x, y, c),
                        }
                    }
                }
            }
        }
    }

    fn step_powder(&mut self, x: i32, y: i32, c: Cell) {
        let d = c.m.info().density;
        if self.yields(x, y + 1, d) {
            // Sink slowly through liquids.
            if self.get(x, y + 1).kind() == Kind::Liquid && self.rng.chance(0.5) {
                self.wake(x, y);
                return;
            }
            // Fall two cells per step in open air.
            if self.get(x, y + 1).is_open() && self.get(x, y + 2).is_open() {
                self.swap(x, y, x, y + 2);
            } else {
                self.swap(x, y, x, y + 1);
            }
            return;
        }
        let s = if self.rng.next() & 1 == 0 { 1 } else { -1 };
        for dx in [s, -s] {
            if self.yields(x + dx, y + 1, d) && self.yields(x + dx, y, d) {
                self.swap(x, y, x + dx, y + 1);
                return;
            }
        }
    }

    fn step_liquid(&mut self, x: i32, y: i32, c: Cell) {
        if self.react_liquid(x, y, c.m) {
            return;
        }
        let d = c.m.info().density;
        if c.m == Mat::Lava && self.rng.chance(0.55) {
            // Viscous: moves on fewer steps, but must not fall asleep.
            self.wake(x, y);
            return;
        }
        if self.yields(x, y + 1, d) {
            if self.get(x, y + 1).is_open() && self.get(x, y + 2).is_open() {
                self.swap(x, y, x, y + 2);
            } else {
                self.swap(x, y, x, y + 1);
            }
            return;
        }
        let s = if self.rng.next() & 1 == 0 { 1 } else { -1 };
        for dx in [s, -s] {
            if self.yields(x + dx, y + 1, d) && self.yields(x + dx, y, d) {
                self.swap(x, y, x + dx, y + 1);
                return;
            }
        }
        // Spread sideways looking for a drop; flowing without one would keep pools awake forever.
        let reach = if matches!(c.m, Mat::Lava | Mat::Sludge) { 4 } else { 14 };
        for dx in [s, -s] {
            for i in 1..=reach {
                let nx = x + dx * i;
                if !self.yields(nx, y, d) {
                    break;
                }
                if self.yields(nx, y + 1, d) {
                    let hop = i.min(4);
                    self.swap(x, y, x + dx * hop, y);
                    return;
                }
            }
        }
        // Level out columns: a covered or stacked cell pushes into free space beside it.
        if self.get(x, y - 1) == c.m {
            for dx in [s, -s] {
                if self.yields(x + dx, y, d) {
                    self.swap(x, y, x + dx, y);
                    return;
                }
            }
        }
    }

    /// Chemistry of a liquid cell. Returns true if the cell was consumed.
    fn react_liquid(&mut self, x: i32, y: i32, m: Mat) -> bool {
        match m {
            Mat::Lava => {
                for (dx, dy) in N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    let n = self.get(nx, ny);
                    match n {
                        Mat::Water | Mat::Coolant | Mat::Sludge => {
                            self.set(nx, ny, Mat::Steam);
                            self.set(x, y, Mat::Rock);
                            return true;
                        }
                        Mat::Ice => {
                            self.set(nx, ny, Mat::Water);
                            self.wake(x, y);
                        }
                        _ if n.info().burn > 0 => {
                            self.wake(x, y);
                            if self.rng.next() as u8 <= n.info().burn {
                                self.ignite(nx, ny);
                            }
                        }
                        _ => {}
                    }
                }
                if self.rng.chance(0.0015) && self.get(x, y - 1) == Mat::Air {
                    self.set_life(x, y - 1, Mat::Fire, 10);
                }
            }
            Mat::Acid => {
                for (dx, dy) in N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    let n = self.get(nx, ny);
                    let eats = !matches!(n, Mat::Bedrock | Mat::Acid | Mat::Glim | Mat::Lava | Mat::Verdant)
                        && matches!(n.kind(), Kind::Solid | Kind::Powder | Kind::Liquid);
                    if eats {
                        self.wake(x, y);
                        let p = if n == Mat::Dense || n == Mat::Metal { 0.006 } else { 0.03 };
                        if self.rng.chance(p) {
                            if n == Mat::Water {
                                self.set(x, y, Mat::Water);
                                return true;
                            }
                            self.set(nx, ny, Mat::Air);
                            if self.rng.chance(0.55) {
                                self.set(x, y, Mat::Smoke);
                                return true;
                            }
                        }
                    }
                }
            }
            Mat::Coolant => {
                for (dx, dy) in N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    match self.get(nx, ny) {
                        Mat::Water => {
                            self.set(nx, ny, Mat::Ice);
                            if self.rng.chance(0.3) {
                                self.set(x, y, Mat::Ice);
                                return true;
                            }
                        }
                        Mat::Fire => self.set(nx, ny, Mat::Steam),
                        _ => {}
                    }
                }
            }
            Mat::Water => {
                for (dx, dy) in N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    match self.get(nx, ny) {
                        Mat::Fire => {
                            self.set(nx, ny, Mat::Steam);
                            if self.rng.chance(0.25) {
                                self.set(x, y, Mat::Steam);
                                return true;
                            }
                        }
                        // Moss creeps over damp rock.
                        Mat::Moss if self.rng.chance(0.002) => {
                            let (gx, gy) = (nx + self.rng.int(-1, 2), ny + self.rng.int(-1, 2));
                            if self.get(gx, gy) == Mat::Rock {
                                self.set(gx, gy, Mat::Moss);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        false
    }

    fn step_gas(&mut self, x: i32, y: i32, c: Cell) {
        if c.m != Mat::Gas {
            let life = c.life.saturating_sub(1);
            if life == 0 {
                let m = if c.m == Mat::Steam && self.rng.chance(0.6) { Mat::Water } else { Mat::Air };
                self.set(x, y, m);
                return;
            }
            let i = self.at(x, y);
            self.cells[i].life = life;
            self.wake(x, y);
        }
        if self.rng.chance(0.4) {
            self.wake(x, y);
            return;
        }
        let dx = self.rng.int(-1, 2);
        let lighter = |g: &Self, x, y| {
            let n = g.get(x, y);
            n == Mat::Air || (n.kind() == Kind::Gas && n.info().density > c.m.info().density)
                || (n.kind() == Kind::Liquid && y < g.h)
        };
        if lighter(self, x + dx, y - 1) {
            self.swap(x, y, x + dx, y - 1);
        } else if dx != 0 && self.get(x + dx, y) == Mat::Air && self.rng.chance(0.5) {
            self.swap(x, y, x + dx, y);
        }
    }

    pub fn ignite(&mut self, x: i32, y: i32) {
        let m = self.get(x, y);
        if m.info().burn == 0 {
            return;
        }
        if m == Mat::Powder && self.rng.chance(0.09) {
            self.detonations.push((x, y));
        }
        let fuel = m.info().fuel;
        self.set_life(x, y, Mat::Fire, fuel);
    }

    fn step_fire(&mut self, x: i32, y: i32, c: Cell) {
        for (dx, dy) in N4 {
            let (nx, ny) = (x + dx, y + dy);
            let n = self.get(nx, ny);
            let burn = n.info().burn;
            if burn > 0 && self.rng.next() as u8 <= burn {
                self.ignite(nx, ny);
            } else if n == Mat::Ice && self.rng.chance(0.06) {
                self.set(nx, ny, Mat::Water);
            } else if n == Mat::Water {
                self.set(x, y, Mat::Steam);
                return;
            }
        }
        let life = c.life.saturating_sub(1);
        if life == 0 {
            let m = if self.rng.chance(0.3) { Mat::Smoke } else { Mat::Air };
            self.set(x, y, m);
            return;
        }
        let i = self.at(x, y);
        self.cells[i].life = life;
        self.cells[i].shade = self.rng.next() as u8;
        self.wake(x, y);
        // Long-lived fire clings to its fuel; short flames lick upwards.
        if life < 36 && self.rng.chance(0.45) {
            let dx = self.rng.int(-1, 2);
            if self.get(x + dx, y - 1) == Mat::Air {
                self.swap(x, y, x + dx, y - 1);
            }
        } else if life >= 36 && self.rng.chance(0.08) && self.get(x, y - 1) == Mat::Air {
            self.set_life(x, y - 1, Mat::Fire, 16);
        }
    }

    /// Destroys matter in a disc. Hard cells survive further from the centre.
    pub fn blast(&mut self, cx: i32, cy: i32, r: i32, power: f32, hot: bool) -> Vec<Ejecta> {
        let mut out = Vec::new();
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d2 = (x - cx).pow(2) + (y - cy).pow(2);
                if d2 > r * r || !self.inside(x, y) {
                    continue;
                }
                let m = self.get(x, y);
                let fall = 1.0 - (d2 as f32).sqrt() / (r as f32 + 1.0);
                let hard = m.info().hard;
                if hard == 255 || f32::from(hard) > power * (0.35 + fall) {
                    continue;
                }
                match m.kind() {
                    Kind::Empty => {}
                    Kind::Solid | Kind::Powder | Kind::Liquid => {
                        if hot && m.info().burn > 0 {
                            self.ignite(x, y);
                            continue;
                        }
                        let keep = m == Mat::Glim || m.kind() == Kind::Liquid || self.rng.chance(0.22);
                        if keep {
                            let thrown = match m {
                                Mat::Rock | Mat::Dense | Mat::Metal => Mat::Rubble,
                                Mat::Wood | Mat::Coal | Mat::Moss => Mat::Air,
                                other => other,
                            };
                            if thrown != Mat::Air {
                                out.push(Ejecta { x, y, m: thrown });
                            }
                        }
                        self.set(x, y, Mat::Air);
                    }
                    Kind::Gas => {
                        if hot && m == Mat::Gas {
                            self.ignite(x, y);
                        }
                    }
                    Kind::Fire => {}
                }
                if hot && self.get(x, y) == Mat::Air && self.rng.chance(0.16) {
                    self.set_life(x, y, Mat::Fire, 12);
                }
            }
        }
        self.collapse(cx, cy, r + 2);
        out
    }

    /// Turns small solid fragments near a point that hang in the air into falling rubble.
    pub fn collapse(&mut self, cx: i32, cy: i32, r: i32) {
        const LIMIT: usize = 420;
        // Maps each visited cell to the fragment it belongs to.
        let mut seen: HashMap<(i32, i32), usize> = HashMap::new();
        let mut id = 0;
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if self.get(x, y).kind() != Kind::Solid || seen.contains_key(&(x, y)) {
                    continue;
                }
                let mut queue = VecDeque::from([(x, y)]);
                let mut part = vec![(x, y)];
                id += 1;
                seen.insert((x, y), id);
                let mut anchored = false;
                while let Some((px, py)) = queue.pop_front() {
                    if part.len() > LIMIT || self.get(px, py) == Mat::Bedrock {
                        anchored = true;
                        break;
                    }
                    for (dx, dy) in N4 {
                        let n = (px + dx, py + dy);
                        if self.get(n.0, n.1).kind() == Kind::Solid {
                            match seen.get(&n) {
                                None => {
                                    seen.insert(n, id);
                                    part.push(n);
                                    queue.push_back(n);
                                }
                                // Touches a fragment already known to be anchored.
                                Some(other) if *other != id => anchored = true,
                                Some(_) => {}
                            }
                        }
                    }
                    if anchored {
                        break;
                    }
                }
                if !anchored {
                    for (px, py) in part {
                        self.set(px, py, Mat::Rubble);
                    }
                }
            }
        }
    }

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

    /// Whether nothing solid lies between two points.
    pub fn sees(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
        (0..=n as i32).all(|i| {
            let t = i as f32 / n;
            !self.blocks((x0 + (x1 - x0) * t) as i32, (y0 + (y1 - y0) * t) as i32)
        })
    }

    pub fn box_free(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        (y..y + h).all(|yy| (x..x + w).all(|xx| !self.blocks(xx, yy)))
    }

    #[cfg(test)]
    pub fn count(&self, m: Mat) -> usize {
        self.cells.iter().filter(|c| c.m == m).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(w: i32, h: i32) -> Grid {
        let mut g = Grid::new(w, h, 7);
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
        assert_eq!(g.awake_chunks(), 0, "a settled world must sleep");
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
        g.blast(20, 30, 4, 100.0, false);
        g.blast(40, 30, 4, 100.0, false);
        assert_eq!(g.get(30, 30), Mat::Rubble);
        assert_eq!(g.get(3, 30), Mat::Rock);
        g.blast(0, 30, 5, 1000.0, true);
        assert_eq!(g.get(0, 30), Mat::Bedrock);
    }
}
