// ANCHOR: cues
//! Sound effects and music, all synthesized at startup.

use crate::{
    level::Place,
    rng::Rng,
    sim::{Cue, Fx, Run, Screen},
    ui::Ui,
};
use clione::prelude::*;
use clione_audio::{AudioPlayer, AudioPlugin, AudioSettings, AudioSource, PlaySound};
use std::f32::consts::TAU;

const RATE: u32 = 22_050;

const CUES: [(Cue, &str); 15] = [
    (Cue::Shot, "shot"), (Cue::Heavy, "heavy"), (Cue::Spray, "spray"), (Cue::Boom, "boom"), (Cue::Hit, "hit"),
    (Cue::Hurt, "hurt"), (Cue::Glim, "glim"), (Cue::Take, "take"), (Cue::Zap, "zap"), (Cue::Dry, "dry"),
    (Cue::Door, "door"), (Cue::Kill, "kill"), (Cue::Roar, "roar"), (Cue::Win, "win"), (Cue::Dead, "dead"),
];
const TRACKS: [&str; 6] = ["bgm0", "bgm1", "bgm2", "bgm3", "bgm_shop", "bgm_boss"];
// ANCHOR_END: cues

// ANCHOR: synth
fn sound(secs: f32, mut wave: impl FnMut(f32) -> f32) -> AudioSource {
    let n = (secs * RATE as f32) as u32;
    let v = (0..n).map(|i| {
        let t = i as f32 / RATE as f32;
        let env = (t / 0.004).min(1.0) * (1.0 - t / secs).powf(1.6);
        (wave(t) * env).clamp(-1.0, 1.0)
    });
    AudioSource::from_samples(1, RATE, v.collect::<Vec<f32>>()).expect("mono samples")
}

fn tri(p: f32) -> f32 {
    4.0 * (p - (p + 0.5).floor()).abs() - 1.0
}

fn synth(c: Cue) -> AudioSource {
    let mut r = Rng::new(c as u64 + 5);
    let mut low = 0.0f32;
    // Low-passed noise: a smaller k sounds deeper.
    let mut noise = move |k: f32| {
        low += (r.range(-1.0, 1.0) - low) * k;
        low
    };
    let sweep = |a: f32, b: f32, s: f32, t: f32| TAU * (a * t + (b - a) * t * t / (2.0 * s));
    match c {
        Cue::Shot => sound(0.11, |t| 0.28 * sweep(980.0, 260.0, 0.11, t).sin() + 0.2 * noise(0.5)),
        Cue::Heavy => sound(0.24, |t| 0.5 * sweep(300.0, 70.0, 0.24, t).sin() + 0.4 * noise(0.2)),
        Cue::Spray => sound(0.12, |_| 0.3 * noise(0.35)),
        Cue::Boom => sound(0.75, |t| 0.6 * sweep(120.0, 28.0, 0.75, t).sin() + 1.7 * noise(0.07)),
        Cue::Hit => sound(0.07, |t| 0.3 * sweep(520.0, 180.0, 0.07, t).sin() + 0.2 * noise(0.4)),
        Cue::Hurt => sound(0.2, |t| 0.4 * tri(210.0 * t - 260.0 * t * t) + 0.3 * noise(0.25)),
        Cue::Glim => sound(0.09, |t| 0.16 * (TAU * 1567.0 * t).sin() + 0.1 * (TAU * 2349.0 * t).sin()),
        Cue::Take => sound(0.32, |t| 0.3 * tri([392.0, 587.0, 880.0][((t / 0.08) as usize).min(2)] * t)),
        Cue::Zap => sound(0.26, |t| 0.4 * (sweep(1900.0, 300.0, 0.26, t) + 6.0 * (TAU * 93.0 * t).sin()).sin()),
        Cue::Dry => sound(0.06, |t| 0.2 * tri(130.0 * t)),
        Cue::Door => sound(0.8, |t| 0.4 * tri(72.0 * t) + 0.7 * noise(0.05)),
        Cue::Kill => sound(0.22, |t| 0.3 * tri(330.0 * t - 520.0 * t * t) + 0.4 * noise(0.3)),
        Cue::Roar => sound(1.3, |t| 0.5 * (TAU * 55.0 * t + 5.0 * (TAU * 31.0 * t).sin()).sin() + 1.2 * noise(0.06)),
        Cue::Win => sound(1.6, |t| 0.3 * tri([262.0, 330.0, 392.0, 523.0, 659.0][((t / 0.18) as usize).min(4)] * t)),
        Cue::Dead => sound(1.3, |t| 0.4 * tri(220.0 * t - 70.0 * t * t) + 0.4 * noise(0.05)),
    }
}
// ANCHOR_END: synth

