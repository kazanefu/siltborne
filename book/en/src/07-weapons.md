# 7. Weapons made of parts

A weapon consists of a **nozzle** and the **cartridges** in its slots. The slots are read from left to right until there is something to fire.

```text
[Force] [Twin] [Spark] [Bomb]
   │      │       └──────┴─ these two are fired together
   │      └ combines the next two shots
   └ +60% damage for the shots that follow
```

There are only four roles:

| Role | Effect |
|---|---|
| `Shot` | Creates one shot |
| `Mod` | Improves the following shots of the same trigger pull |
| `Link(n)` | Asks for n-1 more shots |
| `Fuse` | Puts the shot after next inside the next one, released on impact |

<!-- file: src/gun.rs new -->
**`src/gun.rs`** — new file

```rust,ignore
{{#include ../../code/src/gun.rs:types}}
```

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:numbers}}
```

`Flight` is how a shot flies and how hard it hits. Damage and radii get a name here instead of being written where they are used. The rules in chapter 13 and the encyclopedia in chapter 16 read the same values, so tuning cannot make the descriptions wrong.

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:info}}
```

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:table}}
```

`tier` is the first depth where a cartridge appears. Powerful and accident-prone ones come later.

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:cart}}
```

`CARTS[self as usize]` relies on the `enum` and the table having the same order. A test guards it, because a mismatch would show the wrong description.

## Shots and nozzles

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:shot}}
```

The key is that a `Shot` contains a `Vec<Shot>`. This is how a fuse makes a shot inside a shot. Everything is decided at the moment of firing, and the impact only has to unpack it.

## Making one

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:nozzle}}
```

A random nozzle uses the same shot for 80% of its load. Fully random loads have no character. The warp shot is never preloaded, because firing it right after picking it up causes accidents.

## Firing

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:fire}}
```

After the last cartridge, it starts over and waits for the long `reload` instead of `delay`. Short loads come around sooner, so they have a point too.

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:draw}}
```

`need` is the number of shots still missing. Links increase it, shots decrease it. After a fuse, the shot calls `draw` recursively to fill its payload. The payload does not inherit the outer modifiers; otherwise, one modifier would count many times.

Cartridges that need more pressure than there is are skipped and noted in `starved`, so that we can play a dry click.

<!-- file: src/gun.rs add -->
**`src/gun.rs`** — add

```rust,ignore
{{#include ../../code/src/gun.rs:tests}}
```

Add one line at the end of the `mod` list in `src/main.rs`:

<!-- mod: gun -->
**`src/main.rs`** — add at the end of the `mod` list

```rust,ignore
mod gun;
```

**Checkpoint**

<!-- run: cargo test -->
```console
cargo test
```

There are 11 tests now.
