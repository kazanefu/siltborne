# 6. A world that moves

`PixelWorld` of `clione_pxphysics` computes falling, flowing, reactions, and flying debris. We wrap it in `Grid` for three reasons:

- The game can speak in its own words (`Mat`).
- We can add what only this game needs, such as fog and conduction.
- If the engine changes, only this file does.

<!-- file: src/grid.rs new -->
**`src/grid.rs`** — new file

```rust,ignore
{{#include ../../code/src/grid.rs:struct}}
```

`explored` remembers what the player has seen, once per 4x4 pixels. A finer grid would look nearly the same and only be larger.

## Reading

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:access}}
```

Everything outside the world reads as `Bedrock`, so callers need no checks at the edges.

## Writing

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:change}}
```

## Advancing

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:step}}
```

After the engine's step, we do two more things.

- **Detonations**: `count` first tells whether there is any `primer`, and only then do we look for its position. Usually, the cheap count is all.
- **Moss**: we look at just 8 random places per step, and wet moss spreads to nearby rock. Given time, that is enough.

We call `step` ourselves instead of using the engine's `PixelPhysicsPlugin`, because the world must advance **after** projectiles and explosions, and because the game decides when it is paused.

## Digging and blasting

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:dig}}
```

`blast` uses the engine's `explode`, but `dig` is our own. `explode` throws all powder away without removing any, so a drill in sand would be buried forever. `dig` removes most of it and throws a little. Glim and liquids always survive: if money disappeared, digging would be a loss.

`collapse_fragments` at the end turns pieces without support into falling rubble.

## Electricity

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:conduct}}
```

A breadth-first search lists the connected conductive cells. `limit` caps the work for large lakes.

## Questions asked by moving things

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:queries}}
```

`walk` moves a box and returns where it stopped and what it hit. The engine also handles climbing steps of up to 3 pixels.

## Tests

<!-- file: src/grid.rs add -->
**`src/grid.rs`** — add

```rust,ignore
{{#include ../../code/src/grid.rs:tests}}
```

They check that the amount of water stays the same, that a settled world stops computing (`is_at_rest`), that oil floats, and more. The second one is especially important: a single material that never rests makes a large level slow.

## Play in the sandbox

Replace `src/main.rs` with something you can touch. The real game replaces it later.

<!-- file: src/main.rs new -->
**`src/main.rs`** — new file

```rust,ignore
{{#include ../../code/stages/sandbox.rs}}
```

**Checkpoint**

<!-- run: cargo test -->
```console
cargo test
```

Seven tests pass. Warnings about unused code are expected, because the callers do not exist yet.

```console
cargo run
```

| Input | Action |
|---|---|
| `1`–`9`, `0` | Sand, water, oil, fire, lava, acid, explosive, rock, coolant, gas |
| Left button | Place |
| Right button | Erase |
| `B` | Explosion at the mouse |
| `Esc` | Quit |

Collect oil and light it, or blast both ends of a rock bridge. **If this is not fun yet, it is worth adjusting the numbers of chapter 5 before moving on**, because matter is the protagonist.
