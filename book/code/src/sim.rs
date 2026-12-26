// ANCHOR: screen
//! Fixed-step gameplay systems: controls, creatures, projectiles, and chemistry on bodies.

use crate::{
    actors::*,
    grid::Grid,
    gun::{Cart, Fired, Nozzle, Shot},
    level::{self, Place},
    mat::{Kind, Mat},
    rng::Rng,
};
use clione::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Help,
    Play,
    Edit,
    Map,
    Pause,
    Dead,
    Win,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Shot,
    Heavy,
    Spray,
    Boom,
    Hit,
    Hurt,
    Glim,
    Take,
    Zap,
    Dry,
    Door,
    Kill,
    Roar,
    Win,
    Dead,
}
// ANCHOR_END: screen

// ANCHOR: controls
/// Logical input for the fixed-step systems, written once per tick.
#[derive(Default, Clone)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub fire: bool,
    pub spray: bool,
    pub suck: bool,
    /// Consumed by the simulation so that no press is lost or doubled.
    pub interact: bool,
    pub select: Option<usize>,
    pub cycle: i32,
    /// Aim target in world cells.
    pub aim: (f32, f32),
}

pub const TANK_CAP: u32 = 500;
pub const BAG: usize = 16;
pub const RACK: usize = 4;
// ANCHOR_END: controls

// ANCHOR: run
/// Everything that survives from one level to the next.
pub struct Run {
    pub seed: u64,
    pub place: Place,
    pub load: Option<Place>,
    pub glim: u32,
    pub nozzles: Vec<Nozzle>,
    pub active: usize,
    pub bag: Vec<Option<Cart>>,
    pub refits: Vec<Refit>,
    pub tank: Option<(Mat, u32)>,
    pub fuel: f32,
    pub kills: u32,
    pub score: u32,
    pub steps: u64,
    pub notes: Vec<(String, i32)>,
    pub killer: &'static str,
    pub shake: f32,
    pub ending: i32,
    pub boss: Option<(f32, f32)>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        let mut bag = vec![None; BAG];
        bag[0] = Some(Cart::Haste);
        let mut drill = Nozzle::new("削岩筒", 3, &[Cart::Drill]);
        drill.delay = 5;
        drill.reload = 8;
        let mut spark = Nozzle::new("支給噴射管", 3, &[Cart::Spark, Cart::Spark]);
        spark.delay = 7;
        spark.reload = 16;
        Self {
            seed,
            place: Place::Depth(0),
            load: Some(Place::Depth(0)),
            glim: 0,
            nozzles: vec![spark, drill],
            active: 0,
            bag,
            refits: vec![],
            tank: Some((Mat::Water, 250)),
            fuel: 100.0,
            kills: 0,
            score: 0,
            steps: 0,
            notes: vec![],
            killer: "事故",
            shake: 0.0,
            ending: 0,
            boss: None,
        }
    }
    pub fn has(&self, r: Refit) -> bool {
        self.refits.contains(&r)
    }
    pub fn fuel_max(&self) -> f32 {
        if self.has(Refit::FuelTank) {
            200.0
        } else {
            100.0
        }
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.notes.push((s.into(), 240));
        if self.notes.len() > 4 {
            self.notes.remove(0);
        }
    }
    pub fn final_score(&self) -> u32 {
        self.score + self.glim + self.place.tier() as u32 * 500
    }
}
// ANCHOR_END: run

// ANCHOR: fx
/// Short-lived effects and queues shared between systems.
#[derive(Default)]
pub struct Fx {
    pub sparks: Vec<Spark>,
    pub blasts: Vec<Blast>,
    /// Lightning: cells and remaining steps.
    pub arcs: Vec<(Vec<(i32, i32)>, i32)>,
    pub cues: Vec<Cue>,
}

impl Fx {
    pub fn puff(&mut self, rng: &mut Rng, x: f32, y: f32, n: usize, color: [u8; 3], speed: f32) {
        for _ in 0..n {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let v = rng.range(0.2, 1.0) * speed;
            self.push(Spark {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v,
                life: rng.int(8, 26),
                age: 0,
                color,
                mat: None,
                from_player: false,
            });
        }
    }
    pub fn fling(&mut self, x: f32, y: f32, vx: f32, vy: f32, m: Mat, from_player: bool) {
        self.push(Spark {
            x,
            y,
            vx,
            vy,
            life: 240,
            age: 0,
            color: m.info().color,
            mat: Some(m),
            from_player,
        });
    }
    fn push(&mut self, s: Spark) {
        if self.sparks.len() < 2500 {
            self.sparks.push(s);
        }
    }
}
// ANCHOR_END: fx

// ANCHOR: install
/// Systems on this list run in `FixedUpdate`, in this order.
pub fn install(app: &mut App) {
    app.insert_resource(Grid::new(64, 64, 0, 1))
        .insert_resource(Run::new(1))
        .insert_resource(Fx::default())
        .insert_resource(Controls::default())
        .init_state(Screen::Title);
    app.add_systems(ScheduleStage::FixedUpdate, load_level)
        .add_systems(ScheduleStage::FixedUpdate, drive_player)
        .add_systems(ScheduleStage::FixedUpdate, drive_foes)
        .add_systems(ScheduleStage::FixedUpdate, fly_projectiles)
        .add_systems(ScheduleStage::FixedUpdate, detonate)
        .add_systems(ScheduleStage::FixedUpdate, fly_sparks)
        .add_systems(ScheduleStage::FixedUpdate, soak_creatures)
        .add_systems(ScheduleStage::FixedUpdate, finish_run)
        .add_systems(ScheduleStage::FixedUpdate, settle_items)
        .add_systems(ScheduleStage::FixedUpdate, step_grid);
}

fn running(ctx: &mut SystemContext) -> bool {
    *ctx.resource::<State<Screen>>().unwrap().get() == Screen::Play
}
// ANCHOR_END: install

// ANCHOR: load
fn load_level(world: &mut World) {
    let Some(place) = world.resource_mut::<Run>().unwrap().load.take() else {
        return;
    };
    for e in world
        .entities_with::<Proj>()
        .into_iter()
        .chain(world.entities_with::<Item>())
    {
        world.despawn(e);
    }
    let mut hero = None;
    for e in world.entities_with::<Creature>() {
        if world.get::<Creature>(e).unwrap().is_player()
            && world.resource::<Run>().unwrap().steps > 0
        {
            hero = Some(e);
        } else {
            world.despawn(e);
        }
    }
    let seed = world.resource::<Run>().unwrap().seed;
    let lvl = level::build(place, seed);
    let e = hero.unwrap_or_else(|| {
        let e = world.spawn();
        world.insert(e, Creature::new(Breed::Diver, 0.0, 0.0));
        e
    });
    let c = world.get_mut::<Creature>(e).unwrap();
    (c.x, c.y, c.vx, c.vy) = (lvl.start.0, lvl.start.1, 0.0, 0.0);
    (c.burn, c.poison, c.chill, c.grace) = (0, 0, 0, 60);
    for (b, x, y) in lvl.foes {
        let e = world.spawn();
        let mut c = Creature::new(b, x, y);
        c.t = (e_hash(x, y) % 90) as i32;
        world.insert(e, c);
    }
    for i in lvl.items {
        let e = world.spawn();
        world.insert(e, i);
    }
    world.insert_resource(lvl.grid);
    *world.resource_mut::<Fx>().unwrap() = Fx::default();
    let run = world.resource_mut::<Run>().unwrap();
    run.place = place;
    run.boss = None;
    run.steps += 1;
    run.note(place.name());
    if place == Place::Arena {
        run.note("水を浴びせれば大釜は脆くなる");
    }
}
// ANCHOR_END: load

