# 11. The hero

This is one long function, shown in parts. Paste them in order.

## Movement

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:player}}
```

- Horizontal speed approaches its target by a fraction each step. A smaller `grip` in the air gives inertia.
- The jet uses fuel, which returns quickly on the ground and slowly in the air. That is the reason to look for footholds.
- In water, gravity and top speed drop, and swimming costs no fuel.

## Collecting glim

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:glim}}
```

Money is part of the terrain. We remove the pixels we touch and count them.

## The tank

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:tank}}
```

It holds one material at a time. Spraying just throws the matter with `fling`; there is no special water bullet. Water puts out fire and oil burns, because the matter decides.

## Shooting

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:weapons}}
```

If the muzzle is inside a wall, the shot starts at the nearest free point toward the body. Otherwise, shots would come out inside walls when you stand close to them.

## Interacting

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:interact}}
```

`std::mem::take(&mut ctl.interact)` is the "keep until used" input. If you cannot carry another nozzle, the one in your hand is left behind.

## Creating shots

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:launch}}
```

Water, oil, and sand throw matter directly. Everything else becomes a `Proj` from the values of `flight` in chapter 7, changed by the modifiers.
