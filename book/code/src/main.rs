// ANCHOR: all
//! SILTBORNE: a falling-matter action roguelite for the terminal, built on Clione.

mod actors;
mod codex;
mod grid;
mod gun;
mod level;
mod mat;
mod rng;
mod sfx;
mod sim;
#[cfg(test)]
mod tests;
mod ui;
mod view;

use clione::{DefaultRenderPlugin, clione_core::CorePlugins, prelude::*, terminal_size};
use std::{process::ExitCode, time::Duration};

/// Everything except the terminal and the audio device.
fn build_game(size: Size, seed: Option<u64>) -> App {
    let mut clock = FixedTime::new(Duration::from_micros(16_667));
    // A slow computer slows the game down instead of blocking it.
    clock.set_max_steps(Some(4));
    let max = ui::MAX_FRAME;
    let mut app = App::new();
    app.add_plugins(CorePlugins)
        .add_plugins(DefaultRenderPlugin { output_frame_size: Size::new(size.width.min(max.width), size.height.min(max.height)) })
        .add_plugins(FrameResizePlugin { max_size: max })
        .add_plugins(InputPlugin)
        .insert_resource(InputSettings::game())
        .insert_resource(clock);
    sim::install(&mut app);
    ui::install(&mut app, seed);
    app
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
    let size = match terminal_size() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ターミナルの大きさを取得できません: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut app = build_game(size, seed);
    app.add_plugins(sfx::SfxPlugin)
        .add_plugins(TerminalInputPlugin)
        .add_plugins(TerminalRenderPlugin)
        .insert_resource(FrameRateLimit::fps(60.0));
    app.world_mut().resource_mut::<ui::Ui>().unwrap().muted = mute;
    app.run();
    ExitCode::SUCCESS
}
// ANCHOR_END: all
