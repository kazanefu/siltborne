# 12. Enemies

One function handles all of them. The beginning is shared.

<!-- file: src/sim.rs add -->
**`src/sim.rs`** — add

```rust,ignore
{{#include ../../code/src/sim.rs:foes}}
```

- Enemies more than 190 pixels away do not move.
- Seeing you makes them `alert`; they check whether to give up only every 400 steps, so hiding behind a corner is not enough.
- Shots are collected in `shots` instead of being created at once, to avoid further requests while iterating over the creatures.

Walkers approach their target speed and jump when stuck. The keg carrier simply sets its own health to 0 when it is close. The explosion comes from the handling of its death.

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:foes_fly}}
```

Flyers get their character from the distance they keep:

| Enemy | Behavior |
|---|---|
| Lantern moth | Sways toward you |
| Acid jelly | Moves in pulses and drips acid from above |
| Riveter | Keeps 34–48 pixels away, and flashes before it fires |
| Frost orb | Circles around you |
| Rock eater | Digs straight through rock |

The flash is important. An attack without a warning is not difficult, it is unfair.

## The boss

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:boss}}
```

Below half health, the second phase begins and the time between attacks drops from 95 to 62 steps. Each cycle of 480 steps contains a dash, announced by a roar 30 steps earlier.

`.max(54.0)` limits how high it wants to fly. Without it, the boss flew into the tanks at the ceiling and weakened itself with the water.

## What they share

<!-- file: src/sim.rs cont -->
**`src/sim.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/sim.rs:foes_end}}
```

Of all creatures touching you, only the strongest does damage. Otherwise, being surrounded would kill you instantly.
