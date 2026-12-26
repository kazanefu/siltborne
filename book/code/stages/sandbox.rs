//! Stage 2: a sandbox to play with the materials. Replaced later by the real game.

mod grid;
mod mat;
mod rng;

use clione::{prelude::*, terminal_size};
use grid::Grid;
use mat::Mat;

/// The materials on the keys 1 to 9 and 0.
const BRUSHES: [Mat; 10] = [
    Mat::Sand, Mat::Water, Mat::Oil, Mat::Fire, Mat::Lava, Mat::Acid, Mat::Powder, Mat::Rock, Mat::Coolant, Mat::Gas,
];

struct Brush(Mat);

fn main() {
    let size = terminal_size().expect("run this in a terminal");
    let mut app = App::new();
    app.add_plugins(DefaultPlugin { output_frame_size: size })
        .insert_resource(InputSettings::game())
        .insert_resource(Grid::new(i32::from(size.width), i32::from(size.height) * 2, 0, 1))
        .insert_resource(Brush(Mat::Sand))
        .add_systems(ScheduleStage::Update, paint)
        .add_systems(ScheduleStage::FixedUpdate, step);
    app.add_systems_in_set(ScheduleStage::RenderPrepare, RenderSpritesSet, draw).expect("draw system");
    app.run();
}

fn paint(ctx: &mut SystemContext) {
    let keys = ctx.resource::<KeyboardInput>().unwrap();
    let mouse = ctx.resource::<MouseInput>().unwrap();
    let brush = ctx.resource_mut::<Brush>().unwrap();
    let grid = ctx.resource_mut::<Grid>().unwrap();
    if keys.quit_requested() || keys.just_pressed(Key::Escape) {
        ctx.resource_mut::<AppExit>().unwrap().request();
    }
    for (key, m) in "1234567890".chars().zip(BRUSHES) {
        if keys.just_pressed(Key::Char(key)) {
            brush.0 = m;
        }
    }
    let Some(at) = mouse.position() else { return };
    // One terminal cell is two pixels high.
    let (x, y) = (at.x, at.y * 2);
    let m = if mouse.pressed(MouseButton::Left) {
        brush.0
    } else if mouse.pressed(MouseButton::Right) {
        Mat::Air
    } else {
        if keys.just_pressed(Key::Char('b')) {
            grid.blast(x, y, 10, 97.0);
        }
        return;
    };
    for dy in -2..=2 {
        for dx in -2..=2 {
            grid.set(x + dx, y + dy, m);
        }
    }
}

fn step(ctx: &mut SystemContext) {
    let grid = ctx.resource_mut::<Grid>().unwrap();
    grid.step();
    for (x, y) in std::mem::take(&mut grid.detonations) {
        grid.blast(x, y, 7, 97.0);
    }
}

fn draw(ctx: &mut SystemContext) {
    let grid = ctx.resource::<Grid>().unwrap();
    let out = ctx.resource_mut::<OutputFrame>().unwrap();
    let color = |x: i32, y: i32| {
        let [r, g, b] = grid.color(x, y).unwrap_or([14, 15, 22]);
        Color::rgb(r, g, b)
    };
    for y in 0..grid.h / 2 {
        for x in 0..grid.w {
            let cell = Cell { glyph: Some('▀'), foreground: color(x, y * 2), background: color(x, y * 2 + 1) };
            out.frame.set(Vec2i::new(x, y), cell);
        }
    }
}