// ANCHOR: helpers
fn e_hash(x: f32, y: f32) -> u32 {
    (x as u32).wrapping_mul(7919) ^ (y as u32).wrapping_mul(104_729)
}

fn hurt(c: &mut Creature, dmg: f32) {
    c.hp -= dmg;
    c.flash = c.flash.max(5);
    c.alert = true;
}
// ANCHOR_END: helpers

// ANCHOR: player
fn drive_player(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let ctl = ctx.resource_mut::<Controls>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    let mut items = ctx.query_mut::<&mut Item>();
    let Some((_, c)) = creatures.iter_mut().find(|(_, c)| c.is_player()) else {
        return;
    };
    if run.ending < 0 {
        return;
    }

    run.steps += 1;
    run.shake = (run.shake - 0.25).max(0.0);
    for n in &mut run.notes {
        n.1 -= 1;
    }
    run.notes.retain(|n| n.1 > 0);

    // Movement: ground run, jet, and swimming.
    let top = 0.95 * if run.has(Refit::Servo) { 1.25 } else { 1.0 };
    let dir = f32::from(ctl.right as i8 - ctl.left as i8);
    let grip = if c.grounded { 0.22 } else { 0.1 };
    c.vx += (dir * top - c.vx) * grip;
    if dir != 0.0 {
        c.walk += 0.16;
    }
    let max = run.fuel_max();
    if ctl.up && run.fuel > 0.0 {
        if c.grounded {
            c.vy = -0.75;
        }
        c.vy = (c.vy - 0.125).max(-1.15);
        if !c.submerged {
            run.fuel -= 0.95;
        }
        let r = &mut grid.rng;
        fx.sparks.push(Spark {
            x: c.x + 2.0 + r.range(-1.0, 1.5),
            y: c.y + 7.0,
            vx: c.vx * 0.3 + r.range(-0.25, 0.25),
            vy: r.range(0.5, 1.2),
            life: r.int(5, 13),
            age: 0,
            color: [130, 220, 255],
            mat: None,
            from_player: true,
        });
    } else if c.grounded {
        run.fuel = (run.fuel + 3.2).min(max);
    } else {
        run.fuel = (run.fuel + if c.submerged { 1.5 } else { 0.22 }).min(max);
    }
    run.fuel = run.fuel.max(0.0);
    c.vy = (c.vy + if c.submerged { 0.02 } else { 0.062 }).min(if c.submerged { 0.5 } else { 2.2 });
    c.slide(grid);

    let (cx, cy) = c.center();
    let (ax, ay) = (ctl.aim.0 - cx, ctl.aim.1 - cy);
    let len = ax.hypot(ay).max(0.01);
    let (ux, uy) = (ax / len, ay / len);
    c.face = if ux < 0.0 { -1.0 } else { 1.0 };
// ANCHOR_END: player

// ANCHOR: glim
    // Glim is money: absorb it on touch.
    let reach = if run.has(Refit::Magnet) { 14 } else { 2 };
    let mut got = 0;
    for y in c.y as i32 - reach..=c.y as i32 + 6 + reach {
        for x in c.x as i32 - reach..=c.x as i32 + 4 + reach {
            if grid.get(x, y) == Mat::Glim {
                grid.set(x, y, Mat::Air);
                got += 1;
            }
        }
    }
    if got > 0 {
        run.glim += got;
        fx.cues.push(Cue::Glim);
    }
// ANCHOR_END: glim

// ANCHOR: tank
    // Tank: draw liquid in, or spray it out.
    if ctl.suck {
        let d = len.min(20.0);
        let (tx, ty) = ((cx + ux * d) as i32, (cy + uy * d) as i32);
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                let m = grid.get(tx + dx, ty + dy);
                if m.kind() != Kind::Liquid || dx * dx + dy * dy > 10 || grid.rng.chance(0.5) {
                    continue;
                }
                let have = run.tank.filter(|t| t.1 > 0);
                let n = match have {
                    None => 0,
                    Some((k, n)) if k == m && n < TANK_CAP => n,
                    _ => continue,
                };
                run.tank = Some((m, n + 1));
                grid.set(tx + dx, ty + dy, Mat::Air);
            }
        }
    } else if ctl.spray
        && let Some((m, n)) = run.tank
    {
        let k = n.min(3);
        for _ in 0..k {
            let v = grid.rng.range(1.7, 2.3);
            let s = grid.rng.range(-0.12, 0.12);
            fx.fling(
                cx + ux * 5.0,
                cy + uy * 5.0,
                ux * v - uy * s,
                uy * v + ux * s,
                m,
                true,
            );
        }
        run.tank = (n > k).then_some((m, n - k));
        if run.steps.is_multiple_of(6) && k > 0 {
            fx.cues.push(Cue::Spray);
        }
    }
// ANCHOR_END: tank

// ANCHOR: weapons
    // Weapons.
    if let Some(i) = ctl.select.take()
        && i < run.nozzles.len()
    {
        run.active = i;
    }
    let count = run.nozzles.len();
    if ctl.cycle != 0 && count > 0 {
        run.active = (run.active as i32 + ctl.cycle).rem_euclid(count as i32) as usize;
        ctl.cycle = 0;
    }
    let boost = if run.has(Refit::Furnace) { 1.6 } else { 1.0 };
    for n in &mut run.nozzles {
        n.tick(boost);
    }
    if ctl.fire && !run.nozzles.is_empty() {
        let n = &mut run.nozzles[run.active];
        let spread = n.spread;
        match n.fire() {
            Fired::Nothing => {}
            Fired::Starved => fx.cues.push(Cue::Dry),
            Fired::Shots(shots) => {
                let many = shots.len();
                let heavy = shots.iter().any(|s| s.cart.info().cost > 12.0);
                let jet = shots
                    .iter()
                    .all(|s| s.cart.jet().is_some() || s.cart == Cart::Flame);
                fx.cues.push(if jet {
                    Cue::Spray
                } else if heavy {
                    Cue::Heavy
                } else {
                    Cue::Shot
                });
                // Start at the muzzle unless it pokes into a wall.
                let k = (0..=5)
                    .rev()
                    .map(|k| k as f32)
                    .find(|k| !grid.blocks((cx + ux * k) as i32, (cy + uy * k) as i32));
                let k = k.unwrap_or(0.0);
                for (i, s) in shots.into_iter().enumerate() {
                    let fan = (i as f32 - (many as f32 - 1.0) / 2.0) * 0.1;
                    let a = uy.atan2(ux) + fan + grid.rng.range(-1.0, 1.0) * spread;
                    launch(ctx, grid, fx, s, cx + ux * k, cy + uy * k, a);
                }
            }
        }
    }
