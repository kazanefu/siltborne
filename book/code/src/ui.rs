// ANCHOR: ui
//! Screens, HUD, and the translation of raw input into game controls.

use crate::{
    actors::*,
    codex::{self, Codex},
    grid::Grid,
    gun::{Cart, Nozzle, Role},
    level::Place,
    sim::{BAG, Controls, RACK, Run, Screen, TANK_CAP},
    view::{self, HUD_ROWS, View, fill, text, text_width},
};
use clione::prelude::*;

type Rgb = [u8; 3];
const GOLD: Rgb = [255, 206, 66];
const PALE: Rgb = [226, 228, 236];
const DIM: Rgb = [138, 144, 160];
const PANEL: Rgb = [15, 17, 25];
const HOT: Rgb = [255, 128, 64];

pub struct Ui {
    /// Aim angle when playing without a mouse.
    pub angle: f32,
    pub keyboard_aim: bool,
    pub cursor: (usize, usize),
    pub held: Option<(usize, usize)>,
    pub best: u32,
    pub record: bool,
    pub muted: bool,
    pub seed: Option<u64>,
    pub codex: Codex,
}

pub fn install(app: &mut App, seed: Option<u64>) {
    app.insert_resource(Ui {
        angle: 0.0, keyboard_aim: false, cursor: (0, 0), held: None, best: load_best(), record: false,
        muted: false, seed, codex: Codex::default(),
    })
    .insert_resource(View::new());
    app.add_systems(ScheduleStage::Update, handle_input)
        .add_systems(OnEnter(Screen::Dead), record_score)
        .add_systems(OnEnter(Screen::Win), |ctx: &mut SystemContext| record_score(ctx));
    app.add_systems_in_set(ScheduleStage::RenderPrepare, RenderSpritesSet, draw_scene).expect("scene system");
    app.add_systems_in_set(ScheduleStage::RenderPrepare, RenderSpritesSet, draw_overlay).expect("overlay system");
}
// ANCHOR_END: ui

// ANCHOR: score
fn best_path() -> Option<std::path::PathBuf> {
    if cfg!(test) {
        return None;
    }
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(std::path::PathBuf::from(base).join("siltborne").join("best.txt"))
}

