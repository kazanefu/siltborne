# 18. Synthesizing the sound

There are no audio files; the waveforms are computed at startup. That avoids questions of copyright, and the game stays a single executable.

<!-- file: src/sfx.rs new -->
**`src/sfx.rs`** — new file

```rust,ignore
{{#include ../../code/src/sfx.rs:cues}}
```

## Effects

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — add

```rust,ignore
{{#include ../../code/src/sfx.rs:synth}}
```

`sound` makes a sound from a function of time. The volume rises during the first 4 milliseconds, because starting abruptly makes a click.

There are three ingredients:

| Ingredient | Sounds like | Used for |
|---|---|---|
| Falling sine | A zap or a thud | Shots, the core of explosions |
| Triangle wave | An electronic tone | Pickups, victory |
| Low-passed noise | Hiss or rumble | Spraying, blasts |

## Music

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — add

```rust,ignore
{{#include ../../code/src/sfx.rs:music}}
```

A random walk of one or two steps on a scale already sounds like a melody. Each depth has its own scale, tempo, and root note. Notes that ring beyond the end are added to the beginning (`% total`), so the loop has no audible seam.

## Connecting it

<!-- file: src/sfx.rs add -->
**`src/sfx.rs`** — add

```rust,ignore
{{#include ../../code/src/sfx.rs:plugin}}
```

The encyclopedia does not change the music: whatever was playing on the title or in a level goes on.

Each effect plays at most once per frame. Stacking one per pellet would distort.

The final `src/main.rs`:

<!-- file: src/main.rs new -->
**`src/main.rs`** — new file

```rust,ignore
{{#include ../../code/src/main.rs:all}}
```

**Checkpoint**

<!-- run: cargo build --release -->
```console
cargo build --release
```

`mod tests;` refers to a file from the next chapter. It is marked `cfg(test)`, so ordinary builds ignore it.
