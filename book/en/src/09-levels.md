# 9. Generating levels

Four depths, the workshops, and the boss arena.

<!-- file: src/level.rs new -->
**`src/level.rs`** — new file

```rust,ignore
{{#include ../../code/src/level.rs:place}}
```

`FOES` lists what lives at each depth. An enemy that is listed twice appears twice as often.

`next` is the whole progression: depth → workshop → next depth, and `Arena` at the end.

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:level}}
```

## Smooth randomness

Caves need random values that are similar next to each other. We put random numbers on a lattice and interpolate.

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:noise}}
```

`fbm` adds three layers of different size: the shape of the caves plus the roughness of their walls.

## Brushes

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:brushes}}
```

`disc` takes a function, so it can dig, pour, and reopen passages.

## A route that always exists

Noise alone does not guarantee a way to the exit. So we send a digger that staggers toward its goal.

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:tunnel}}
```

`d * 0.16` is how strongly it turns toward the goal, and `±0.42` is how much it staggers. More of the first gives straight lines, less gives a maze. It returns its path so that we can dig it again later.

## A depth

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:depth}}
```

Three noise maps: `caves` for open space, `veins` for where veins are, `kinds` for what they contain. `v < 0.245` sets the amount of glim. It started at 0.2, which produced depths where you could not afford anything.

The rest belongs to the same function. First, the route from start to exit, and side tunnels:

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:route}}
```

Sealed tanks that spill when broken, never on the route:

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:tanks}}
```

Liquids in open space. Where they settle is up to the simulation:

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:pools}}
```

Seven rooms with rewards:

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:rooms}}
```

Their walls may block the route, so `reopen` digs it again.

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:settle}}
```

This is the most important part. We **run the world for 260 steps to let it settle**, and then call `reopen` once more, because flowing water can touch coolant and freeze in the way. It also means that liquids do not go wild the moment you arrive.

Enemies come last:

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:foes}}
```

None within 60 pixels of the start, walkers are lowered to the floor, and nobody is placed in a liquid.

## The workshop and the arena

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:workshop}}
```

Three refits are offered and you choose one. `swap_remove` makes sure they differ.

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:arena}}
```

The tanks at the ceiling are tools: shoot them, and water rains on the boss. The verdant fluid at the lower left heals you.

## Proving that it can be finished

<!-- file: src/level.rs add -->
**`src/level.rs`** — add

```rust,ignore
{{#include ../../code/src/level.rs:tests}}
```

For 12 seeds × 4 depths, a breadth-first search moves a 5x6 box, about the size of the hero (5x7), to the exit. Never trust a generator by looking at it. **If one level in a thousand is a dead end, somebody will get it.**

## Take a look

<!-- file: src/main.rs new -->
**`src/main.rs`** — new file

```rust,ignore
{{#include ../../code/stages/viewer.rs}}
```

**Checkpoint**

<!-- run: cargo test -->
```console
cargo test
```

There are 13 tests now. Then use `cargo run` to fly around.

| Input | Action |
|---|---|
| Arrow keys | Move |
| `Enter` | Next place |
| `R` | Another seed |
| `Esc` | Quit |

Red spots are enemies, and cyan spots are items.