// ANCHOR_END: weapons

// ANCHOR: interact
    // Interaction with the nearest item.
    let use_it = std::mem::take(&mut ctl.interact);
    if !use_it {
        return;
    }
    let near = items
        .iter_mut()
        .map(|(e, i)| ((i.x - cx).hypot(i.y - cy), e))
        .filter(|(d, _)| *d < 11.0)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, target)) = near else { return };
    let mut chosen_refit = false;
    for (e, item) in items.iter_mut().filter(|(e, _)| *e == target) {
        if run.glim < item.price {
            run.note(format!("燐砂が足りない({} 必要)", item.price));
            fx.cues.push(Cue::Dry);
            return;
        }
        let taken = match &item.loot {
            Loot::Cart(k) => match run.bag.iter().position(Option::is_none) {
                Some(i) => {
                    run.bag[i] = Some(*k);
                    run.note(format!("{} を入手 [Tab]で装填", k.info().name));
                    true
                }
                None => {
                    run.note("カートリッジ袋が一杯だ");
                    false
                }
            },
            Loot::Nozzle(n) => {
                if run.nozzles.len() < RACK {
                    run.nozzles.push((**n).clone());
                    run.active = run.nozzles.len() - 1;
                    run.note(format!("{} を入手", n.name));
                } else {
                    // Swap with the one in hand, which stays behind for free.
                    let old = std::mem::replace(&mut run.nozzles[run.active], (**n).clone());
                    run.note(format!("{} と交換した", old.name));
                    let left = ctx.spawn();
                    ctx.commands().insert(
                        left,
                        Item {
                            loot: Loot::Nozzle(Box::new(old)),
                            x: item.x,
                            y: item.y,
                            vy: 0.0,
                            price: 0,
                        },
                    );
                }
                true
            }
            Loot::Refit(r) => {
                run.refits.push(*r);
                if *r == Refit::Armor {
                    c.max += 40.0;
                    c.hp += 40.0;
                }
                run.note(format!("改造: {}", r.text().0));
                chosen_refit = true;
                true
            }
            Loot::Chest => {
                for _ in 0..grid.rng.int(25, 60) {
                    let (vx, vy) = (grid.rng.range(-0.7, 0.7), grid.rng.range(-1.6, -0.6));
                    fx.fling(item.x, item.y - 2.0, vx, vy, Mat::Glim, false);
                }
                for i in 0..2 {
                    let k = Cart::random(&mut grid.rng, run.place.tier() + 1);
                    let left = ctx.spawn();
                    ctx.commands().insert(
                        left,
                        Item {
                            loot: Loot::Cart(k),
                            x: item.x - 4.0 + 8.0 * i as f32,
                            y: item.y - 2.0,
                            vy: -0.8,
                            price: 0,
                        },
                    );
                }
                true
            }
            Loot::Core => {
                c.max += 20.0;
                c.hp = (c.hp + 50.0).min(c.max);
                run.note("動力核: 最大耐久 +20");
                true
            }
            Loot::Repair => {
                c.hp = c.max;
                run.note("耐久を全回復した");
                true
            }
            Loot::Hatch => {
                run.load = Some(run.place.next());
                fx.cues.push(Cue::Door);
                return;
            }
            Loot::Flame => {
                run.score += 2000;
                run.ending = 1;
                fx.cues.push(Cue::Win);
                true
            }
        };
        if taken {
            run.glim -= item.price;
            fx.cues.push(Cue::Take);
            fx.puff(&mut grid.rng, item.x, item.y, 12, [255, 240, 170], 0.9);
            ctx.commands().despawn(e);
        }
    }
    if chosen_refit {
        // Only one refit per workshop.
        for (e, i) in items.iter_mut() {
            if matches!(i.loot, Loot::Refit(_)) {
                ctx.commands().despawn(e);
            }
        }
    }
}
// ANCHOR_END: interact

// ANCHOR: launch
/// Spawns a player shot travelling at angle `a`.
fn launch(ctx: &mut SystemContext, grid: &mut Grid, fx: &mut Fx, s: Shot, x: f32, y: f32, a: f32) {
    if let Some(m) = s.cart.jet() {
        for _ in 0..(4.0 * s.mods.dmg) as i32 {
            let v = grid.rng.range(1.7, 2.4) * s.mods.speed;
            let b = a + grid.rng.range(-0.09, 0.09);
            fx.fling(x, y, b.cos() * v, b.sin() * v, m, true);
        }
        for p in s.payload {
            launch(ctx, grid, fx, p, x, y, a);
        }
        return;
    }
    let (v, life, dmg, bounce) = match s.cart {
        Cart::Drill => (2.6, 9, 3.0, 0),
        Cart::Bomb => (1.7, 200, 14.0, 0),
        Cart::Acid => (1.8, 160, 8.0, 0),
        Cart::Flame => (1.9, 20, 2.2, 0),
        Cart::Frost => (2.4, 90, 7.0, 0),
        Cart::Arc => (4.0, 40, 14.0, 0),
        Cart::Bounce => (2.2, 170, 7.0, 6),
        Cart::Seeker => (1.4, 170, 9.0, 0),
        Cart::Magma => (1.5, 200, 14.0, 0),
        Cart::Warp => (3.0, 60, 2.0, 0),
        _ => (2.8, 75, 7.0, 0),
    };
    let v = v * s.mods.speed;
    let p = Proj {
        x,
        y,
        vx: a.cos() * v,
        vy: a.sin() * v,
        life,
        age: 0,
        dmg: dmg * s.mods.dmg,
        bounce: bounce + s.mods.bounce,
        dig: if s.cart == Cart::Drill {
            16
        } else if s.mods.bore {
            14
        } else {
            0
        },
        dead: false,
        rest: 0,
        ammo: Ammo::Player(s),
    };
    let e = ctx.spawn();
    ctx.commands().insert(e, p);
}
// ANCHOR_END: launch

