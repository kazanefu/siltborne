# 5. Random numbers and materials

## Random numbers

A small generator of our own is enough. The point is that the same seed always creates the same level.

<!-- file: src/rng.rs new -->
**`src/rng.rs`** — new file

```rust,ignore
{{#include ../../code/src/rng.rs:all}}
```

The mixing in `new` has a purpose. Generators of the xorshift family start with similar values for similar seeds such as 1, 2, and 3, so the bits are scattered first. The final `| 1` prevents the state 0, which would return 0 forever.

## The kinds of matter

<!-- file: src/mat.rs new -->
**`src/mat.rs`** — new file

```rust,ignore
{{#include ../../code/src/mat.rs:enum}}
```

`Kind`, the way something moves, is the engine's `MaterialKind` under another name. The six values `Empty`, `Solid`, `Powder`, `Liquid`, `Gas`, and `Fire` decide how it falls.

Next, the properties of one material:

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:info}}
```

`m` fills in the defaults. Because it is a `const fn`, the following table needs no initialization at run time.

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:table}}
```

`..m(...)` says "the defaults, except for these" in one line. To add a material, this table is nearly all you touch. How to choose the numbers:

- **Density**: heavier sinks. Oil (80) floats on water (100); glim (230) sinks through everything.
- **Hardness**: compared with the power of explosions and drills. 255 for bedrock is special and means "never".
- **Flammability**: in 1/256. Wood with 9 smolders, gas with 255 burns at once.
- **Glow**: above 0, it lights its surroundings (chapter 15).

Each depth has its own rock color, so that going down feels like progress:

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:rocks}}
```

## Translating for the engine

`clione_pxphysics` identifies materials by a `MaterialId`. We keep a table between `Mat` and these identifiers.

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:substances}}
```

Two ideas are at work here.

**The numbers match.** Everything except air (`EMPTY`, number 0) is added in the order of `Mat::ALL`, so identifiers and `Mat` agree. Converting back is one array lookup.

**There are four kinds of fire.** For the rules they are all "fire", but internally we distinguish the ordinary fire, a small `flame` that goes out quickly, the `fuse` of burning explosive, and the `primer` that marks a detonation. Burning explosive becomes `fuse`, and after 14 steps it turns into `primer` with a probability of 9%. The world finds the `primer` and lets it explode (chapter 6). The engine does not report that something burned down, so a change of material does.

Burning and lifetimes:

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:decays}}
```

Steam turns back into water with a probability of 60%, so that boiling water does not lose all of it. Lava has a high `viscosity`, the probability of staying where it is, so it creeps.

What happens where two materials touch:

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:reactions}}
```

`add_reaction(A, B, ...)` means "when A touches a neighboring B". The reactions of acid are not written one by one but registered for every material that fits, so you cannot forget it when you add one.

<!-- file: src/mat.rs cont -->
**`src/mat.rs`** — add directly (no blank line)

```rust,ignore
{{#include ../../code/src/mat.rs:rubble}}
```

`debris` is what a solid becomes when it loses its support or is blown away.

Finally, the methods of `Mat`:

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:mat_impl}}
```

<!-- file: src/mat.rs add -->
**`src/mat.rs`** — add

```rust,ignore
{{#include ../../code/src/mat.rs:mat_info}}
```

`from_id` returns `Fire` for every number from 24 on. This is why the three special fires look like ordinary fire to the rules.

Do not build yet. The next chapter connects this to a world.