fn load_best() -> u32 {
    best_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

fn record_score(ctx: &mut SystemContext) {
    let score = ctx.resource::<Run>().unwrap().final_score();
    let ui = ctx.resource_mut::<Ui>().unwrap();
    ui.record = score > ui.best;
    if ui.record {
        ui.best = score;
        if let Some(p) = best_path() {
            // A read-only profile must not end the game; the score is just not kept.
            let _ = p.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(p, score.to_string());
        }
    }
}
// ANCHOR_END: score

// ANCHOR: input
/// Very large windows are capped to keep the terminal responsive.
pub const MAX_FRAME: Size = Size::new(260, 80);

fn handle_input(ctx: &mut SystemContext) {
    let keys = ctx.resource::<KeyboardInput>().unwrap();
    if keys.quit_requested() {
        ctx.resource_mut::<AppExit>().unwrap().request();
        return;
    }
    let mouse = ctx.resource::<MouseInput>().unwrap();
    let at = mouse.position().unwrap_or_default();
    let clicked = mouse.just_pressed(MouseButton::Left);
    let state = ctx.resource_mut::<State<Screen>>().unwrap();
    let ui = ctx.resource_mut::<Ui>().unwrap();
    let run = ctx.resource_mut::<Run>().unwrap();
    let ctl = ctx.resource_mut::<Controls>().unwrap();
    let view = ctx.resource_mut::<View>().unwrap();
    let grid = ctx.resource::<Grid>().unwrap();
    let size = ctx.resource::<OutputFrame>().unwrap().frame.size();
    let creatures = ctx.query::<&Creature>();
    let area = (i32::from(size.width), (i32::from(size.height) - HUD_ROWS).max(1) * 2);
    if area != (view.w, view.h) {
        (view.w, view.h) = area;
        view.snap = true;
    }

    let hit = |c: char| keys.just_pressed(Key::Char(c));
    let down = |c: char| keys.pressed(Key::Char(c));
    let esc = keys.just_pressed(Key::Escape);
    let tab = keys.just_pressed(Key::Code(KeyCode::Tab));
    let ok = keys.just_pressed(Key::Enter) || hit(' ');
    if hit('n') {
        ui.muted = !ui.muted;
    }
    let now = *state.get();
    if hit('b') && !matches!(now, Screen::Codex | Screen::Dead | Screen::Win) {
        ui.codex.back = now;
        // From the workbench, open the page of the cartridge under the cursor.
        if now == Screen::Edit
            && let Some(k) = selected(run, ui.cursor)
        {
            ui.codex.show(k);
        }
        state.set(Screen::Codex);
        return;
    }
    match now {
        Screen::Codex => {
            if esc || hit('b') {
                state.set(ui.codex.back);
            }
            let step = |c: char, k: Key| i32::from(hit(c) || keys.just_pressed(k));
            ui.codex.turn(step('d', Key::Right) + i32::from(tab) - step('a', Key::Left));
            ui.codex.scroll(step('s', Key::Down) - step('w', Key::Up) + mouse.scroll().y);
            if let Some(i) = ['1', '2', '3', '4'].into_iter().position(hit) {
                ui.codex.tab = i;
            }
            if clicked {
                ui.codex.click(at, i32::from(size.height));
            }
        }
        Screen::Title => {
            if ok || clicked {
                *run = Run::new(ui.seed.unwrap_or_else(clock_seed));
                *ctl = Controls::default();
                view.snap = true;
                state.set(Screen::Play);
            } else if hit('h') {
                state.set(Screen::Help);
            } else if esc || hit('q') {
                ctx.resource_mut::<AppExit>().unwrap().request();
            }
        }
        Screen::Help => {
            if esc || ok || hit('h') || clicked {
                state.set(Screen::Title);
            }
        }
// ANCHOR_END: input
// ANCHOR: play
        Screen::Play => {
            if esc {
                state.set(Screen::Pause);
            } else if tab {
                (ui.cursor, ui.held) = ((run.active, 0), None);
                state.set(Screen::Edit);
            } else if hit('m') {
                state.set(Screen::Map);
            }
            ctl.left = down('a');
            ctl.right = down('d');
            ctl.up = down('w') || down(' ');
            ctl.fire = mouse.pressed(MouseButton::Left) || down('j');
            ctl.spray = mouse.pressed(MouseButton::Right) || down('k');
            ctl.suck = down('f');
            ctl.interact |= hit('e');
            ctl.cycle += mouse.scroll().y + i32::from(hit('q'));
            for (i, c) in ['1', '2', '3', '4'].into_iter().enumerate() {
                if hit(c) {
                    ctl.select = Some(i);
                }
            }
            let Some((_, me)) = creatures.iter().find(|(_, c)| c.is_player()) else { return };
            let (cx, cy) = me.center();
            // The last used device decides how to aim.
            let ax = i32::from(keys.pressed(Key::Right)) - i32::from(keys.pressed(Key::Left));
            let ay = i32::from(keys.pressed(Key::Down)) - i32::from(keys.pressed(Key::Up));
            if ax != 0 || ay != 0 {
                let want = (ay as f32).atan2(ax as f32);
                let turn = (want - ui.angle).sin().atan2((want - ui.angle).cos());
                ui.angle += turn * 0.25;
                ui.keyboard_aim = true;
            }
            if mouse.just_moved() || clicked {
                ui.keyboard_aim = false;
            }
            ctl.aim = if ui.keyboard_aim {
                (cx + ui.angle.cos() * 26.0, cy + ui.angle.sin() * 26.0)
            } else {
                (view.cam.0 + at.x as f32 + 0.5, view.cam.1 + at.y as f32 * 2.0 + 1.0)
            };
            view::aim_camera(view, grid, (cx, cy), ctl.aim);
            if !ui.keyboard_aim {
                // The camera just moved; keep the crosshair glued to the pointer.
                ctl.aim = (view.cam.0 + at.x as f32 + 0.5, view.cam.1 + at.y as f32 * 2.0 + 1.0);
            }
        }
// ANCHOR_END: play
// ANCHOR: menus
        Screen::Map => {
            if esc || hit('m') || tab {
                state.set(Screen::Play);
            }
        }
        Screen::Pause => {
            if esc || ok {
                state.set(Screen::Play);
            } else if hit('q') {
                state.set(Screen::Title);
            }
        }
        Screen::Dead | Screen::Win => {
            if ok || esc {
                state.set(Screen::Title);
            }
        }
        Screen::Edit => {
            if esc || tab {
                for n in &mut run.nozzles {
                    n.reset();
                }
                state.set(Screen::Play);
                return;
            }
            let rows = run.nozzles.len() + 1;
            let len = |r: usize| if r + 1 == rows { BAG } else { run.nozzles[r].slots.len() };
            let (mut r, mut c) = ui.cursor;
            if hit('w') || keys.just_pressed(Key::Up) {
                r = (r + rows - 1) % rows;
            }
            if hit('s') || keys.just_pressed(Key::Down) {
                r = (r + 1) % rows;
            }
            c = c.min(len(r) - 1);
            if hit('a') || keys.just_pressed(Key::Left) {
                c = (c + len(r) - 1) % len(r);
            }
            if hit('d') || keys.just_pressed(Key::Right) {
                c = (c + 1) % len(r);
            }
            let mut act = ok;
            for rr in 0..rows {
                for cc in 0..len(rr) {
                    let (x, y) = slot_pos(i32::from(size.width), rows - 1, rr, cc);
                    if at.y == y && (x..x + 3).contains(&at.x) && (clicked || mouse.just_moved()) {
                        (r, c) = (rr, cc);
                        act |= clicked;
                    }
                }
            }
            ui.cursor = (r, c);
            if act {
                match ui.held.take() {
                    None => ui.held = slot(run, (r, c)).is_some().then_some((r, c)),
                    Some(from) => {
                        let (a, b) = (*slot(run, from), *slot(run, (r, c)));
                        *slot(run, from) = b;
                        *slot(run, (r, c)) = a;
                    }
                }
            }
            if hit('x')
                && let Some(k) = slot(run, (r, c)).take()
            {
                ui.held = None;
                let gain = k.info().price / 5;
                run.glim += gain;
                run.note(format!("{} を分解: 燐砂 +{gain}", k.info().name));
            }
        }
    }
}
// ANCHOR_END: menus

// ANCHOR: slots
fn clock_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) % 100_000_000
}

