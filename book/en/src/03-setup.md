# 3. The first screen

## What you need

1. Install Rust with [rustup](https://rustup.rs/). On Windows, also install the Visual Studio C++ build tools when it asks.
2. Check that `cargo --version` works. The book uses edition 2024; run `rustup update` if your Rust is older than 1.85.
3. Use Windows Terminal. The old console (`conhost`) draws slowly.

```console
cargo new siltborne
cd siltborne
```

Replace the `Cargo.toml` that `cargo new` created:

<!-- file: Cargo.toml new -->
**`Cargo.toml`** — new file

```toml
{{#include ../../code/Cargo.toml}}
```

`opt-level = 2` matters. The simulation looks at hundreds of thousands of pixels per second, and an unoptimized development build is too slow to play. `lto = "thin"` optimizes across crates.

## One line of text

Replace `src/main.rs`:

<!-- file: src/main.rs new -->
**`src/main.rs`** — new file

```rust,ignore
{{#include ../../code/stages/hello.rs}}
```

- You register plugins and systems (functions) in an `App`, and `run` loops over them.
- `DefaultPlugin` bundles input, drawing, switching the terminal, and a limit of 60 frames per second.
- Drawing means writing `Cell`s into the grid called `OutputFrame`. A cell has a character, a foreground, and a background.
- `quit_requested` is Ctrl+C. Request an `AppExit` instead of exiting directly, so that the terminal is restored.

**Checkpoint**

<!-- run: cargo build -->
```console
cargo build
```

Cargo may warn that `clione_audio` and others are unused. Later chapters use them.

```console
cargo run
```

If yellow text appears and `Q` returns you to the normal screen, it works. The line `clione_terminal: input status: ...` at the end is an ordinary report of the engine.
