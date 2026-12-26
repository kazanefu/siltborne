//! SILTBORNE: a falling-matter action roguelite for the terminal, built on Clione.

mod actors;
mod grid;
mod gun;
mod level;
mod mat;
mod rng;
mod sfx;
mod sim;
#[cfg(test)]
mod tests;
mod term;
mod ui;
mod view;

use clione::{DefaultRenderPlugin, clione_core::CorePlugins, prelude::*};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    process::ExitCode,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Everything except the terminal and the audio device.
fn build_game(size: Size, seed: Option<u64>) -> App {
    let mut app = App::new();
    app.add_plugins(CorePlugins)
        .add_plugins(DefaultRenderPlugin { output_frame_size: ui::frame_size(size) })
        .add_plugins(InputPlugin)
        .insert_resource(FixedTime::new(Duration::from_micros(16_667)));
    sim::install(&mut app);
    ui::install(&mut app, seed);
    app
}

struct Limiter(Instant);

fn limit_frame_rate(ctx: &mut SystemContext) {
    let l = ctx.resource_mut::<Limiter>().unwrap();
    if let Some(rest) = Duration::from_micros(16_600).checked_sub(l.0.elapsed()) {
        std::thread::sleep(rest);
    }
    l.0 = Instant::now();
}

fn main() -> ExitCode {
    let mut seed = None;
    let mut mute = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" => match args.next().and_then(|s| s.parse().ok()) {
                Some(s) => seed = Some(s),
                None => {
                    eprintln!("--seed には数値を指定してください");
                    return ExitCode::FAILURE;
                }
            },
            "--mute" => mute = true,
            _ => {
                println!("使い方: siltborne [--seed 数値] [--mute]");
                return ExitCode::SUCCESS;
            }
        }
    }
    let (w, h) = match crossterm::terminal::size() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ターミナルの大きさを取得できません: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Panic messages would vanish with the alternate screen, so show them afterwards.
    let report = Arc::new(Mutex::new(String::new()));
    let sink = report.clone();
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut s) = sink.lock() {
            s.push_str(&format!("{info}\n"));
        }
    }));
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut app = build_game(Size::new(w, h), seed);
        app.add_plugins(sfx::SfxPlugin)
            .add_plugins(term::TermInputPlugin)
            .add_plugins(term::TermRenderPlugin)
            .insert_resource(Limiter(Instant::now()))
            .add_systems(ScheduleStage::Render, limit_frame_rate);
        app.world_mut().resource_mut::<ui::Ui>().unwrap().muted = mute;
        app.run();
    }));
    if result.is_err() {
        eprintln!("内部エラーで終了しました:\n{}", report.lock().map(|s| s.clone()).unwrap_or_default());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
