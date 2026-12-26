# 4. The engine in one chapter

This is everything the book needs to know about Clione. See the [official documentation](https://kazanefu.github.io/clione_docs/en/) for more.

## ECS in three lines

- **Resource**: a value that exists once per type. Here: the world `Grid`, the progress `Run`, the input `Controls`, and so on.
- **Entity and component**: things there are many of. Here only three: `Creature`, `Proj` (projectiles), and `Item`.
- **System**: a function called every frame that takes what it needs from a `&mut SystemContext`.

## The order of a frame

```text
FixedUpdate (0 or more times) → PreInput → Input → PreUpdate → Update
    → PostUpdate → RenderPrepare → Render
```

| Stage | What this book puts there |
|---|---|
| `FixedUpdate` | All rules of the game, at a constant 60 steps per second |
| `Update` | Translating input into `Controls`, sound, and music |
| `RenderPrepare` | Drawing the world and the HUD |

Note that `FixedUpdate` runs **before** input, so the rules see the input of the previous frame. It may also run twice in a frame, or not at all. Reading "the moment a key was pressed" directly in the rules would lose or repeat presses. Chapter 10 solves this by collecting them in `Controls` until they are used.

## Rules you must follow

**A system cannot request the same type twice.** If one of the two requests is mutable, it panics at run time, even if the other only reads.

```rust,ignore
fn bad(ctx: &mut SystemContext) {
    let a = ctx.resource_mut::<Grid>().unwrap();
    let b = ctx.resource::<Grid>().unwrap(); // stops here
}
```

There are two ways around it: request it once and pass it to other functions as an argument, or split the system. That is why drawing consists of `draw_scene` and `draw_overlay`.

**Spawning and despawning take effect later.** `ctx.spawn()` returns an identifier immediately, but `ctx.commands()` is applied after the system ends. Projectiles therefore carry a `dead` flag, so that one that is about to disappear is not handled twice.

In a system that takes `&mut World`, changes are immediate. Loading a level, which replaces everything, uses that.

## States

`State<Screen>` switches between screens. `set` schedules a change, and systems registered for `OnEnter(Screen::Dead)` run once when that state begins.

## The files

```text
main.rs   assembly and startup
 ├ ui.rs      input, HUD, and screens
 ├ view.rs    drawing the world
 ├ sfx.rs     sound
 └ sim.rs     the rules
    ├ level.rs   level generation
    ├ actors.rs  data of creatures, projectiles, and items
    ├ gun.rs     weapons
    └ grid.rs    the world
       ├ mat.rs   materials
       └ rng.rs   random numbers
```

`ui.rs` reads the data of `sim.rs`, but `sim.rs` does not know `ui.rs`. That is what makes it possible to test the rules without a terminal.