/// The cartridge under the cursor of the workbench.
fn selected(run: &Run, (r, c): (usize, usize)) -> Option<Cart> {
    run.nozzles.get(r).map_or(&run.bag, |n| &n.slots).get(c).copied().flatten()
}

fn slot(run: &mut Run, (r, c): (usize, usize)) -> &mut Option<Cart> {
    if r < run.nozzles.len() { &mut run.nozzles[r].slots[c] } else { &mut run.bag[c] }
}

const EDIT_W: i32 = 72;

/// Screen position of a slot in the editor; the bag is the row after the nozzles.
fn slot_pos(cols: i32, nozzles: usize, r: usize, c: usize) -> (i32, i32) {
    let x0 = (cols - EDIT_W).max(0) / 2 + 2;
    let y = if r == nozzles { 3 + nozzles as i32 * 3 + 1 } else { 3 + r as i32 * 3 + 1 };
    (x0 + c as i32 * 4, y)
}

fn bar(f: &mut Frame, x: i32, y: i32, w: i32, k: f32, c: Rgb, label: &str) {
    let full = (k.clamp(0.0, 1.0) * w as f32).round() as i32;
    fill(f, x, y, w, 1, c.map(|v| v / 6));
    fill(f, x, y, full, 1, c.map(|v| (f32::from(v) * 0.62) as u8));
    text(f, x + 1, y, label, PALE, None);
}

