# 10. The foundation of the rules

From here to chapter 14, we write `src/sim.rs`. **It compiles only when chapter 14 is complete.**

## Screens and cues

<!-- file: src/sim.rs new -->
**`src/sim.rs`** — new file

```rust,ignore
{{#include ../../code/src/sim.rs:screen}}
```

A `Cue` is a kind of sound to play. The rules never play sound; they only leave a cue. The same code therefore runs in tests without an audio device.

## Input

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:controls}}
```

This answers the problem from chapter 4. Held inputs such as `left` are overwritten every frame. One-time inputs such as `interact` and `cycle` are kept until the rules use and clear them, so none is lost or doubled.

## Progress

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:run}}
```

Everything that survives a change of level is in `Run`. Starting over is one assignment of `Run::new`, so nothing can be forgotten. `ending` is 0 while playing, and otherwise counts the steps since victory (positive) or defeat (negative).

## Effects

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:fx}}
```

Explosions do not happen at once but are queued in `blasts`. This avoids changing terrain and creatures in the middle of handling a projectile, and makes chain reactions easy. There are at most 2500 sparks.

## The order

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:install}}
```

Systems run in the order of registration:

1. `load_level` — changes the level
2. `drive_player` → `drive_foes` — decisions and movement
3. `fly_projectiles` → `detonate` → `fly_sparks` — projectiles, explosions, flying matter
4. `soak_creatures` — effects of touched matter, and death
5. `finish_run`, `settle_items`
6. `step_grid` — finally, the world advances by one step

Most ask `running` first whether the game is being played, so the world stops while you use the editor, the map, or the encyclopedia.

## Loading a level

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:load}}
```

It takes `&mut World`, so despawning and spawning are immediate. Only the hero stays, with health and refits. The condition `steps > 0` discards the old hero at the start of a new run.

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:helpers}}
```
