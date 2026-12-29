// ANCHOR: helpers
//! Headless playthroughs of the complete game. Set `SILT_SHOTS=dir` to dump frames.

use crate::{actors::*, build_game, grid::Grid, gun::*, level::Place, mat::Mat, sim::*, view::View};
use clione::prelude::*;
use std::{fmt::Write, time::Duration};

const STEP: Duration = Duration::from_micros(16_667);

fn key(app: &mut App, k: Key, state: ButtonState) {
    app.world_mut().send_message(InputEvent::Keyboard(KeyboardEvent { key: k, key_code: None, modifiers: KeyboardModifiers::default(), state }));
}

fn mouse(app: &mut App, x: i32, y: i32, kind: MouseEventKind) {
    app.world_mut().send_message(InputEvent::Mouse(MouseEvent { position: Vec2i::new(x, y), kind, modifiers: KeyboardModifiers::default() }));
}

fn tap(app: &mut App, k: Key) {
    key(app, k, ButtonState::Pressed);
    app.update_with_delta(STEP);
    key(app, k, ButtonState::Released);
    app.update_with_delta(STEP);
}

fn run_for(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update_with_delta(STEP);
    }
}

fn screen(app: &App) -> Screen {
    *app.world().resource::<State<Screen>>().unwrap().get()
}

fn start(w: u16, h: u16) -> App {
    let mut app = build_game(Size::new(w, h), Some(3));
    run_for(&mut app, 2);
    tap(&mut app, Key::Enter);
    run_for(&mut app, 3);
    assert_eq!(screen(&app), Screen::Play);
    app
}

fn go(app: &mut App, p: Place) {
    app.world_mut().resource_mut::<Run>().unwrap().load = Some(p);
    app.world_mut().resource_mut::<View>().unwrap().snap = true;
    run_for(app, 3);
}

fn hero(app: &mut App) -> &mut Creature {
    let w = app.world_mut();
    let e = w.entities_with::<Creature>().into_iter().find(|e| w.get::<Creature>(*e).unwrap().is_player()).unwrap();
    w.get_mut::<Creature>(e).unwrap()
}

