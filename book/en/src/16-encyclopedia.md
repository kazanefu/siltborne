# 16. An encyclopedia

In a game about combinations, seeing the numbers is part of the fun. Cartridges, enemies, items, and materials become four lists, and the page of the selected entry is shown beside them.

![The page of an enemy](images/codex.png)

## Descriptions that stay true

The hard part of an encyclopedia is not drawing it but keeping it **correct**. Sooner or later, somebody tunes the damage and forgets the description. So we do not copy numbers into sentences; we build the pages from the constants and tables of chapters 7 and 8.

```text
constants in gun.rs / actors.rs ─┬→ sim.rs    used by the rules
                                 └→ codex.rs  shown to the player
```

Like the rest of the game, the pages are in Japanese. Appendix A has the English names.

## What is open

<!-- file: src/codex.rs new -->
**`src/codex.rs`** — new file

```rust,ignore
{{#include ../../code/src/codex.rs:state}}
```

`back` is the screen to return to. Each tab has its own entry in `rows`, so switching between them does not lose your place.

Only `first` computes which part of the list is visible, and both drawing and clicking use it.

## The shape of a page

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:page}}
```

Every kind of entry is turned into the same `Page`. The drawing code does not know whether it shows a shot or an enemy, and another tab only needs another function that makes a `Page`.

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:power}}
```

Internally, values are per step; readers get them per second. `power` is the short form, which the next chapter also uses in the editor and for cartridges on the ground.

## Cartridges

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:carts}}
```

Only lines that mean something are shown: a jet has no range, and a modifier has no direct hit.

Note that the `match` has no `_` arm. After you add a cartridge, the project does not compile until you describe it. **Let the compiler find what people forget.**

## Enemies

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:foes}}
```

The depths come from `level::FOES`, and what has no effect comes from `immune`. Change the tables, and the encyclopedia follows.

## Items and refits

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:things}}
```

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:refits}}
```

## Materials

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:mats}}
```

Words say more about flammability than a number in 1/256. We only decide where one word ends and the next begins.

## Layout and drawing

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:layout}}
```

Japanese has no spaces, so lines are broken by adding up the widths of characters. Closing punctuation hangs over the right margin instead of starting a line. For a translation into English, break at spaces instead.

The pictures of enemies use `▀` to put two pixels into one cell, as in chapter 15.

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:draw}}
```

## Proving that it fits

<!-- file: src/codex.rs add -->
**`src/codex.rs`** — add

```rust,ignore
{{#include ../../code/src/codex.rs:tests}}
```

In the smallest window (76x22), no page may run over the bottom, and no number may touch the picture or the right edge. Nobody has to look at all 78 pages after changing a sentence.

Add one line to `src/main.rs`:

<!-- mod: codex -->
**`src/main.rs`** — add at the end of the `mod` list

```rust,ignore
mod codex;
```

**Checkpoint**

<!-- run: cargo test -->
```console
cargo test
```

There are 15 tests now. The key that opens the encyclopedia follows in the next chapter.