fn center(f: &mut Frame, y: i32, s: &str, c: Rgb) {
    let x = (i32::from(f.size().width) - text_width(s)) / 2;
    text(f, x, y, s, c, None);
}
// ANCHOR_END: slots

// ANCHOR: overlay
fn in_world(s: Screen) -> bool {
    !matches!(s, Screen::Title | Screen::Help | Screen::Map | Screen::Codex)
}

fn draw_scene(ctx: &mut SystemContext) {
    if in_world(*ctx.resource::<State<Screen>>().unwrap().get()) {
        view::draw_world(ctx);
    }
}

/// Everything drawn on top of the world.
fn draw_overlay(ctx: &mut SystemContext) {
    let screen = *ctx.resource::<State<Screen>>().unwrap().get();
    let out = ctx.resource_mut::<OutputFrame>().unwrap();
    let run = ctx.resource::<Run>().unwrap();
    let ui = ctx.resource::<Ui>().unwrap();
    let view = ctx.resource_mut::<View>().unwrap();
    let grid = ctx.resource::<Grid>().unwrap();
    let creatures = ctx.query::<&Creature>();
    let items = ctx.query::<&Item>();
    let f = &mut out.frame;
    let (cols, rows) = (i32::from(f.size().width), i32::from(f.size().height));
    if cols < 76 || rows < 22 {
        fill(f, 0, 0, cols, rows, PANEL);
        text(f, 0, 0, &format!("窓が小さすぎます ({cols}x{rows})"), HOT, None);
        text(f, 0, 1, "80x24 以上に広げてください", PALE, None);
        return;
    }
    let me = creatures.iter().map(|(_, c)| c).find(|c| c.is_player());
    if in_world(screen) {
        draw_hud(f, run, ui, me, cols, rows);
        if let Some(c) = me
            && screen == Screen::Play
        {
            draw_prompt(f, view, run, c, items.iter().map(|(_, i)| i), cols, rows);
        }
    }
    match screen {
        Screen::Title => {
            view.clock = view.clock.wrapping_add(1);
            draw_title(f, view.clock, ui, cols, rows);
        }
        Screen::Help => draw_help(f, cols, rows),
        Screen::Codex => codex::draw(f, &ui.codex, cols, rows),
        Screen::Play => {}
        Screen::Map => {
            let hatch = items.iter().map(|(_, i)| i).find(|i| matches!(i.loot, Loot::Hatch) && view::seen(grid, i.x, i.y));
            view::draw_map(f, grid, me.map_or((0.0, 0.0), Creature::center), hatch.map(|i| (i.x, i.y)));
        }
        Screen::Edit => draw_edit(f, run, ui, cols),
        Screen::Pause => {
            window(f, cols, rows, 44, 9);
            let y = rows / 2 - 4;
            center(f, y + 1, "一時停止", GOLD);
            center(f, y + 3, "[Enter] 続ける    [Q] 潜航を諦める", PALE);
            center(f, y + 5, &format!("シード {}", run.seed), DIM);
            center(f, y + 6, "[B] 図鑑   [N] 消音切替   Ctrl+C で終了", DIM);
        }
        Screen::Dead => {
            window(f, cols, rows, 50, 12);
            let y = rows / 2 - 6;
            center(f, y + 1, "潜工、沈黙", HOT);
            center(f, y + 3, &format!("{} にて。原因: {}", run.place.name(), run.killer), PALE);
            results(f, run, ui, y + 5);
        }
        Screen::Win => {
            window(f, cols, rows, 54, 12);
            let y = rows / 2 - 6;
            center(f, y + 1, "心火、回収完了", GOLD);
            center(f, y + 3, "沈んだ工場に、ふたたび灯がともる。", PALE);
            results(f, run, ui, y + 5);
        }
    }
}
// ANCHOR_END: overlay