// ANCHOR: music
/// Generates a seamless ambient loop from a random walk over a scale.
fn music(track: usize) -> AudioSource {
    // Root note, seconds per step, and scale of each track.
    let (root, beat, scale): (f32, f32, &[i32]) = [
        (55.0, 0.42, &[0, 3, 5, 7, 10][..]),
        (49.0, 0.34, &[0, 2, 3, 7, 8][..]),
        (61.7, 0.48, &[0, 2, 7, 9, 11][..]),
        (43.7, 0.30, &[0, 1, 5, 7, 8][..]),
        (65.4, 0.38, &[0, 4, 7, 9, 14][..]),
        (41.2, 0.21, &[0, 1, 3, 6, 7][..]),
    ][track];
    let steps = 64;
    let step = (beat * RATE as f32) as usize;
    let total = step * steps;
    let mut buf = vec![0.0f32; total];
    let mut r = Rng::new(9000 + track as u64);
    // Notes wrap around the end so that the loop has no seam.
    let mut add = |at: usize, secs: f32, hz: f32, vol: f32, soft: bool| {
        let n = (secs * RATE as f32) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let env = if soft { (std::f32::consts::PI * i as f32 / n as f32).sin() } else { (t / 0.01).min(1.0) * (-3.2 * t / secs).exp() * (1.0 - i as f32 / n as f32) };
            let w = if soft { (TAU * hz * t).sin() + 0.4 * (TAU * hz * 1.503 * t).sin() } else { tri(hz * t) };
            buf[(at + i) % total] += w * env * vol;
        }
    };
    let pitch = |deg: i32, oct: f32| {
        let k = scale[deg.rem_euclid(5) as usize] as f32 + 12.0 * deg.div_euclid(5) as f32;
        root * 2f32.powf(k / 12.0 + oct)
    };
    let mut bass = 0;
    let mut mel = 4;
    for s in 0..steps {
        if s % 16 == 0 {
            bass = [0, 3, 1, 2][s / 16];
            add(s * step, beat * 18.0, pitch(bass, 0.0), 0.16, true);
        }
        let every = if track == 5 { 2 } else { 4 };
        if s % every == 0 {
            add(s * step, beat * 2.4, pitch(bass, 0.0), 0.17, false);
        }
        if r.chance(if track == 5 { 0.7 } else { 0.42 }) {
            mel = (mel + r.int(-2, 3)).clamp(0, 9);
            add(s * step, beat * 3.5, pitch(mel, 2.0), 0.085, false);
        }
    }
    let v: Vec<f32> = buf.into_iter().map(|v| v.clamp(-1.0, 1.0)).collect();
    AudioSource::from_samples(1, RATE, v).expect("mono samples")
}
// ANCHOR_END: music

// ANCHOR: plugin
struct Music;

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AudioPlugin)
            .add_systems(ScheduleStage::Startup, setup)
            .add_systems(ScheduleStage::Update, play_cues)
            .add_systems(ScheduleStage::Update, pick_music);
    }
}

fn setup(ctx: &mut SystemContext) {
    let assets = ctx.resource_mut::<Assets<&'static str, AudioSource>>().unwrap();
    for (c, name) in CUES {
        assets.insert(name, synth(c));
    }
    for (i, name) in TRACKS.iter().enumerate() {
        assets.insert(name, music(i));
    }
    let e = ctx.spawn();
    ctx.commands().insert(e, Music);
    ctx.commands().insert(e, Playing(4));
    ctx.commands().insert(e, AudioPlayer::new(assets.get(&TRACKS[4]).unwrap()).with_looped(true).with_volume(0.4));
}

fn play_cues(ctx: &mut SystemContext) {
    let fx = ctx.resource_mut::<Fx>().unwrap();
    let assets = ctx.resource::<Assets<&'static str, AudioSource>>().unwrap();
    let mut out = ctx.message_writer::<PlaySound>();
    let mut done: Vec<Cue> = Vec::new();
    for c in fx.cues.drain(..) {
        // One instance per tick is enough; more would only clip.
        if done.contains(&c) {
            continue;
        }
        done.push(c);
        let name = CUES.iter().find(|q| q.0 == c).unwrap().1;
        let vol = match c {
            Cue::Shot | Cue::Hit | Cue::Spray => 0.3,
            Cue::Glim => 0.22,
            _ => 0.6,
        };
        let speed = 0.92 + (done.len() * 37 % 17) as f32 * 0.01;
        out.write(PlaySound::new(assets.get(&name).unwrap()).with_volume(vol).with_speed(speed));
    }
}

fn pick_music(ctx: &mut SystemContext) {
    let run = ctx.resource::<Run>().unwrap();
    let screen = *ctx.resource::<State<Screen>>().unwrap().get();
    let muted = ctx.resource::<Ui>().unwrap().muted;
    ctx.resource_mut::<AudioSettings>().unwrap().muted = muted;
    if screen == Screen::Codex {
        return; // Keep playing whatever the screen below chose.
    }
    let assets = ctx.resource::<Assets<&'static str, AudioSource>>().unwrap();
    let track = match (screen, run.place) {
        (Screen::Title | Screen::Help | Screen::Win, _) | (_, Place::Workshop(_)) => 4,
        (_, Place::Depth(d)) => d,
        (_, Place::Arena) => 5,
    };
    let mut q = ctx.query_mut::<(&mut AudioPlayer, With<Music>, &mut Playing)>();
    for (_, (p, _, now)) in q.iter_mut() {
        if now.0 != track {
            now.0 = track;
            p.source = assets.get(&TRACKS[track]).unwrap();
        }
    }
}

/// Index of the current track.
struct Playing(usize);
// ANCHOR_END: plugin