// ANCHOR: foes
fn drive_foes(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    let Some((px, py)) = creatures
        .iter_mut()
        .find(|(_, c)| c.is_player())
        .map(|(_, c)| c.center())
    else {
        return;
    };
    let mut shots: Vec<(Ammo, f32, f32, f32, f32, f32)> = Vec::new();
    let mut touch: Vec<(f32, &'static str, f32)> = Vec::new();
    let mut brood = Vec::new();
    let head_count = creatures.iter_mut().count();

    for (_, c) in creatures.iter_mut().filter(|(_, c)| !c.is_player()) {
        let (cx, cy) = c.center();
        let (dx, dy) = (px - cx, py - cy);
        let dist = dx.hypot(dy).max(0.1);
        if dist > 190.0 && c.breed != Breed::Boiler {
            continue;
        }
        let info = c.breed.info();
        c.t += 1;
        let sees = dist < 95.0 && grid.sees(cx, cy, px, py);
        if sees {
            c.alert = true;
        } else if c.t % 400 == 0 {
            c.alert = false;
        }
        let (ux, uy) = (dx / dist, dy / dist);
        let sp = info.speed;
        c.face = if dx < 0.0 { -1.0 } else { 1.0 };
        let mut fire_at = |a: Ammo, v: f32, dmg: f32, lift: f32| {
            shots.push((a, cx + ux * 5.0, cy + uy * 4.0, ux * v, uy * v - lift, dmg))
        };
        match c.breed {
            Breed::Diver => {}
            Breed::Crab | Breed::Keg => {
                let hunt = c.alert && dist < 110.0;
                let want = if hunt {
                    ux.signum() * sp
                } else {
                    ((c.t / 130 % 3) - 1) as f32 * sp * 0.5
                };
                c.vx += (want - c.vx) * 0.12;
                if c.grounded
                    && hunt
                    && ((c.vx.abs() < 0.05 && want != 0.0)
                        || (dist < 34.0 && c.t % 70 == 0)
                        || (dy < -14.0 && c.t % 90 == 0))
                {
                    c.vy = -1.45;
                    c.vx = ux.signum() * sp * 1.7;
                }
                if c.breed == Breed::Keg && dist < 9.0 {
                    c.hp = 0.0;
                }
            }
            Breed::Stalk => {
                if sees && c.t % 100 == 0 {
                    fire_at(Ammo::Spore, (dist * 0.021).clamp(0.7, 1.7), 9.0, 0.75);
                }
            }
            Breed::Slug => {
                let want = if c.alert { ux.signum() * sp } else { 0.0 };
                c.vx += (want - c.vx) * 0.1;
                if c.t % 9 == 0 {
                    let (x, y) = (cx as i32, (c.y + info.h as f32 - 1.0) as i32);
                    if grid.get(x, y) == Mat::Air {
                        grid.set(x, y, Mat::Fire);
                    }
                }
                if sees && c.t % 130 == 0 {
                    fire_at(Ammo::Spit, (dist * 0.02).clamp(0.9, 1.8), 10.0, 0.6);
                }
            }
// ANCHOR_END: foes
// ANCHOR: foes_fly
            Breed::Moth => {
                let w = (c.t as f32 * 0.09).sin() * 0.5;
                let (tx, ty) = if c.alert {
                    (ux * sp, uy * sp + w)
                } else {
                    ((c.t as f32 * 0.02).sin() * 0.3, w * 0.5)
                };
                c.vx += (tx - c.vx) * 0.07;
                c.vy += (ty - c.vy) * 0.07;
            }
            Breed::Jelly => {
                let pulse = if c.t % 60 < 24 { 1.7 } else { 0.4 };
                let k = if c.alert { sp * pulse } else { 0.0 };
                c.vx += (ux * k - c.vx) * 0.06;
                c.vy += ((py - 16.0 - cy).signum() * k * 0.8 - c.vy) * 0.06;
                if c.alert && c.t % 14 == 0 {
                    fx.fling(cx, c.y + 6.0, 0.0, 0.2, Mat::Acid, false);
                }
            }
            Breed::Drone => {
                let k = if !c.alert {
                    0.0
                } else if dist > 48.0 || !sees {
                    sp
                } else if dist < 34.0 {
                    -sp
                } else {
                    0.0
                };
                let bob = (c.t as f32 * 0.05).sin() * 0.25;
                c.vx += (ux * k - c.vx) * 0.06;
                c.vy += (uy * k + bob - c.vy) * 0.06;
                if sees && c.t % 85 == 60 {
                    fx.puff(
                        &mut grid.rng,
                        cx + ux * 5.0,
                        cy + uy * 3.0,
                        5,
                        [255, 90, 80],
                        0.4,
                    );
                }
                if sees && matches!(c.t % 85, 80 | 0) {
                    fire_at(Ammo::Rivet, 2.0, 8.0, 0.0);
                }
            }
            Breed::Wisp => {
                let swirl = (c.t as f32 * 0.03).sin();
                let k = if c.alert {
                    if dist > 38.0 { sp } else { -sp * 0.4 }
                } else {
                    0.0
                };
                c.vx += (ux * k - uy * swirl * 0.5 - c.vx) * 0.06;
                c.vy += (uy * k + ux * swirl * 0.5 - c.vy) * 0.06;
                if sees && c.t % 95 == 0 {
                    fire_at(Ammo::Chill, 1.6, 7.0, 0.0);
                }
            }
            Breed::Borer => {
                if c.alert || dist < 70.0 {
                    let k = if c.t % 160 < 100 { sp } else { sp * 1.7 };
                    c.vx += (ux * k - c.vx) * 0.045;
                    c.vy += (uy * k - c.vy) * 0.045;
                    let (x, y) = ((cx + c.vx * 3.0) as i32, (cy + c.vy * 3.0) as i32);
                    for oy in -3i32..=3 {
                        for ox in -3i32..=3 {
                            let m = grid.get(x + ox, y + oy);
                            if m.blocks() && m.info().hard <= 20 && ox * ox + oy * oy <= 12 {
                                let to = if grid.rng.chance(0.06) {
                                    Mat::Rubble
                                } else {
                                    Mat::Air
                                };
                                grid.set(x + ox, y + oy, to);
                            }
                        }
                    }
                } else {
                    c.vx *= 0.9;
                    c.vy *= 0.9;
                }
            }
// ANCHOR_END: foes_fly
// ANCHOR: boss
            Breed::Boiler => {
                run.boss = Some((c.hp.max(0.0), c.max));
                let rage = 1.0 - c.hp / c.max;
                if c.phase == 0 {
                    c.phase = 1;
                    run.shake = 5.0;
                    fx.cues.push(Cue::Roar);
                }
                if c.phase == 1 && rage > 0.5 {
                    c.phase = 2;
                    c.t = 0;
                    run.shake = 6.0;
                    run.note("大釜が過熱している!");
                    fx.cues.push(Cue::Roar);
                }
                // Hover beside the diver, and dash in now and then.
                let cycle = c.t % 480;
                let (tx, ty) = (
                    px + (c.t as f32 * 0.011).sin() * 58.0,
                    (py - 26.0 + (c.t as f32 * 0.03).sin() * 9.0).max(54.0),
                );
                let k = sp * (1.0 + rage * 0.7);
                let (want_x, want_y) = if (380..430).contains(&cycle) {
                    (ux * k * 3.6, uy * k * 2.8)
                } else {
                    (
                        ((tx - cx) * 0.04).clamp(-k, k),
                        ((ty - cy) * 0.04).clamp(-k, k),
                    )
                };
                c.vx += (want_x - c.vx) * 0.05;
                c.vy += (want_y - c.vy) * 0.05;
                if cycle == 350 {
                    fx.cues.push(Cue::Roar);
                    fx.puff(&mut grid.rng, cx, cy, 40, [255, 120, 60], 1.6);
                }
                // Whatever it ploughs through breaks.
                if cycle % 4 == 0 {
                    grid.dig(cx as i32, cy as i32, 13, 48.0, (c.vx, -0.3));
                }
                let gap = if c.phase == 2 { 62 } else { 95 };
                if cycle < 330 && c.t % gap == 0 {
                    match c.t / gap % 3 {
                        0 => {
                            let n = if c.phase == 2 { 16 } else { 11 };
                            for i in 0..n {
                                let a = (i as f32 + 0.3 * (c.t % 7) as f32) / n as f32
                                    * std::f32::consts::TAU;
                                shots.push((
                                    Ammo::Orb,
                                    cx,
                                    cy,
                                    a.cos() * 1.05,
                                    a.sin() * 1.05,
                                    10.0,
                                ));
                            }
                        }
                        1 => {
                            for i in -2..=2 {
                                shots.push((
                                    Ammo::Spit,
                                    cx,
                                    cy + 5.0,
                                    ux * 1.2 + i as f32 * 0.32,
                                    -0.9,
                                    11.0,
                                ));
                            }
                        }
                        _ => {
                            for i in -1..=1 {
                                let a = uy.atan2(ux) + i as f32 * 0.2;
                                shots.push((
                                    Ammo::Rivet,
                                    cx,
                                    cy,
                                    a.cos() * 2.1,
                                    a.sin() * 2.1,
                                    11.0,
                                ));
                            }
                        }
                    }
                }
                if c.t % 620 == 300 && head_count < 7 {
                    let kind = if c.phase == 2 {
                        Breed::Slug
                    } else {
                        Breed::Moth
                    };
                    brood.push((kind, cx - 12.0, cy + 10.0));
                    brood.push((kind, cx + 8.0, cy + 10.0));
                }
            }
        }
// ANCHOR_END: boss
// ANCHOR: foes_end
        if c.submerged && info.flies && c.breed != Breed::Boiler {
            c.vy -= 0.02;
        }
        if !info.flies {
            c.vy = (c.vy + if c.submerged { 0.02 } else { 0.065 }).min(2.0);
        }
        c.walk += c.vx.abs() * 0.2;
        c.slide(grid);

        if info.touch > 0.0 && c.hp > 0.0 && c.contains(px, py, 3.0) {
            touch.push((info.touch, info.name, ux.signum()));
        }
    }

    if let Some((_, c)) = creatures.iter_mut().find(|(_, c)| c.is_player())
        && c.grace == 0
        && let Some((dmg, name, dir)) = touch.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))
    {
        hurt(c, dmg);
        c.grace = 45;
        c.vx = dir * 1.3;
        c.vy = -0.7;
        run.killer = name;
        run.shake = 2.5;
        fx.cues.push(Cue::Hurt);
    }
    for (ammo, x, y, vx, vy, dmg) in shots {
        let e = ctx.spawn();
        ctx.commands().insert(
            e,
            Proj {
                ammo,
                x,
                y,
                vx,
                vy,
                life: 260,
                age: 0,
                dmg,
                bounce: 0,
                dig: 0,
                dead: false,
                rest: 0,
            },
        );
    }
    for (b, x, y) in brood {
        let e = ctx.spawn();
        let mut c = Creature::new(b, x, y);
        c.alert = true;
        ctx.commands().insert(e, c);
    }
}
// ANCHOR_END: foes_end