// ANCHOR: hud
fn results(f: &mut Frame, run: &Run, ui: &Ui, y: i32) {
    let s = run.steps / 60;
    center(f, y, &format!("時間 {}:{:02}   撃破 {}   燐砂 {}", s / 60, s % 60, run.kills, run.glim), DIM);
    center(f, y + 1, &format!("得点 {}", run.final_score()), GOLD);
    let best = if ui.record { "自己ベスト更新!".to_string() } else { format!("自己ベスト {}", ui.best) };
    center(f, y + 2, &best, PALE);
    center(f, y + 4, "[Enter] タイトルへ", DIM);
}

fn window(f: &mut Frame, cols: i32, rows: i32, w: i32, h: i32) {
    let (x, y) = ((cols - w) / 2, rows / 2 - h / 2);
    fill(f, x - 1, y - 1, w + 2, h + 2, [86, 70, 44]);
    fill(f, x, y, w, h, PANEL);
}
// ANCHOR_END: hud

// ANCHOR: hudbars
fn draw_hud(f: &mut Frame, run: &Run, ui: &Ui, me: Option<&Creature>, cols: i32, rows: i32) {
    let y = rows - HUD_ROWS;
    fill(f, 0, y, cols, HUD_ROWS, PANEL);
    let (hp, max) = me.map_or((0.0, 1.0), |c| (c.hp.max(0.0), c.max));
    bar(f, 1, y, 24, hp / max, [240, 74, 66], &format!("耐久 {:.0}/{:.0}", hp.ceil(), max));
    bar(f, 1, y + 1, 24, run.fuel / run.fuel_max(), [80, 190, 240], "ジェット");
    let n = &run.nozzles[run.active];
    let ready = if n.cooldown > 0 { " .." } else { "" };
    bar(f, 1, y + 2, 24, n.pressure / n.pmax, [230, 180, 70], &format!("圧力 {:.0}{ready}", n.pressure));
    match run.tank {
        Some((m, k)) => bar(f, 1, y + 3, 24, k as f32 / TANK_CAP as f32, m.info().color.map(|v| v.max(50)), &format!("タンク {} {k}", m.info().name)),
        None => bar(f, 1, y + 3, 24, 0.0, [90, 90, 100], "タンク 空 [F]で吸引"),
    }

    let mut x = 27;
    for (i, n) in run.nozzles.iter().enumerate() {
        let on = i == run.active;
        let label = format!(" {} {} ", i + 1, n.name);
        x = text(f, x, y, &label, if on { [20, 18, 14] } else { DIM }, Some(if on { GOLD } else { [30, 33, 44] })) + 1;
    }
    let mut x = 27;
    for (i, s) in n.slots.iter().enumerate() {
        draw_slot(f, x, y + 1, *s, i == n.next && n.slots.len() > 1, false);
        x += 4;
    }
    let depth = run.place.name();
    let s = run.steps / 60;
    let mut x = text(f, 27, y + 2, &format!("燐砂 {}", run.glim), GOLD, None) + 2;
    x = text(f, x, y + 2, &depth, PALE, None) + 2;
    x = text(f, x, y + 2, &format!("{}:{:02}", s / 60, s % 60), DIM, None) + 2;
    if ui.muted {
        text(f, x, y + 2, "消音", DIM, None);
    }
    let mut x = 27;
    if let Some(c) = me {
        for (on, s, col) in [
            (c.burn > 0, "延焼", [255, 140, 50]),
            (c.poison > 0, "毒", [200, 110, 220]),
            (c.chill > 0, "凍え", [150, 230, 255]),
            (c.wet > 0, "濡れ", [90, 150, 255]),
        ] {
            if on {
                x = text(f, x, y + 3, s, col, None) + 1;
            }
        }
    }
    if x == 27 {
        text(f, x, y + 3, "[Tab]装填 [M]地図 [E]調べる [F]吸引 [Esc]停止 [B]図鑑", [92, 98, 114], None);
    }

    for (i, (s, t)) in run.notes.iter().enumerate() {
        let k = (*t as f32 / 40.0).min(1.0);
        text(f, 2, 1 + i as i32, s, PALE.map(|v| (f32::from(v) * k) as u8), Some([10, 11, 16]));
    }
    if let Some((hp, max)) = run.boss {
        let w = (cols - 20).min(80);
        bar(f, (cols - w) / 2, y - 2, w, hp / max, [240, 96, 40], Breed::Boiler.info().name);
    }
}
// ANCHOR_END: hudbars

