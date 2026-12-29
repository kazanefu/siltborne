# 19. Making sure

## Tests that play without a terminal

<!-- file: src/tests.rs new -->
**`src/tests.rs`** — new file

```rust,ignore
{{#include ../../code/src/tests.rs:helpers}}
```

`update_with_delta` moves time forward ourselves. A minute of play takes less than a second, and the result is always the same.

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — add

```rust,ignore
{{#include ../../code/src/tests.rs:screens}}
```

Tiny, huge, and even empty screens must not stop the game.

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — add

```rust,ignore
{{#include ../../code/src/tests.rs:descent}}
```

Real key events lead from the title to the ending. However, the test itself moves the hero to the exits and sets the health of the boss. **It shows that everything connects up to the end, not that a person can win.**

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — add

```rust,ignore
{{#include ../../code/src/tests.rs:workshop}}
```

Every cartridge is also fired with every modifier. A game about combinations breaks at combinations.

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — add

```rust,ignore
{{#include ../../code/src/tests.rs:codex}}
```

The encyclopedia is opened from the title, from play, and from the editor. The test draws every page and returns to where it was. It also checks that no game time passes meanwhile, and the direction of the wheel.

<!-- file: src/tests.rs add -->
**`src/tests.rs`** — add

```rust,ignore
{{#include ../../code/src/tests.rs:bots}}
```

Bots act at random for 3000 steps in every level. With `--release`, the average step must also take less than 12 milliseconds.

**Checkpoint**

<!-- run: cargo test -->
```console
cargo test
```

<!-- run: cargo test --release -->
```console
cargo test --release
```

When all 22 pass, the game is complete.

## Looking at frames

`shot` writes a frame only if an environment variable is set. `shot.ps1` in Appendix C turns it into a PNG.

```powershell
$env:SILT_SHOTS = "target/shots"
cargo test --release
./tools/shot.ps1 -Dir target/shots -Names play_140,arena
```

The pictures in this book were made this way.

![A bot fighting in the second depth](images/bot.png)

## Driving the real executable

The tests do not cross the border to the terminal. `drive.py` in Appendix C starts the executable in a hidden console, sends keys and mouse events, and reads the text on the screen. It also checks the exit code and that the console mode was restored.

```console
cargo build --release
python tools/drive.py target\release\siltborne.exe target\drive.log
```

If every value in the last line of `target\drive.log` is `True`, it worked.

## What remains

Only a person can judge these:

- How smooth it really is in Windows Terminal
- How the sound is heard, and its balance
- How hard and how much fun it is
