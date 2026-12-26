# 14. Explosions, splashes, and bodies

## Explosions

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:detonate}}
```

Up to 6 of the detonations found by the world in chapter 6 become explosions per step, and the rest are dropped. This keeps a burning magazine from blowing up in a single frame.

`std::mem::take` removes the queue before we iterate, so an enemy killed by the blast may queue another one. It is handled in the next step.

## Flying matter

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:sparks}}
```

A spark with matter becomes one pixel where it hits terrain or a body. What you spray cannot hit you for its first 14 steps, or you would soak yourself.

## What a body touches

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:soak}}
```

We look one pixel beyond the body and count what is there.

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:status}}
```

Here the pillar "matter is the protagonist" becomes real:

- Water and coolant put out the fire and make you `wet`; while wet, you do not catch fire.
- The boss loses health according to how much water touches it.
- `killer` records the cause for the final screen.

## Death

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:death}}
```

Enemies scatter their `blood` and some glim. The keg carrier queues a large explosion. With reserve power, the hero returns once.

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:boss_down}}
```

When the boss dies, a platform appears in the middle and carries the Heartflame. It must not fall into the lava where nobody can take it.

## The end of a step

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:finish}}
```

After victory or defeat, the screen stays for 75 steps to let the moment breathe.

Add one line to `src/main.rs` (the viewer of chapter 9) and build:

<!-- mod: sim -->
**`src/main.rs`** — add at the end of the `mod` list

```rust,ignore
mod sim;
```

**Checkpoint**

<!-- run: cargo build -->
```console
cargo build
```

There are many warnings about unused code. As long as there is no error, all is well.