// ANCHOR: projectiles
fn fly_projectiles(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    let mut projs = ctx.query_mut::<&mut Proj>();
    let mut released: Vec<(Shot, f32, f32, f32)> = Vec::new();
    let mut warp = None;

    for (e, p) in projs.iter_mut() {
        p.age += 1;
        p.life -= 1;
        p.rest = (p.rest - 1).max(0);
        let (gravity, homing) = match &p.ammo {
            Ammo::Player(s) => (
                match s.cart {
                    Cart::Bomb | Cart::Acid | Cart::Magma => 0.035,
                    Cart::Bounce => 0.012,
                    _ => 0.0,
                },
                s.mods.homing || s.cart == Cart::Seeker,
            ),
            Ammo::Spore | Ammo::Spit => (0.03, false),
            _ => (0.0, false),
        };
        p.vy += gravity;
        if homing {
            let near = creatures
                .iter_mut()
                .filter(|(_, c)| !c.is_player() && c.hp > 0.0)
                .map(|(_, c)| c.center())
                .map(|(x, y)| ((x - p.x).hypot(y - p.y), x, y))
                .filter(|t| t.0 < 80.0)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, x, y)) = near {
                let v = p.vx.hypot(p.vy);
                p.vx += (x - p.x) / d.max(1.0) * v * 0.13;
                p.vy += (y - p.y) / d.max(1.0) * v * 0.13;
                let k = v / p.vx.hypot(p.vy).max(0.01);
                p.vx *= k;
                p.vy *= k;
            }
        }
// ANCHOR_END: projectiles
// ANCHOR: trail
        if let Ammo::Player(Shot { mods, .. }) = &p.ammo
            && let Some(m) = mods.trail
            && grid.get(p.x as i32, p.y as i32) == Mat::Air
            && p.age > 3
        {
            grid.set(p.x as i32, p.y as i32, m);
        }
// ANCHOR_END: trail

