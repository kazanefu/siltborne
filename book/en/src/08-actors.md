# 8. Creatures and items

This chapter is mostly data. Behavior follows from chapter 11 on.

<!-- file: src/actors.rs new -->
**`src/actors.rs`** — new file

```rust,ignore
{{#include ../../code/src/actors.rs:numbers}}
```

These are the numbers for enemy attacks, harm to bodies, and healing. As with the weapons, both the rules and the encyclopedia read them. Values such as `BURN_HARM` are per step; multiply them by 60 for the damage per second.

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:breed}}
```

The hero and the enemies are the same `Creature`. What differs is in a table.

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:breeds}}
```

Sprites are text: one character is one pixel, and `.` is transparent. Without image files, even changes to the art are readable in a diff. **Keep the sprite the same size as `w` and `h`**, which are what collisions use.

`immune` tells which liquids do nothing to a creature. The exceptions are in one place instead of being scattered over the rules.

`blood` is what a creature spills when it dies: fire for the moth, acid for the jellyfish, oil for the riveter. Kill a moth near oil and you have a blaze. The character of an enemy comes from its matter, not from special code.

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:palette}}
```

## The state of a creature

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:creature}}
```

`burn`, `chill`, and so on count the remaining steps of an effect. At 0 it is over, so nothing has to manage starting and stopping. `grace` is the invulnerability after a hit.

## Moving along the terrain

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:slide}}
```

Positions are fractional, but collisions use them rounded down. With fractional collisions, a body that is slightly off would be one pixel wider and no longer fit into gaps of its own size. Moving sideways first and vertically second matters too; doing both at once gets stuck on corners.

## Being buried

In this world, sand falls on you and the water around you freezes.

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:unbury}}
```

First, whatever overlaps the body is moved away, and powder goes above the head. Deleting it would make sand disappear each time. Only if bedrock still overlaps does the body itself move to a free place nearby.

## Projectiles, refits, items

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:proj}}
```

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:refit}}
```

<!-- file: src/actors.rs add -->
**`src/actors.rs`** — add

```rust,ignore
{{#include ../../code/src/actors.rs:loot}}
```

A `Spark` is either a visual spark or flying matter. With `mat`, it becomes that material where it lands.

Add one line to `src/main.rs`:

<!-- mod: actors -->
**`src/main.rs`** — add at the end of the `mod` list

```rust,ignore
mod actors;
```

**Checkpoint**

<!-- run: cargo build -->
```console
cargo build
```