// ANCHOR: labels
fn draw_slot(f: &mut Frame, x: i32, y: i32, s: Option<Cart>, next: bool, cursor: bool) {
    let bg = if cursor { [120, 96, 40] } else if next { [58, 60, 78] } else { [32, 35, 46] };
    fill(f, x, y, 3, 1, bg);
    match s {
        Some(c) => {
            text(f, x + 1, y, &c.info().icon.to_string(), c.info().color, Some(bg));
        }
        None => {
            text(f, x + 1, y, ".", [80, 84, 98], Some(bg));
        }
    }
}

fn nozzle_stats(n: &Nozzle) -> String {
    format!("間隔{:.2}秒 装填{:.2}秒 圧力{:.0} 回復{:.0}/秒", n.delay as f32 / 60.0, n.reload as f32 / 60.0, n.pmax, n.regen * 60.0)
}

fn cart_stats(c: Cart) -> String {
    let i = c.info();
    let role = match i.role {
        Role::Shot => "弾",
        Role::Mod => "修飾",
        Role::Link(_) => "連結",
        Role::Fuse => "信管",
    };
    format!("<{role}> {}圧力{:.0} 間隔{:+.2}秒", codex::power(c), i.cost, i.delay as f32 / 60.0)
}
// ANCHOR_END: labels

// ANCHOR: prompt
/// Describes the item within reach, at the bottom of the playfield.
fn draw_prompt<'a>(f: &mut Frame, view: &View, run: &Run, me: &Creature, items: impl Iterator<Item = &'a Item>, cols: i32, rows: i32) {
    let (cx, cy) = me.center();
    let near = items.map(|i| ((i.x - cx).hypot(i.y - cy), i)).filter(|t| t.0 < 11.0).min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, i)) = near else { return };
    let (title, desc, col) = match &i.loot {
        Loot::Cart(c) => (format!("{} {}", c.info().name, cart_stats(*c)), c.info().desc.to_string(), c.info().color),
        Loot::Nozzle(n) => {
            let load: Vec<&str> = n.slots.iter().flatten().map(|c| c.info().name).collect();
            let swap = if run.nozzles.len() >= RACK { "(手持ちと交換) " } else { "" };
            (format!("{} {}枠 {swap}{}", n.name, n.slots.len(), nozzle_stats(n)), load.join(" "), [200, 210, 226])
        }
        Loot::Refit(r) => (format!("改造: {}", r.text().0), format!("{} (どれか1つだけ)", r.text().1), [255, 176, 90]),
        Loot::Chest => ("備品箱".into(), "燐砂とカートリッジが入っている".into(), [214, 150, 86]),
        Loot::Core => ("動力核".into(), "最大耐久 +20、耐久 50 回復".into(), [255, 110, 120]),
        Loot::Repair => ("修理台".into(), "耐久を全回復する".into(), [110, 245, 160]),
        Loot::Hatch => {
            let to = match run.place.next() {
                p @ Place::Workshop(_) => format!("{}へ降りる", p.name()),
                p => format!("{} へ降りる(戻れない)", p.name()),
            };
            ("ハッチ".into(), to, [130, 230, 240])
        }
        Loot::Flame => ("心火".into(), "これを持ち帰れば任務完了だ".into(), [255, 170, 80]),
    };
    let head = if i.price > 0 { format!("[E] {title}  燐砂{}", i.price) } else { format!("[E] {title}") };
    let w = (text_width(&head).max(text_width(&desc)) + 2).min(cols);
    let x = ((i.x - view.cam.0) as i32 - w / 2).clamp(0, cols - w);
    // Above the item, unless that would leave the screen.
    let above = ((i.y - view.cam.1) / 2.0) as i32 - 7;
    let y = above.clamp(0, rows - HUD_ROWS - 3);
    fill(f, x, y, w, 2, [12, 13, 20]);
    text(f, x + 1, y, &head, if run.glim < i.price { [240, 90, 80] } else { col }, None);
    text(f, x + 1, y + 1, &desc, PALE, None);
}
// ANCHOR_END: prompt

