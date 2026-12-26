//! Stage 3: flies over the generated levels. Replaced later by the real game.

mod actors;
mod grid;
mod gun;
mod level;
mod mat;
mod rng;

use clione::{prelude::*, terminal_size};
use level::{Level, Place};

struct Tour {
    place: Place,
    seed: u64,
    cam: (i32, i32),
}

fn main() {
    let size = terminal_size().expect("run this in a terminal");
    let mut app = App::new();
    app.add_plugins(DefaultPlugin { output_frame_size: size })
        .insert_resource(InputSettings::game())
        .insert_resource(level::build(Place::Depth(0), 1))
        .insert_resource(Tour { place: Place::Depth(0), seed: 1, cam: (0, 0) })
        .add_systems(ScheduleStage::Update, fly);
    app.add_systems_in_set(ScheduleStage::RenderPrepare, RenderSpritesSet, draw).expect("draw system");
    app.run();
}

fn fly(ctx: &mut SystemContext) {
    let keys = ctx.resource::<KeyboardInput>().unwrap();
    let tour = ctx.resource_mut::<Tour>().unwrap();
    let level = ctx.resource_mut::<Level>().unwrap();
    if keys.quit_requested() || keys.just_pressed(Key::Escape) {
        ctx.resource_mut::<AppExit>().unwrap().request();
    }
    let axis = |minus: Key, plus: Key| i32::from(keys.pressed(plus)) - i32::from(keys.pressed(minus));
    tour.cam.0 = (tour.cam.0 + 3 * axis(Key::Left, Key::Right)).clamp(0, level.grid.w - 1);
    tour.cam.1 = (tour.cam.1 + 3 * axis(Key::Up, Key::Down)).clamp(0, level.grid.h - 1);
    let next = if keys.just_pressed(Key::Enter) {
        // Past the arena, the tour starts over.
        if tour.place == Place::Arena { Place::Depth(0) } else { tour.place.next() }
    } else if keys.just_pressed(Key::Char('r')) {
        tour.seed += 1;
        tour.place
    } else {
        return;
    };
    tour.place = next;
    tour.cam = (0, 0);
    *level = level::build(next, tour.seed);
}

fn draw(ctx: &mut SystemContext) {
    let tour = ctx.resource::<Tour>().unwrap();
    let level = ctx.resource::<Level>().unwrap();
    let out = ctx.resource_mut::<OutputFrame>().unwrap();
    let size = out.frame.size();
    let color = |x: i32, y: i32| {
        let (x, y) = (x + tour.cam.0, y + tour.cam.1);
        let near = |px: f32, py: f32| (px as i32 - x).abs() < 3 && (py as i32 - y).abs() < 3;
        let [r, g, b] = if level.foes.iter().any(|(_, fx, fy)| near(*fx, *fy)) {
            [255, 60, 60]
        } else if level.items.iter().any(|i| near(i.x, i.y)) {
            [90, 255, 220]
        } else {
            level.grid.color(x, y).unwrap_or([14, 15, 22])
        };
        Color::rgb(r, g, b)
    };
    for y in 0..i32::from(size.height) {
        for x in 0..i32::from(size.width) {
            let cell = Cell { glyph: Some('▀'), foreground: color(x, y * 2), background: color(x, y * 2 + 1) };
            out.frame.set(Vec2i::new(x, y), cell);
        }
    }
    let label = format!(" {} / seed {} ", tour.place.name(), tour.seed);
    let mut x = 1;
    for c in label.chars() {
        out.frame.set(Vec2i::new(x, 0), Cell { glyph: Some(c), foreground: Color::rgb(255, 206, 66), background: Color::rgb(15, 17, 25) });
        // The next cell of a double-width character must stay empty.
        if clione::char_width(c) == 2 {
            out.frame.set(Vec2i::new(x + 1, 0), Cell { glyph: Some(Cell::WIDE_TAIL), foreground: Color::Default, background: Color::rgb(15, 17, 25) });
        }
        x += i32::from(clione::char_width(c));
    }
}
