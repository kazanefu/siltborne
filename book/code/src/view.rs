// ANCHOR: view
//! Draws the world with half-block pixels, light, and fog of war.

use crate::{
    actors::*,
    grid::{FOG, Grid},
    gun::Cart,
    mat::{Mat, ROCKS},
    sim::{Controls, Fx, Run},
};
use clione::{char_width, prelude::*};

type Rgb = [u8; 3];

/// Rows at the bottom reserved for the HUD.
pub const HUD_ROWS: i32 = 4;

#[derive(Default)]
pub struct View {
    /// World cell shown in the top-left pixel.
    pub cam: (f32, f32),
    pub w: i32,
    pub h: i32,
    pub snap: bool,
    light: Vec<f32>,
    px: Vec<Rgb>,
    pub clock: u32,
}
// ANCHOR_END: view

// ANCHOR: text
pub fn text_width(s: &str) -> i32 {
    clione::text_width(s) as i32
}

fn color(c: Rgb) -> Color {
    Color::rgb(c[0], c[1], c[2])
}

/// Writes text into the frame. Without a background, the picture below shows through.
pub fn text(f: &mut Frame, x: i32, y: i32, s: &str, fg: Rgb, bg: Option<Rgb>) -> i32 {
    let mut x = x;
    let right = i32::from(f.size().width);
    for c in s.chars() {
        let w = i32::from(char_width(c));
        if x + w > right {
            break;
        }
        // Both halves must share one background.
        let back = bg.map(color).or_else(|| f.get(Vec2i::new(x, y)).map(|c| c.background)).unwrap_or(Color::Default);
        f.set(Vec2i::new(x, y), Cell { glyph: Some(c), foreground: color(fg), background: back });
        if w == 2 {
            f.set(Vec2i::new(x + 1, y), Cell { glyph: Some(Cell::WIDE_TAIL), foreground: color(fg), background: back });
        }
        x += w;
    }
    x
}

pub fn fill(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, bg: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            f.set(Vec2i::new(xx, yy), Cell { glyph: Some(' '), foreground: color(bg), background: color(bg) });
        }
    }
}
// ANCHOR_END: text

// ANCHOR: color
fn scale(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (f32::from(v) * k).clamp(0.0, 255.0) as u8)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t) as u8)
}

pub fn cell_color(g: &Grid, x: i32, y: i32, clock: u32) -> Rgb {
    let m = g.get(x, y);
    let Some(base) = g.color(x, y) else {
        // A faint wall pattern gives empty space some depth.
        let brick = x + (y / 6 % 2) * 6;
        let seam = y % 6 == 0 || brick % 12 == 0;
        let n = if seam { 0 } else { 1 + (((brick / 12).wrapping_mul(37) ^ (y / 6).wrapping_mul(23)) & 3) };
        return scale(ROCKS[g.zone][1], 0.85 + n as f32 * 0.08);
    };
    if m == Mat::Fire {
        // Fire varies by 60 per channel; spread that over a wider range of hues.
        let green = f32::from(m.info().color[1]);
        return mix([255, 226, 120], [222, 62, 20], ((f32::from(base[1]) - green) / 120.0 + 0.5).clamp(0.0, 1.0));
    }
    let mut v = 0.0;
    if matches!(m, Mat::Lava | Mat::Verdant | Mat::Acid) {
        v += ((x as f32 * 0.35 + clock as f32 * 0.05).sin() + (y as f32 * 0.5 - clock as f32 * 0.04).cos()) * 14.0;
    }
    // Lit top edges of solid ground.
    if m.blocks() && g.get(x, y - 1).is_open() {
        v += 20.0;
    }
    base.map(|b| (f32::from(b) + v).clamp(0.0, 255.0) as u8)
}
// ANCHOR_END: color

// ANCHOR: light
impl View {
    pub fn new() -> Self {
        Self { snap: true, ..Self::default() }
    }

    fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    /// Light is computed on 2x2 pixel blocks and spread with a few sweeps.
    fn relight(&mut self, g: &Grid, ox: i32, oy: i32, extra: &[(f32, f32, f32)]) {
        let (lw, lh) = ((self.w + 1) / 2, (self.h + 1) / 2);
        self.light.clear();
        self.light.resize((lw * lh) as usize, 0.0);
        let mut decay = vec![0.0f32; (lw * lh) as usize];
        for y in 0..lh {
            for x in 0..lw {
                let i = (y * lw + x) as usize;
                let (a, b) = (g.get(ox + x * 2, oy + y * 2), g.get(ox + x * 2 + 1, oy + y * 2 + 1));
                self.light[i] = a.info().glow.max(b.info().glow);
                let solid = |m: Mat| -> f32 { if m.blocks() { 0.15 } else { 0.019 } };
                decay[i] = solid(a).max(solid(b));
            }
        }
        for (x, y, l) in extra {
            let (x, y) = ((*x as i32 - ox) / 2, (*y as i32 - oy) / 2);
            if x >= 0 && y >= 0 && x < lw && y < lh {
                let i = (y * lw + x) as usize;
                self.light[i] = self.light[i].max(*l);
            }
        }
        for pass in 0..4 {
            let forward = pass % 2 == 0;
            for k in 0..lw * lh {
                let i = if forward { k } else { lw * lh - 1 - k };
                let (x, y) = (i % lw, i / lw);
                let s = if forward { -1 } else { 1 };
                let mut best = self.light[i as usize];
                for (dx, dy, cost) in [(s, 0, 1.0), (0, s, 1.0), (s, s, 1.41), (-s, s, 1.41)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < lw && ny < lh {
                        best = best.max(self.light[(ny * lw + nx) as usize] - decay[i as usize] * cost);
                    }
                }
                self.light[i as usize] = best;
            }
        }
    }
}
// ANCHOR_END: light

// ANCHOR: camera
/// Follows the player and turns the mouse position into a world position.
pub fn aim_camera(view: &mut View, g: &Grid, player: (f32, f32), look: (f32, f32)) {
    let (w, h) = (view.w as f32, view.h as f32);
    let lead = (((look.0 - player.0) * 0.18).clamp(-w * 0.14, w * 0.14), ((look.1 - player.1) * 0.18).clamp(-h * 0.14, h * 0.14));
    let clampf = |v: f32, room: f32| if room <= 0.0 { room / 2.0 } else { v.clamp(0.0, room) };
    let tx = clampf(player.0 + lead.0 - w / 2.0, g.w as f32 - w);
    let ty = clampf(player.1 + lead.1 - h / 2.0, g.h as f32 - h);
    if view.snap {
        view.cam = (tx, ty);
        view.snap = false;
    } else {
        view.cam.0 += (tx - view.cam.0) * 0.16;
        view.cam.1 += (ty - view.cam.1) * 0.16;
    }
}
// ANCHOR_END: camera