// ANCHOR: edit
fn draw_edit(f: &mut Frame, run: &Run, ui: &Ui, cols: i32) {
    let nn = run.nozzles.len();
    let x0 = (cols - EDIT_W).max(0) / 2;
    let h = 3 + nn as i32 * 3 + 7;
    fill(f, x0 - 1, 0, EDIT_W + 2, h + 1, [86, 70, 44]);
    fill(f, x0, 1, EDIT_W, h - 1, PANEL);
    text(f, x0 + 2, 1, "ノズル整備", GOLD, None);
    text(f, x0 + 14, 1, "移動[WASD] 掴む/置く[Space] 分解[X] 図鑑[B] 閉じる[Tab]", DIM, None);
    let at = |f: &mut Frame, r: usize, c: usize, s: Option<Cart>| {
        let (x, y) = slot_pos(cols, nn, r, c);
        draw_slot(f, x, y, s, ui.held == Some((r, c)), ui.cursor == (r, c));
        if ui.held == Some((r, c)) {
            text(f, x, y, "<", GOLD, None);
            text(f, x + 2, y, ">", GOLD, None);
        }
    };
    for (r, n) in run.nozzles.iter().enumerate() {
        let y = 3 + r as i32 * 3;
        let x = text(f, x0 + 2, y, &format!("{} {}", r + 1, n.name), if r == run.active { GOLD } else { PALE }, None);
        text(f, x + 2, y, &nozzle_stats(n), DIM, None);
        for (c, s) in n.slots.iter().enumerate() {
            at(f, r, c, *s);
        }
    }
    let y = 3 + nn as i32 * 3;
    text(f, x0 + 2, y, "カートリッジ袋", PALE, None);
    for (c, s) in run.bag.iter().enumerate() {
        at(f, nn, c, *s);
    }
    if let Some(k) = selected(run, ui.cursor) {
        let i = k.info();
        text(f, x0 + 2, y + 3, &format!("{} {}", i.name, cart_stats(k)), i.color, None);
        text(f, x0 + 2, y + 4, i.desc, PALE, None);
    } else {
        text(f, x0 + 2, y + 3, "空き枠", DIM, None);
    }
    let refits: Vec<&str> = run.refits.iter().map(|r| r.text().0).collect();
    if !refits.is_empty() {
        text(f, x0 + 2, y + 5, &format!("改造: {}", refits.join(" ")), [255, 176, 90], None);
    }
}
// ANCHOR_END: edit

// ANCHOR: title
const LOGO: [&str; 5] = [
    " ####  #  #     #####  ###    ###   ###   #   #  #### ",
    "#      #  #       #    #  #  #   #  #  #  ##  #  #    ",
    " ###   #  #       #    ###   #   #  ###   # # #  ###  ",
    "    #  #  #       #    #  #  #   #  #  #  #  ##  #    ",
    "####   #  ####    #    ###    ###   #  #  #   #  #### ",
];

