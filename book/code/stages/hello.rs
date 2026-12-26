//! Stage 1: a window, one line of text, and a way out.

use clione::{prelude::*, terminal_size};

fn main() {
    let size = terminal_size().expect("run this in a terminal");
    let mut app = App::new();
    app.add_plugins(DefaultPlugin { output_frame_size: size })
        .add_systems(ScheduleStage::Update, quit);
    app.add_systems_in_set(ScheduleStage::RenderPrepare, RenderSpritesSet, draw).expect("draw system");
    app.run();
}

fn draw(ctx: &mut SystemContext) {
    let out = ctx.resource_mut::<OutputFrame>().unwrap();
    for (i, c) in "Hello, silt!  [Q] quit".chars().enumerate() {
        let cell = Cell { glyph: Some(c), foreground: Color::rgb(255, 206, 66), background: Color::rgb(15, 17, 25) };
        out.frame.set(Vec2i::new(2 + i as i32, 1), cell);
    }
}

fn quit(ctx: &mut SystemContext) {
    let keys = ctx.resource::<KeyboardInput>().unwrap();
    if keys.quit_requested() || keys.just_pressed(Key::Char('q')) {
        ctx.resource_mut::<AppExit>().unwrap().request();
    }
}