// ANCHOR: world
/// Draws the playfield into the rows above the HUD.
pub fn draw_world(ctx: &mut SystemContext) {
    let out = ctx.resource_mut::<OutputFrame>().unwrap();
    let view = ctx.resource_mut::<View>().unwrap();
    let g = ctx.resource_mut::<Grid>().unwrap();
    let fx = ctx.resource::<Fx>().unwrap();
    let run = ctx.resource::<Run>().unwrap();
    let ctl = ctx.resource::<Controls>().unwrap();
    let creatures = ctx.query::<&Creature>();
    let projs = ctx.query::<&Proj>();
    let items = ctx.query::<&Item>();
    view.clock = view.clock.wrapping_add(1);
    let clock = view.clock;
    let shake = |k: f32| ((clock as f32 * k).sin() * run.shake * 0.45).round() as i32;
    let (ox, oy) = (view.cam.0.round() as i32 + shake(1.9), view.cam.1.round() as i32 + shake(2.7));
    let (w, h) = (view.w, view.h);
    view.px.clear();
    view.px.resize((w * h) as usize, [0; 3]);

    // Light sources.
    let mut lamps: Vec<(f32, f32, f32)> = Vec::new();
    let mut hero = None;
    for (_, c) in creatures.iter() {
        let (x, y) = c.center();
        let l: f32 = match c.breed {
            Breed::Diver => {
                hero = Some((x, y));
                if run.has(Refit::Lamp) { 1.7 } else { 1.12 }
            }
            Breed::Moth => 0.6,
            Breed::Boiler => 1.1,
            Breed::Wisp | Breed::Jelly | Breed::Slug => 0.5,
            _ => 0.0,
        };
        lamps.push((x, y, if c.burn > 0 { l.max(0.8) } else { l }));
    }
    lamps.extend(projs.iter().map(|(_, p)| (p.x, p.y, 0.75)));
    lamps.extend(items.iter().map(|(_, i)| (i.x, i.y, if matches!(i.loot, Loot::Flame) { 1.2 } else { 0.5 })));
    lamps.extend(fx.sparks.iter().filter(|s| s.mat.is_none()).map(|s| (s.x, s.y, 0.45)));
    view.relight(g, ox, oy, &lamps);
    let lw = (w + 1) / 2;
// ANCHOR_END: world

// ANCHOR: compose
    for y in 0..h {
        for x in 0..w {
            let (gx, gy) = (ox + x, oy + y);
            if !g.inside(gx, gy) {
                continue;
            }
            let l = view.light[(y / 2 * lw + x / 2) as usize];
            let fog = g.fog_index(gx, gy);
            if l > 0.16 && !g.explored[fog] {
                g.explored[fog] = true;
            }
            let ambient = if g.explored[fog] { 0.34 } else { 0.03 };
            // Quantized steps keep the number of changed terminal cells low.
            let k = ((l.min(1.0) * 1.05).max(ambient) * 14.0).round() / 14.0;
            let mut c = scale(cell_color(g, gx, gy, clock), k);
            if l > 0.5 && g.get(gx, gy) == Mat::Air {
                c = mix(c, [120, 96, 60], (l - 0.5).min(0.5) * 0.12);
            }
            view.px[(y * w + x) as usize] = c;
        }
    }

    for (_, i) in items.iter() {
        draw_item(view, i, ox, oy, clock);
    }
    for (_, c) in creatures.iter() {
        draw_creature(view, c, ox, oy, clock, run.ending < 0);
    }
// ANCHOR_END: compose

// ANCHOR: effects
    // The nozzle in the diver's hands.
    if let Some((x, y)) = hero
        && run.ending >= 0
    {
        let (dx, dy) = (ctl.aim.0 - x, ctl.aim.1 - y);
        let l = dx.hypot(dy).max(0.01);
        for k in 2..=5 {
            let (px, py) = ((x + dx / l * k as f32).floor() as i32 - ox, (y + dy / l * k as f32).floor() as i32 - oy);
            view.put(px, py, if k == 5 { [255, 236, 170] } else { [170, 176, 190] });
        }
    }

    for (_, p) in projs.iter() {
        let c = match &p.ammo {
            Ammo::Player(s) => s.cart.info().color,
            Ammo::Spore => [210, 110, 220],
            Ammo::Rivet => [255, 120, 110],
            Ammo::Chill => [170, 240, 255],
            Ammo::Spit | Ammo::Orb => [255, 130, 40],
        };
        let (x, y) = (p.x.floor() as i32 - ox, p.y.floor() as i32 - oy);
        view.put((p.x - p.vx * 0.8) as i32 - ox, (p.y - p.vy * 0.8) as i32 - oy, scale(c, 0.55));
        view.put(x, y, mix(c, [255; 3], 0.45));
        let big = matches!(&p.ammo, Ammo::Player(s) if matches!(s.cart, Cart::Bomb | Cart::Acid | Cart::Magma | Cart::Seeker))
            || !matches!(p.ammo, Ammo::Player(_));
        if big {
            for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                view.put(x + dx, y + dy, c);
            }
        }
    }
    for (x, y, m) in g.debris() {
        view.put(x.floor() as i32 - ox, y.floor() as i32 - oy, m.info().color);
    }
    for s in &fx.sparks {
        let k = if s.mat.is_some() { 1.0 } else { (s.life as f32 / 12.0).min(1.0) };
        view.put(s.x.floor() as i32 - ox, s.y.floor() as i32 - oy, scale(s.color, 0.35 + 0.65 * k));
    }
    for (cells, t) in &fx.arcs {
        for (i, (x, y)) in cells.iter().enumerate() {
            if (i as u32 * 7 + clock * 5) % 11 < 3 + *t as u32 / 3 {
                view.put(x - ox, y - oy, [214, 214, 255]);
            }
        }
    }
    // Crosshair.
    let (ax, ay) = (ctl.aim.0.floor() as i32 - ox, ctl.aim.1.floor() as i32 - oy);
    for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        view.put(ax + dx, ay + dy, [240, 240, 220]);
    }
// ANCHOR_END: effects

// ANCHOR: halfblock
    for row in 0..h / 2 {
        for x in 0..w {
            let top = view.px[(row * 2 * w + x) as usize];
            let bottom = view.px[((row * 2 + 1) * w + x) as usize];
            out.frame.set(Vec2i::new(x, row), Cell { glyph: Some('▀'), foreground: color(top), background: color(bottom) });
        }
    }
}
// ANCHOR_END: halfblock

// ANCHOR: creature
fn draw_creature(view: &mut View, c: &Creature, ox: i32, oy: i32, clock: u32, dead: bool) {
    if c.is_player() && (dead || (c.grace > 0 && clock / 3 % 2 == 0)) {
        return;
    }
    let rows = c.breed.info().sprite;
    let (x0, y0) = (c.x.floor() as i32 - ox, c.y.floor() as i32 - oy);
    let step = c.walk as i32 % 2 == 1;
    for (y, row) in rows.iter().enumerate() {
        let n = row.len() as i32;
        for (x, ch) in row.chars().enumerate() {
            let Some(mut col) = palette(ch) else { continue };
            let mut x = x as i32;
            // Feet shuffle while walking.
            if y + 1 == rows.len() && step && !c.breed.info().flies {
                x = (x + 1) % n;
            }
            if c.face < 0.0 {
                x = n - 1 - x;
            }
            if c.flash > 0 {
                col = mix(col, [255; 3], 0.65);
            } else if c.chill > 0 {
                col = mix(col, [150, 220, 255], 0.45);
            } else if c.burn > 0 && clock / 4 % 2 == 0 {
                col = mix(col, [255, 130, 30], 0.5);
            } else if c.poison > 0 {
                col = mix(col, [170, 80, 190], 0.35);
            }
            view.put(x0 + x, y0 + y as i32, col);
        }
    }
    if !c.is_player() && c.hp < c.max && c.breed != Breed::Boiler {
        let w = c.size().0;
        let k = (c.hp.max(0.0) / c.max * w as f32).ceil() as i32;
        for i in 0..w {
            view.put(x0 + i, y0 - 2, if i < k { [230, 70, 60] } else { [60, 24, 24] });
        }
    }
}
// ANCHOR_END: creature