fn draw_title(f: &mut Frame, clock: u32, ui: &Ui, cols: i32, rows: i32) {
    // A slow current of silt behind the logo.
    for y in 0..rows {
        for x in 0..cols {
            let px = |yy: i32| {
                let (fx, fy) = (x as f32, yy as f32);
                let t = clock as f32 * 0.012;
                let v = (fx * 0.07 + t).sin() + (fy * 0.11 - t * 1.4 + (fx * 0.03).sin() * 2.0).sin();
                let d = fy / (rows * 2) as f32;
                let k = 0.5 + v.round() * 0.12;
                [16.0 + 74.0 * d * k * d, 18.0 + 34.0 * d * k, 30.0 + 14.0 * k].map(|v| v as u8)
            };
            let (a, b) = (px(y * 2), px(y * 2 + 1));
            f.set(Vec2i::new(x, y), Cell { glyph: Some('▀'), foreground: Color::rgb(a[0], a[1], a[2]), background: Color::rgb(b[0], b[1], b[2]) });
        }
    }
    let (x0, y0) = ((cols - LOGO[0].len() as i32) / 2, rows / 2 - 9);
    for (y, row) in LOGO.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                let k = 0.8 + 0.2 * (x as f32 * 0.2 - clock as f32 * 0.05).sin();
                fill(f, x0 + x as i32, y0 + y as i32, 1, 1, [250.0 * k, 168.0 * k, 70.0 * k].map(|v| v as u8));
            }
        }
    }
    let y = y0 + 7;
    center(f, y, "沈 泥 の 潜 工", PALE);
    center(f, y + 2, "沈んだ錬金工場の底で「心火」を見つけ出せ", DIM);
    if clock / 30 % 3 != 0 {
        center(f, y + 5, "[Enter] または クリックで潜航開始", GOLD);
    }
    center(f, y + 7, "[H] 遊び方    [B] 図鑑    [N] 消音    [Q] 終了", DIM);
    if ui.best > 0 {
        center(f, y + 9, &format!("自己ベスト {}", ui.best), PALE);
    }
    text(f, 1, rows - 1, "Ctrl + マイナスで文字を小さくすると視界が広がります", [104, 106, 124], None);
}
// ANCHOR_END: title

// ANCHOR: help
fn draw_help(f: &mut Frame, cols: i32, rows: i32) {
    fill(f, 0, 0, cols, rows, PANEL);
    let lines: [(&str, &str); 20] = [
        ("操作", ""),
        ("A / D", "移動"),
        ("W / Space", "ジェット(着地で燃料回復)"),
        ("マウス / 矢印", "照準"),
        ("左クリック / J", "ノズル発射"),
        ("右クリック / K", "タンクの中身を噴射"),
        ("F", "照準先の液体をタンクに吸う"),
        ("1-4 / Q / ホイール", "ノズル切替"),
        ("E", "拾う、買う、ハッチに入る"),
        ("Tab", "カートリッジの組み替え"),
        ("M / Esc / N", "地図 / 停止 / 消音"),
        ("B", "図鑑(弾、敵、アイテム、物質の詳細)"),
        ("心得", ""),
        ("油とガス", "火で燃え広がる。爆薬は連鎖して吹き飛ぶ"),
        ("水", "火を消し、溶岩を岩に変え、電気を通す"),
        ("酸", "岩も鋼も溶かす。敵にも自分にも効く"),
        ("冷媒", "水を凍らせる。熱い敵に有効"),
        ("翠液", "浸かると耐久が戻る。タンクで持ち運べる"),
        ("燐砂", "黄色い砂。集めて整備室で買い物"),
        ("", "日本語入力(IME)はオフにして遊んでください"),
    ];
    let x = (cols - 64).max(2) / 2;
    for (i, (k, v)) in lines.iter().enumerate() {
        let y = 1 + i as i32;
        if v.is_empty() {
            text(f, x, y, k, GOLD, None);
        } else {
            text(f, x + 2, y, k, [150, 220, 255], None);
            text(f, x + 22, y, v, PALE, None);
        }
    }
    text(f, x, rows - 1, "[Enter] 戻る", DIM, None);
}
// ANCHOR_END: help