// ANCHOR: collide
        let speed = p.vx.hypot(p.vy);
        let n = speed.ceil().max(1.0);
        let mut hit = false;
        for _ in 0..n as i32 {
            let (ox, oy) = (p.x, p.y);
            p.x += p.vx / n;
            p.y += p.vy / n;
            let (ix, iy) = (p.x.floor() as i32, p.y.floor() as i32);
            let m = grid.get(ix, iy);
            if m.blocks() {
                if p.dig > 0 && m != Mat::Bedrock {
                    // Bite a hole and lose some of the digging budget.
                    let r = if matches!(&p.ammo, Ammo::Player(s) if s.cart == Cart::Drill) {
                        4
                    } else {
                        3
                    };
                    grid.dig(ix, iy, r, 62.0, (-p.vx * 0.15, 0.0));
                    p.dig -= r;
                    if grid.blocks(ix, iy) {
                        p.dig = 0;
                    }
                    continue;
                }
                if p.bounce > 0 {
                    p.bounce -= 1;
                    let bx = grid.blocks(p.x.floor() as i32, oy.floor() as i32);
                    let by = grid.blocks(ox.floor() as i32, p.y.floor() as i32);
                    if bx || !by {
                        p.vx = -p.vx;
                    }
                    if by || !bx {
                        p.vy = -p.vy;
                    }
                    (p.x, p.y) = (ox, oy);
                    continue;
                }
                (p.x, p.y) = (ox, oy);
                hit = true;
                break;
            }
            // Fire-carrying shots ignite what they pass through.
            if m.info().burn > 0
                && matches!(&p.ammo, Ammo::Player(s) if matches!(s.cart, Cart::Spark | Cart::Flame | Cart::Bomb | Cart::Magma))
            {
                grid.ignite(ix, iy);
            }
            if p.rest > 0 {
                continue;
            }
            let friendly = matches!(p.ammo, Ammo::Player(_));
            let body = creatures.iter_mut().map(|(_, c)| c).find(|c| {
                c.is_player() != friendly
                    && c.hp > 0.0
                    && c.contains(p.x, p.y, 0.6)
                    && (friendly || c.grace == 0)
            });
            if let Some(c) = body {
                let mut dmg = p.dmg;
                match &p.ammo {
                    Ammo::Player(s) => {
                        match s.cart {
                            Cart::Flame if !c.breed.fireproof() => c.burn = c.burn.max(100),
                            Cart::Flame => dmg *= 0.2,
                            Cart::Frost => {
                                c.chill = c.chill.max(170);
                                if c.breed.fireproof() {
                                    dmg *= 2.2;
                                }
                            }
                            Cart::Arc if c.wet > 0 => dmg *= 1.8,
                            _ => {}
                        }
                        fx.cues.push(Cue::Hit);
                    }
                    other => {
                        run.killer = match other {
                            Ammo::Spore => "噴き茸の胞子",
                            Ammo::Rivet => "鋲",
                            Ammo::Chill => "凍てつく弾",
                            Ammo::Spit => "溶岩の飛沫",
                            _ => "大釜の火球",
                        };
                        match other {
                            Ammo::Spore => c.poison = c.poison.max(150),
                            Ammo::Chill => {
                                c.chill =
                                    c.chill.max(if run.has(Refit::Insulator) { 25 } else { 90 })
                            }
                            _ => {}
                        }
                        c.grace = 14;
                        run.shake = 1.5;
                        fx.cues.push(Cue::Hurt);
                    }
                }
                hurt(c, dmg);
                if c.breed != Breed::Boiler {
                    c.vx += p.vx * 0.14;
                    c.vy += p.vy * 0.14;
                }
                let color = c.breed.info().blood.info().color;
                fx.puff(&mut grid.rng, p.x, p.y, 5, color, 0.9);
                if friendly && p.dig > 0 {
                    p.rest = 10;
                    continue;
                }
                hit = true;
                break;
            }
        }
// ANCHOR_END: collide
// ANCHOR: impact
        if grid.get(p.x as i32, p.y as i32).kind() == Kind::Liquid {
            p.vx *= 0.96;
            p.vy *= 0.96;
        }
        if !(hit || p.life <= 0) || p.dead {
            continue;
        }
        p.dead = true;
        ctx.commands().despawn(e);
        let (x, y) = (p.x, p.y);
        let r = &mut grid.rng;
        match &p.ammo {
            Ammo::Player(s) => {
                match s.cart {
                    Cart::Bomb => fx.blasts.push(Blast {
                        x,
                        y,
                        r: 12.0,
                        dmg: 42.0 * s.mods.dmg,
                    }),
                    Cart::Acid | Cart::Magma => {
                        let (m, n) = if s.cart == Cart::Acid {
                            (Mat::Acid, 46)
                        } else {
                            (Mat::Lava, 30)
                        };
                        for _ in 0..n {
                            let a = r.range(0.0, std::f32::consts::TAU);
                            let v = r.range(0.1, 1.1);
                            fx.fling(x, y, a.cos() * v, a.sin() * v - 0.3, m, true);
                        }
                    }
                    Cart::Frost => {
                        for dy in -5i32..=5 {
                            for dx in -5i32..=5 {
                                if dx * dx + dy * dy > 26 {
                                    continue;
                                }
                                let (gx, gy) = (x as i32 + dx, y as i32 + dy);
                                match grid.get(gx, gy) {
                                    Mat::Water => grid.set(gx, gy, Mat::Ice),
                                    Mat::Lava => grid.set(gx, gy, Mat::Rock),
                                    Mat::Fire => grid.set(gx, gy, Mat::Air),
                                    _ => {}
                                }
                            }
                        }
                        fx.puff(&mut grid.rng, x, y, 14, [170, 240, 255], 1.0);
                    }
                    Cart::Arc => {
                        let cells = grid.conduct(x as i32, y as i32, 700);
                        fx.cues.push(Cue::Zap);
                        for (_, c) in creatures.iter_mut() {
                            if c.is_player() && run.has(Refit::Insulator) {
                                continue;
                            }
                            let n = cells
                                .iter()
                                .filter(|q| c.contains(q.0 as f32, q.1 as f32, 1.0))
                                .count();
                            if n > 0 {
                                hurt(
                                    c,
                                    if c.is_player() {
                                        12.0
                                    } else {
                                        26.0 * s.mods.dmg
                                    },
                                );
                                if c.is_player() {
                                    run.killer = "感電";
                                }
                            }
                        }
                        if !cells.is_empty() {
                            fx.arcs.push((cells, 12));
                        }
                        fx.puff(&mut grid.rng, x, y, 10, [200, 200, 255], 1.4);
                    }
                    Cart::Flame | Cart::Spark => {
                        let (gx, gy) = (x as i32, y as i32);
                        if grid.get(gx, gy) == Mat::Air
                            && (s.cart == Cart::Flame || grid.rng.chance(0.25))
                        {
                            grid.set(gx, gy, Mat::Fire);
                        }
                        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                            grid.ignite(gx + dx, gy + dy);
                        }
                        fx.puff(&mut grid.rng, x, y, 4, [255, 210, 110], 0.8);
                    }
                    Cart::Warp => warp = Some((x, y)),
                    _ => fx.puff(&mut grid.rng, x, y, 5, s.cart.info().color, 0.7),
                }
                if s.mods.burst {
                    fx.blasts.push(Blast {
                        x,
                        y,
                        r: 7.0,
                        dmg: 16.0 * s.mods.dmg,
                    });
                }
                let back = (-p.vy).atan2(-p.vx);
                let a = if hit { back } else { p.vy.atan2(p.vx) };
                for q in &s.payload {
                    released.push((q.clone(), x, y, a));
                }
            }
            Ammo::Spore => {
                for _ in 0..9 {
                    let (vx, vy) = (r.range(-0.6, 0.6), r.range(-0.7, 0.2));
                    fx.fling(x, y, vx, vy, Mat::Sludge, false);
                }
            }
            Ammo::Spit => {
                for _ in 0..7 {
                    let (vx, vy) = (r.range(-0.5, 0.5), r.range(-0.7, 0.1));
                    fx.fling(x, y, vx, vy, Mat::Lava, false);
                }
            }
            Ammo::Chill => {
                for _ in 0..5 {
                    let (vx, vy) = (r.range(-0.5, 0.5), r.range(-0.6, 0.2));
                    fx.fling(x, y, vx, vy, Mat::Coolant, false);
                }
            }
            Ammo::Rivet => fx.puff(r, x, y, 4, [220, 220, 230], 0.7),
            Ammo::Orb => {
                fx.puff(r, x, y, 8, [255, 160, 60], 0.8);
                if grid.get(x as i32, y as i32) == Mat::Air {
                    grid.set(x as i32, y as i32, Mat::Fire);
                }
            }
        }
    }
