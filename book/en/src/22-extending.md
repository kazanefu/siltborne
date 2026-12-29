# 22. Make it your own

Use the machinery to make your own work. These are the steps for common additions.

## A material

Example: a desiccant that absorbs the water it touches.

1. Add `Desiccant` to `enum Mat` in `mat.rs`, **before `Fire`**.
2. Add it at the same position in `TABLE` and `Mat::ALL`, and change both lengths to `25`.
3. Add a reaction in `Substances::new`:

```rust,ignore
all.add_reaction(of(Mat::Desiccant), of(Mat::Water), to(0.2, Mat::Air).self_becomes(MaterialId::EMPTY, 0.1));
```

4. Add a sentence about it to `mat_page` in `codex.rs`. If you forget, the `match` does not compile.
5. If the test `matter_keeps_its_identity_in_the_engine` in `grid.rs` passes, the numbers agree.

`Fire` has to be last because `from_id` treats every later number as fire.

## A cartridge

1. Add it at the same position in `enum Cart`, `CARTS`, and `Cart::ALL` in `gun.rs`, and increase the lengths.
2. For a shot, set its speed and damage in `flight` in `gun.rs`, and its effect in the impact part of `fly_projectiles` in `sim.rs`. Without them, it behaves like an ordinary shot.
3. For a modifier, add a field to `Mods`, set it in `draw`, and read it where it matters.
4. Describe it in `cart_page` in `codex.rs`.
5. `cargo test` fires it with every modifier automatically.

## An enemy

1. Add it to `enum Breed` and `info` in `actors.rs`. The sprite must match `w` and `h`.
2. Write its behavior in `drive_foes` in `sim.rs`. If you forget, the `match` does not compile.
3. Add it to `FOES` in `level.rs` for the depths where it should appear.
4. Add it to `Breed::FOES`, increase its length, and describe it in `foe_page` in `codex.rs`.

Think about its `blood` first. What it spills is the strongest part of its character.

## A depth

Extend `DEPTHS`, `ZONE_NAMES`, `ROCKS`, `FOES`, the tables per depth inside `depth`, and the music in `sfx.rs`. The last entries of `ROCKS` and `ZONE_NAMES` belong to the arena, so insert before them. Also change the places that say `4` instead of using `DEPTHS`: `ZONE_NAMES[4]` in `Place::name`, `Grid::new(w, h, 4, seed)` in `arena`, and the track numbers in `sfx.rs`.

## Another subject

Even on top of this code, your own names, art, text, levels, and music make an entirely different work. The sprites in `Breed::info` and the names in `gun.rs` are a good start. Begin again by writing the one sentence from chapter 2 yourself.
