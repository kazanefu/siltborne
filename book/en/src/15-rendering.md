# 15. Drawing the world

<!-- file: src/view.rs new -->
**`src/view.rs`** — new file

```rust,ignore
{{#include ../../code/src/view.rs:view}}
```

## Text and rectangles

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:text}}
```

Japanese characters take two cells. Put the character into the left one and `Cell::WIDE_TAIL` into the right one, and the engine keeps the columns aligned. Text without a background keeps the background of the picture below.

## The color of matter

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:color}}
```

The engine already varies the color of each pixel. We add three things: a brick pattern behind the air, waves in some liquids, and a bright upper edge on the ground. The edge alone makes footholds easy to see.

## Light

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:light}}
```

A ray for every pixel would be slow, so we approximate.

1. Treat 2x2 pixels as one cell and put in the brightness of the light sources.
2. Sweep four times, alternating between top-left to bottom-right and back, and update each cell with its neighbor's light minus a loss.
3. The loss is small in air (0.019) and large in solids (0.15).

It gets dark behind walls, and light bends around corners.

## The camera

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:camera}}
```

It looks a little ahead toward the aim and closes 16% of the distance per frame. `snap` jumps at once when the level changes.

## The whole picture

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:world}}
```

Everything that moves is a candidate for a light source. Then the terrain is painted:

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:compose}}
```

- What was lit once is `explored` and stays faintly visible.
- Brightness is rounded to 14 levels. Only changed cells are sent to the terminal; with smooth brightness, every cell would change every frame. **This is about the amount of output, not about looks.**

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:effects}}
```

Finally, two pixels become one cell:

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:halfblock}}
```

## Creatures and items

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:creature}}
```

Status effects tint the body. On sprites this small, color says more than an icon.

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:item}}
```

## The map

<!-- file: src/view.rs add -->
**`src/view.rs`** — add

```rust,ignore
{{#include ../../code/src/view.rs:map}}
```

The whole world, sampled at a scale that fits the screen, with unexplored places hidden.

Add one line to `src/main.rs`:

<!-- mod: view -->
**`src/main.rs`** — add at the end of the `mod` list

```rust,ignore
mod view;
```

**Checkpoint**

<!-- run: cargo build -->
```console
cargo build
```