// ANCHOR_END: impact
// ANCHOR: released
    for (s, x, y, a) in released {
        launch(ctx, grid, fx, s, x, y, a);
    }
    if let Some((x, y)) = warp
        && let Some((_, c)) = creatures.iter_mut().find(|(_, c)| c.is_player())
    {
        fx.puff(
            &mut grid.rng,
            c.x + 2.0,
            c.y + 3.0,
            20,
            [220, 110, 255],
            1.2,
        );
        // Find the closest spot around the impact where the body fits.
        let spot = (0..14)
            .flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)]))
            .map(|(dx, dy)| (x as i32 - 2 + dx, y as i32 - 3 + dy))
            .find(|(x, y)| grid.box_free(*x, *y, 5, 7));
        if let Some((nx, ny)) = spot {
            (c.x, c.y, c.vx, c.vy) = (nx as f32, ny as f32, 0.0, 0.0);
            fx.puff(&mut grid.rng, x, y, 20, [220, 110, 255], 1.2);
        }
    }
}
// ANCHOR_END: released

// ANCHOR: detonate
fn detonate(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    for (x, y) in std::mem::take(&mut grid.detonations).into_iter().take(6) {
        fx.blasts.push(Blast {
            x: x as f32,
            y: y as f32,
            r: 7.0,
            dmg: 16.0,
        });
    }
    for b in std::mem::take(&mut fx.blasts) {
        fx.cues.push(Cue::Boom);
        run.shake = (run.shake + b.r * 0.22).min(6.0);
        grid.blast(b.x as i32, b.y as i32, b.r as i32, 97.0);
        fx.puff(
            &mut grid.rng,
            b.x,
            b.y,
            (b.r * 4.0) as usize,
            [255, 190, 90],
            b.r * 0.22,
        );
        for (_, c) in creatures.iter_mut() {
            let (cx, cy) = c.center();
            let (dx, dy) = (cx - b.x, cy - b.y);
            let pad = c.size().0 as f32 / 2.0;
            let d = (dx.hypot(dy) - pad).max(0.0);
            let reach = b.r + 4.0;
            if d > reach {
                continue;
            }
            let k = 1.0 - d / reach * 0.7;
            let mut dmg = b.dmg * k;
            if c.is_player() {
                dmg *= if run.has(Refit::BlastPlate) {
                    0.18
                } else {
                    0.7
                };
                run.killer = "爆発";
                fx.cues.push(Cue::Hurt);
            }
            hurt(c, dmg);
            if c.breed != Breed::Boiler {
                let l = dx.hypot(dy).max(1.0);
                c.vx += dx / l * 1.8 * k;
                c.vy += dy / l * 1.8 * k - 0.4;
            }
        }
    }
}
// ANCHOR_END: detonate

// ANCHOR: sparks
fn fly_sparks(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    let boxes: Vec<(f32, f32, f32, f32, bool)> = creatures
        .iter_mut()
        .map(|(_, c)| {
            let (w, h) = c.size();
            (c.x, c.y, c.x + w as f32, c.y + h as f32, c.is_player())
        })
        .collect();
    fx.arcs.retain_mut(|a| {
        a.1 -= 1;
        a.1 > 0
    });
    fx.sparks.retain_mut(|s| {
        s.age += 1;
        s.life -= 1;
        let Some(m) = s.mat else {
            s.x += s.vx;
            s.y += s.vy;
            s.vx *= 0.94;
            s.vy *= 0.94;
            return s.life > 0;
        };
        s.vy = (s.vy + 0.045).min(2.4);
        let n = s.vx.abs().max(s.vy.abs()).ceil().max(1.0);
        for _ in 0..n as i32 {
            let (ox, oy) = (s.x, s.y);
            s.x += s.vx / n;
            s.y += s.vy / n;
            let (ix, iy) = (s.x.floor() as i32, s.y.floor() as i32);
            let k = grid.get(ix, iy);
            if m == Mat::Water && k == Mat::Fire {
                grid.set(ix, iy, Mat::Steam);
                return false;
            }
            let on_body = boxes.iter().any(|b| {
                s.x >= b.0
                    && s.x < b.2
                    && s.y >= b.1
                    && s.y < b.3
                    && !(b.4 && s.from_player && s.age < 14)
            }) && s.age > 2;
            if on_body || !k.is_open() || s.life <= 0 {
                let (gx, gy) = if k.is_open() {
                    (ix, iy)
                } else {
                    (ox.floor() as i32, oy.floor() as i32)
                };
                // Search upwards a little so that jets fill containers instead of vanishing.
                for up in 0..6 {
                    if grid.get(gx, gy - up).is_open() {
                        grid.set(gx, gy - up, m);
                        break;
                    }
                }
                return false;
            }
        }
        true
    });
}
// ANCHOR_END: sparks