// ANCHOR: item
fn draw_item(view: &mut View, i: &Item, ox: i32, oy: i32, clock: u32) {
    let bob = if matches!(i.loot, Loot::Chest | Loot::Hatch | Loot::Repair) { 0.0 } else { (clock as f32 * 0.07 + i.x).sin() };
    let (x, y) = (i.x.floor() as i32 - ox, (i.y + bob).round() as i32 - oy);
    let (sprite, tint): (&[&str], Rgb) = match &i.loot {
        Loot::Cart(c) => (&[".#.", "#*#", "#*#", "###"], c.info().color),
        Loot::Nozzle(_) => (&["....#..", "#######", "##.#...", "#......"], [190, 200, 216]),
        Loot::Refit(_) => (&["..#..", ".#*#.", "#***#", ".#*#.", "..#.."], [255, 170, 80]),
        Loot::Chest => (&[".#####.", "#######", "###*###", "#######", "#######"], [176, 116, 58]),
        Loot::Core => (&[".#.#.", "#####", "##*##", ".###.", "..#.."], [255, 84, 96]),
        Loot::Repair => (&["..#..", "..#..", "##*##", "..#..", "..#.."], [96, 240, 150]),
        Loot::Hatch => (&["..#######..", ".#*******#.", "#*#######*#", "#*#.....#*#", "#*#.....#*#", "#*#.....#*#", "#*#.....#*#"], [120, 220, 230]),
        Loot::Flame => (&["...#...", "..#*#..", ".#***#.", "#*****#", "#*****#", ".#***#.", "..###.."], [255, 150, 60]),
    };
    let (sh, sw) = (sprite.len() as i32, sprite[0].len() as i32);
    for (dy, row) in sprite.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            let c = match ch {
                '#' => tint,
                '*' => mix(tint, [255; 3], 0.55 + 0.25 * (clock as f32 * 0.1).sin()),
                _ => continue,
            };
            view.put(x - sw / 2 + dx as i32, y + 3 - sh + dy as i32, c);
        }
    }
}
// ANCHOR_END: item

// ANCHOR: map
/// Shrinks the explored part of the level onto the whole screen.
pub fn draw_map(f: &mut Frame, g: &Grid, player: (f32, f32), hatch: Option<(f32, f32)>) {
    let (cols, rows) = (i32::from(f.size().width), i32::from(f.size().height));
    fill(f, 0, 0, cols, rows, [6, 8, 14]);
    let (pw, ph) = (cols - 4, (rows - 4) * 2);
    let k = (g.w as f32 / pw as f32).max(g.h as f32 / ph as f32);
    let (mw, mh) = ((g.w as f32 / k) as i32, (g.h as f32 / k) as i32);
    let (x0, y0) = ((cols - mw) / 2, 2);
    let at = |x: i32, y: i32| -> Rgb {
        let (gx, gy) = ((x as f32 * k) as i32, (y as f32 * k) as i32);
        let near = |p: (f32, f32)| (p.0 - gx as f32).abs().max((p.1 - gy as f32).abs()) < k * 1.1;
        if near(player) {
            return [255, 236, 130];
        }
        if hatch.is_some_and(near) {
            return [110, 240, 250];
        }
        if !g.inside(gx, gy) || !g.explored[g.fog_index(gx, gy)] {
            return [12, 14, 22];
        }
        scale(cell_color(g, gx, gy, 0), 0.9)
    };
    for y in 0..mh / 2 {
        for x in 0..mw {
            f.set(Vec2i::new(x0 + x, y0 + y), Cell { glyph: Some('▀'), foreground: color(at(x, y * 2)), background: color(at(x, y * 2 + 1)) });
        }
    }
    text(f, 2, 0, "探査図", [240, 230, 190], None);
    text(f, 12, 0, "黄: 自分  水色: 発見したハッチ  [M] 閉じる", [150, 160, 176], None);
}

/// Whether the hatch has been seen, so that the map may show it.
pub fn seen(g: &Grid, x: f32, y: f32) -> bool {
    debug_assert!(FOG > 0);
    g.explored[g.fog_index(x as i32, y as i32)]
}
// ANCHOR_END: map