fn shot(app: &App, name: &str) {
    let Ok(dir) = std::env::var("SILT_SHOTS") else { return };
    let f = &app.world().resource::<OutputFrame>().unwrap().frame;
    let mut s = format!("{} {}\n", f.size().width, f.size().height);
    let hex = |c: Color| if let Color::Rgb { r, g, b } = c { format!("{r:02x}{g:02x}{b:02x}") } else { "000000".into() };
    for c in f.cells() {
        writeln!(s, "{:x} {} {}", c.glyph.unwrap_or(' ') as u32, hex(c.foreground), hex(c.background)).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/{name}.txt"), s).unwrap();
}
// ANCHOR_END: helpers

// ANCHOR: screens
#[test]
fn every_screen_draws_at_every_size() {
    for (w, h) in [(10, 5), (80, 24), (140, 45), (400, 120)] {
        let mut app = build_game(Size::new(w, h), Some(3));
        run_for(&mut app, 2);
        shot(&app, &format!("title_{w}"));
        tap(&mut app, Key::Char('h'));
        assert_eq!(screen(&app), Screen::Help);
        shot(&app, &format!("help_{w}"));
        tap(&mut app, Key::Enter);
        tap(&mut app, Key::Enter);
        run_for(&mut app, 60);
        shot(&app, &format!("play_{w}"));
        tap(&mut app, Key::Code(KeyCode::Tab));
        assert_eq!(screen(&app), Screen::Edit);
        shot(&app, &format!("edit_{w}"));
        tap(&mut app, Key::Code(KeyCode::Tab));
        tap(&mut app, Key::Char('m'));
        shot(&app, &format!("map_{w}"));
        tap(&mut app, Key::Char('m'));
        tap(&mut app, Key::Escape);
        assert_eq!(screen(&app), Screen::Pause);
        shot(&app, &format!("pause_{w}"));
        app.world_mut().send_message(InputEvent::Resize(Size::new(90, 30)));
        run_for(&mut app, 2);
        assert_eq!(app.world().resource::<OutputFrame>().unwrap().frame.size(), Size::new(90, 30));
        // A minimized window may report no size at all.
        tap(&mut app, Key::Escape);
        app.world_mut().send_message(InputEvent::Resize(Size::new(0, 0)));
        run_for(&mut app, 2);
    }
}
// ANCHOR_END: screens

// ANCHOR: descent
#[test]
fn full_descent_reaches_the_ending() {
    let mut app = start(140, 45);
    for d in 0..4 {
        assert_eq!(app.world().resource::<Run>().unwrap().place, Place::Depth(d));
        run_for(&mut app, 90);
        shot(&app, &format!("depth{d}"));
        for _ in 0..2 {
            // Stand on the hatch and use it.
            let w = app.world();
            let hatch = w.entities_with::<Item>().into_iter().map(|e| w.get::<Item>(e).unwrap())
                .find(|i| matches!(i.loot, Loot::Hatch)).map(|i| (i.x, i.y)).unwrap();
            let c = hero(&mut app);
            (c.x, c.y, c.hp) = (hatch.0 - 2.0, hatch.1 - 4.0, c.max);
            app.world_mut().resource_mut::<View>().unwrap().snap = true;
            run_for(&mut app, 3);
            tap(&mut app, Key::Char('e'));
            run_for(&mut app, 30);
        }
    }
    assert_eq!(app.world().resource::<Run>().unwrap().place, Place::Arena);
    run_for(&mut app, 200);
    shot(&app, "arena");
    let w = app.world_mut();
    for e in w.entities_with::<Creature>() {
        let c = w.get_mut::<Creature>(e).unwrap();
        if c.breed == Breed::Boiler {
            c.hp = 1.0;
            c.hp = 0.0;
        } else if c.is_player() {
            (c.hp, c.max) = (9000.0, 9000.0);
        }
    }
    run_for(&mut app, 60);
    let c = hero(&mut app);
    (c.x, c.y) = (113.0, 60.0);
    run_for(&mut app, 60);
    tap(&mut app, Key::Char('e'));
    run_for(&mut app, 90);
    assert_eq!(screen(&app), Screen::Win);
    shot(&app, "win");
    tap(&mut app, Key::Enter);
    assert_eq!(screen(&app), Screen::Title);
    // A second run starts from scratch.
    tap(&mut app, Key::Enter);
    run_for(&mut app, 3);
    assert_eq!(app.world().resource::<Run>().unwrap().place, Place::Depth(0));
    assert_eq!(hero(&mut app).max, 100.0);
}
// ANCHOR_END: descent

// ANCHOR: workshop
#[test]
fn workshop_heals_sells_and_refits() {
    let mut app = start(140, 45);
    go(&mut app, Place::Workshop(0));
    app.world_mut().resource_mut::<Run>().unwrap().glim = 5000;
    hero(&mut app).hp = 10.0;
    for (x, name) in [(50.0, "repair"), (68.0, "refit"), (108.0, "cart"), (154.0, "nozzle")] {
        let c = hero(&mut app);
        (c.x, c.y) = (x - 2.0, 48.0);
        app.world_mut().resource_mut::<View>().unwrap().snap = true;
        run_for(&mut app, 20);
        shot(&app, &format!("shop_{name}"));
        tap(&mut app, Key::Char('e'));
    }
    let r = app.world().resource::<Run>().unwrap();
    assert_eq!((r.refits.len(), r.nozzles.len()), (1, 3));
    assert_eq!(r.bag.iter().flatten().count(), 2);
    assert!(r.glim < 5000);
    assert!(hero(&mut app).hp > 90.0);
}

#[test]
fn every_cartridge_fires_with_every_modifier() {
    let mut app = start(80, 24);
    let mods: Vec<Cart> = Cart::ALL.into_iter().filter(|c| c.info().role != Role::Shot).collect();
    for c in Cart::ALL.into_iter().filter(|c| c.info().role == Role::Shot) {
        for m in &mods {
            let mut n = Nozzle::new("t", 5, &[*m, c, c, Cart::Spark]);
            (n.pmax, n.pressure, n.delay, n.reload) = (999.0, 999.0, 1, 1);
            app.world_mut().resource_mut::<Run>().unwrap().nozzles = vec![n];
            hero(&mut app).hp = 100.0;
            mouse(&mut app, 60, 8, MouseEventKind::Pressed(MouseButton::Left));
            run_for(&mut app, 12);
            assert_ne!(screen(&app), Screen::Dead);
        }
    }
}

#[test]
fn death_ends_the_run_and_spare_power_prevents_it_once() {
    let mut app = start(80, 24);
    app.world_mut().resource_mut::<Run>().unwrap().refits.push(Refit::Spare);
    hero(&mut app).hp = 0.0;
    run_for(&mut app, 2);
    assert!(hero(&mut app).hp > 40.0);
    hero(&mut app).hp = 0.0;
    run_for(&mut app, 100);
    assert_eq!(screen(&app), Screen::Dead);
    shot(&app, "dead");
}
// ANCHOR_END: workshop

// ANCHOR: codex
/// The encyclopedia opens from anywhere, pauses the game, and returns to where it was.
#[test]
fn encyclopedia_opens_everywhere_and_returns() {
    let mut app = build_game(Size::new(100, 34), Some(3));
    run_for(&mut app, 2);
    tap(&mut app, Key::Char('b'));
    assert_eq!(screen(&app), Screen::Codex);
    for tab in 1..=4 {
        tap(&mut app, Key::Char(char::from_digit(tab, 10).unwrap()));
        for i in 0..27 {
            shot(&app, &format!("codex{tab}_{i}"));
            tap(&mut app, Key::Char('s'));
        }
    }
    // Turning the wheel down moves down the list.
    let row = |app: &App| app.world().resource::<crate::ui::Ui>().unwrap().codex.row();
    let before = row(&app);
    mouse(&mut app, 5, 5, MouseEventKind::Scrolled(Vec2i::new(0, 1)));
    run_for(&mut app, 1);
    assert_eq!(row(&app), before + 1);
    tap(&mut app, Key::Char('b'));
    assert_eq!(screen(&app), Screen::Title);
    tap(&mut app, Key::Enter);
    run_for(&mut app, 3);
    for (open, from) in [(None, Screen::Play), (Some(Key::Code(KeyCode::Tab)), Screen::Edit)] {
        if let Some(k) = open {
            tap(&mut app, k);
        }
        let steps = app.world().resource::<Run>().unwrap().steps;
        tap(&mut app, Key::Char('b'));
        run_for(&mut app, 10);
        assert_eq!(screen(&app), Screen::Codex);
        assert!(app.world().resource::<Run>().unwrap().steps <= steps + 1);
        shot(&app, &format!("codex_from_{from:?}"));
        tap(&mut app, Key::Escape);
        assert_eq!(screen(&app), from);
    }
}
// ANCHOR_END: codex

// ANCHOR: bots
/// A crude player that wanders, shoots, and digs, to shake out panics and lag.
#[test]
fn bots_survive_every_depth_without_panics() {
    let mut rng = crate::rng::Rng::new(5);
    let mut worst = Duration::ZERO;
    for (i, place) in [Place::Depth(0), Place::Depth(1), Place::Depth(2), Place::Depth(3), Place::Arena].into_iter().enumerate() {
        let mut app = start(200, 60);
        go(&mut app, place);
        let t = std::time::Instant::now();
        let steps = 3000;
        for s in 0..steps {
            if s % 40 == 0 {
                for k in ['a', 'd', 'w', 'f'] {
                    let st = if rng.chance(0.5) { ButtonState::Pressed } else { ButtonState::Released };
                    key(&mut app, Key::Char(k), st);
                }
                let r = app.world_mut().resource_mut::<Run>().unwrap();
                r.nozzles[0] = Nozzle::random(&mut rng, 3);
                let (x, y) = (rng.int(0, 200), rng.int(0, 56));
                for (b, p) in [(MouseButton::Left, 0.8), (MouseButton::Right, 0.3)] {
                    let kind = if rng.chance(p) { MouseEventKind::Pressed(b) } else { MouseEventKind::Released(b) };
                    mouse(&mut app, x, y, kind);
                }
            }
            let c = hero(&mut app);
            c.hp = c.max;
            app.update_with_delta(STEP);
            assert!(c_inside(&mut app), "the diver left the world");
        }
        worst = worst.max(t.elapsed() / steps);
        shot(&app, &format!("bot{i}"));
    }
    eprintln!("worst average tick: {worst:?}");
    if !cfg!(debug_assertions) {
        assert!(worst < Duration::from_millis(12));
    }
}

fn c_inside(app: &mut App) -> bool {
    let (x, y) = hero(app).center();
    let g = app.world().resource::<Grid>().unwrap();
    g.inside(x as i32, y as i32) && x.is_finite() && g.get(1, 1) == Mat::Bedrock
}
// ANCHOR_END: bots