// ANCHOR: soak
/// Applies what a body touches, ticks status effects, and removes the dead.
fn soak_creatures(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let mut creatures = ctx.query_mut::<&mut Creature>();
    let mut healed = 0.0;
    let mut boss_down = None;

    for (e, c) in creatures.iter_mut() {
        let hero = c.is_player();
        let (w, h) = c.size();
        let (x0, y0) = (c.x.floor() as i32, c.y.floor() as i32);
        let (mut liquid, mut lava, mut fire, mut acid, mut sludge, mut water, mut cold) =
            (0, 0, 0, 0, 0, 0, 0);
        for y in y0 - 1..=y0 + h {
            for x in x0 - 1..=x0 + w {
                let m = grid.get(x, y);
                if m.kind() == Kind::Liquid {
                    liquid += 1;
                }
                match m {
                    Mat::Lava => lava += 1,
                    Mat::Fire => fire += 1,
                    Mat::Acid => {
                        acid += 1;
                        if grid.rng.chance(0.03) {
                            grid.set(x, y, Mat::Air);
                        }
                    }
                    Mat::Sludge => sludge += 1,
                    Mat::Coolant => cold += 1,
                    Mat::Water => {
                        water += 1;
                        if c.breed == Breed::Boiler && grid.rng.chance(0.3) {
                            grid.set(x, y, Mat::Steam);
                        }
                    }
                    Mat::Verdant if hero && c.hp < c.max && grid.rng.chance(0.25) => {
                        grid.set(x, y, Mat::Air);
                        c.hp = (c.hp + 0.7).min(c.max);
                        c.poison = 0;
                    }
                    _ => {}
                }
            }
        }
// ANCHOR_END: soak
// ANCHOR: status
        c.submerged = liquid > w * h / 3;
        if c.submerged {
            c.vx *= 0.93;
            c.vy *= 0.93;
        }
        let before = c.hp;
        let proof = c.breed.fireproof();
        if water + cold > 2 {
            c.burn = 0;
            c.wet = 90;
        }
        if c.breed == Breed::Boiler {
            // Quenching a red-hot boiler cracks it.
            c.hp -= (water + 2 * cold) as f32 * 0.075;
            if water + cold > 6 {
                c.flash = 2;
                c.chill = c.chill.max(20);
            }
        } else if c.breed == Breed::Slug && water + cold > 3 {
            c.hp -= 0.5;
        }
        if !proof {
            if lava > 0 {
                c.hp -= if hero && run.has(Refit::FireSuit) {
                    0.35
                } else {
                    0.8
                };
                run.killer = if hero { "溶岩" } else { run.killer };
            }
            if (fire > 1 || lava > 0) && c.wet == 0 && !(hero && run.has(Refit::FireSuit)) {
                c.burn = c.burn.max(80);
            }
        }
        if acid > 0 && c.breed != Breed::Jelly && !(hero && run.has(Refit::AcidCoat)) {
            c.hp -= 0.012 * acid.min(24) as f32 + 0.05;
            run.killer = if hero { "酸" } else { run.killer };
        }
        if sludge > 2
            && !matches!(c.breed, Breed::Crab | Breed::Stalk | Breed::Borer)
            && !(hero && run.has(Refit::AcidCoat))
        {
            c.poison = c.poison.max(70);
        }
        if cold > 2 && c.breed != Breed::Wisp {
            c.chill = c.chill.max(if hero && run.has(Refit::Insulator) {
                15
            } else {
                60
            });
        }
        if c.burn > 0 {
            c.burn -= 1;
            c.hp -= 0.075;
            run.killer = if hero { "炎" } else { run.killer };
            if grid.rng.chance(0.1) {
                let (x, y) = (x0 + grid.rng.int(0, w), y0 - 1);
                if grid.get(x, y) == Mat::Air || grid.get(x, y) == Mat::Gas {
                    grid.flame(x, y);
                }
            }
        }
        if c.poison > 0 {
            c.poison -= 1;
            c.hp -= 0.04;
            run.killer = if hero { "毒" } else { run.killer };
        }
        if hero && before - c.hp > 0.02 && c.flash == 0 {
            c.flash = 3;
            if run.steps.is_multiple_of(14) {
                fx.cues.push(Cue::Hurt);
            }
        }
        for t in [&mut c.chill, &mut c.wet, &mut c.flash, &mut c.grace] {
            *t = (*t - 1).max(0);
        }
        if c.hp > 0.0 || (hero && run.ending < 0) {
            continue;
        }
// ANCHOR_END: status

// ANCHOR: death
        let (cx, cy) = c.center();
        if hero {
            if let Some(i) = run.refits.iter().position(|r| *r == Refit::Spare) {
                run.refits.remove(i);
                c.hp = c.max * 0.5;
                (c.burn, c.poison, c.grace) = (0, 0, 150);
                run.note("予備動力が起動した!");
                fx.puff(&mut grid.rng, cx, cy, 50, [255, 240, 160], 2.0);
                continue;
            }
            c.hp = 0.0;
            run.ending = -1;
            run.shake = 5.0;
            fx.cues.push(Cue::Dead);
            fx.puff(&mut grid.rng, cx, cy, 60, [255, 210, 120], 1.8);
            continue;
        }
        let info = c.breed.info();
        run.kills += 1;
        run.score += info.score;
        fx.cues.push(Cue::Kill);
        fx.puff(&mut grid.rng, cx, cy, 16, info.blood.info().color, 1.2);
        for _ in 0..(w * h / 2).min(70) {
            let (vx, vy) = (grid.rng.range(-0.9, 0.9), grid.rng.range(-1.3, 0.2));
            fx.fling(cx, cy, vx, vy, info.blood, false);
        }
        for _ in 0..5 + info.score.min(60) / 3 {
            let (vx, vy) = (grid.rng.range(-0.6, 0.6), grid.rng.range(-1.2, -0.2));
            fx.fling(cx, cy, vx, vy, Mat::Glim, false);
        }
        match c.breed {
            Breed::Keg => fx.blasts.push(Blast {
                x: cx,
                y: cy,
                r: 12.0,
                dmg: 34.0,
            }),
            Breed::Boiler => boss_down = Some((cx, cy)),
            _ => {}
        }
        if run.has(Refit::Salvage) {
            healed += 3.0;
        }
        if grid.rng.chance(0.05) {
            let k = Cart::random(&mut grid.rng, run.place.tier());
            let d = ctx.spawn();
            ctx.commands().insert(
                d,
                Item {
                    loot: Loot::Cart(k),
                    x: cx,
                    y: cy,
                    vy: -0.8,
                    price: 0,
                },
            );
        }
        ctx.commands().despawn(e);
    }
// ANCHOR_END: death
// ANCHOR: boss_down
    if let Some((_, c)) = creatures.iter_mut().find(|(_, c)| c.is_player())
        && c.hp > 0.0
    {
        c.hp = (c.hp + healed).min(c.max);
    }
    if let Some((x, y)) = boss_down {
        run.boss = None;
        run.shake = 8.0;
        for i in 0..5 {
            let a = i as f32 * 1.26;
            fx.blasts.push(Blast {
                x: x + a.cos() * 9.0,
                y: y + a.sin() * 7.0,
                r: 8.0,
                dmg: 0.0,
            });
        }
        run.note("大釜は沈黙した。心火を回収しよう");
        // Placed on the central perch, away from the lava.
        let d = ctx.spawn();
        ctx.commands().insert(
            d,
            Item {
                loot: Loot::Flame,
                x: 115.0,
                y: 60.0,
                vy: 0.0,
                price: 0,
            },
        );
        for x in 100..130 {
            for dy in 0..2 {
                grid.set(x, 74 + dy, Mat::Metal);
            }
        }
    }
}
// ANCHOR_END: boss_down

// ANCHOR: finish
/// Lets the ending breathe for a moment before switching screens.
fn finish_run(ctx: &mut SystemContext) {
    let run = ctx.resource_mut::<Run>().unwrap();
    let state = ctx.resource_mut::<State<Screen>>().unwrap();
    if run.ending == 0 || *state.get() != Screen::Play {
        return;
    }
    run.ending += run.ending.signum();
    if run.ending.abs() > 75 {
        state.set(if run.ending > 0 {
            Screen::Win
        } else {
            Screen::Dead
        });
    }
}

fn settle_items(ctx: &mut SystemContext) {
    if !running(ctx) {
        return;
    }
    let grid = ctx.resource_mut::<Grid>().unwrap();
    let mut items = ctx.query_mut::<&mut Item>();
    for (_, i) in items.iter_mut() {
        i.vy = (i.vy + 0.05).min(1.5);
        let ny = i.y + i.vy;
        // Items rest three cells above the ground.
        if (-1..=1).any(|dx| grid.blocks(i.x as i32 + dx, ny as i32 + 3)) {
            i.vy = 0.0;
        } else {
            i.y = ny;
        }
    }
}

fn step_grid(ctx: &mut SystemContext) {
    if running(ctx) {
        ctx.resource_mut::<Grid>().unwrap().step();
    }
}
// ANCHOR_END: finish
