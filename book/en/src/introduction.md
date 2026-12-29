# Introduction

This book builds **SILTBORNE**, an action game for the terminal, from an empty folder to the finished release. Every pixel on the screen is sand, water, fire, or rock that moves on its own, and the player assembles weapons out of ammunition parts.

![The first depth](images/play.png)

## What you will build

- A world of 24 materials that fall, flow, burn, and react
- Weapons assembled from 26 kinds of cartridges
- Four generated depths, workshops between them, and a final boss
- Light and fog, a map, a HUD, and synthesized effects and music
- An encyclopedia with the numbers of every cartridge, enemy, item, and material
- Automated tests that play from the title to the ending without a terminal

The language is Rust, the engine is [Clione](https://kazanefu.github.io/clione_docs/en/) 0.3, and `clione_pxphysics` computes the matter. There are no image or audio files.

## How to read it

**All of the code is here.** Nothing is left out. Every listing has a caption that tells you what to do with it:

| Caption | What to do |
|---|---|
| `src/x.rs` — new file | Create the file with this content. Replace the whole file if it exists |
| `src/x.rs` — add | Leave one blank line and paste at the end of the file |
| `src/x.rs` — add directly (no blank line) | Paste at the end without a blank line |

Pasting from top to bottom always produces the finished files. Long functions are split over several listings, so the project **does not compile in the middle of some chapters**. The places marked "Checkpoint" are where it builds or passes its tests.

> These steps are verified by a program. `book/check.py` in the repository pastes the listings in order like a reader, runs every checkpoint, and confirms that the result is identical to the source of the finished game.

## Requirements

- You can read basic Rust: structs, enums, `match`, and borrowing.
- The target is Windows 11 with Windows Terminal 1.25 or later. The engine supports other systems too, but the steps in this book were only checked on Windows.

You do not need experience with game engines or ECS.

## A note on language

The game's own text is Japanese. The code comments are English, and [Appendix A](appendix-a.md) translates every name. All text is in string literals, so you can replace it as you go.

## The route

1. **Preparation** (chapters 1–4): how it was made, what to build, the first screen
2. **The world** (5–6): materials and simulation, ending in a sandbox you can play with
3. **The parts** (7–9): weapons, creatures, and levels you can fly over
4. **The rules** (10–14): movement, enemies, projectiles, explosions
5. **Picture and sound** (15–18): it becomes a game
6. **Finishing** (19–22): testing, tuning, publishing, extending
