# 13. Projectiles

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:projectiles}}
```

Homing changes the direction and keeps the speed. Without restoring it, every turn would accelerate the shot.

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:trail}}
```

## No tunneling

Fast shots cover 4 pixels or more per step. Moving them at once would skip thin walls, so they advance about one pixel at a time.

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:collide}}
```

At a wall, the order is **dig → bounce → hit**. A digging shot becomes an ordinary one when its budget `dig` is used up. To bounce, we test moving only sideways and only vertically, which tells the direction of the wall.

## Impact

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:impact}}
```

`p.dead` is set first because despawning takes effect later. Frost turns water into ice and lava into rock, and lightning uses `conduct` to reach everyone who touches the connected water or steel. That includes you.

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:released}}
```

The contents of fuses are released after all projectiles have been handled. Warping first looks for a place near the impact where the body fits.
