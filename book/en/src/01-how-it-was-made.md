# 1. How this game was made

SILTBORNE was made in conversation with Claude Code, an AI coding agent. The first request was short: make a CLI game in the falling-sand genre with this engine, and finish it. This chapter describes the actual order of work and what was learned, mistakes included. The order works just as well by hand.

## The order of work

1. **Read the sources.** The engine's documentation, and then the engine itself. The source is the most reliable place to learn not only what works, but what makes it stop.
2. **Choose an original subject.** Borrow the genre, not a work (chapter 2).
3. **Build from the bottom up.** Random numbers → materials → world → weapons → creatures → levels → rules → picture → sound. Lower layers know nothing about higher ones. This book follows the same order.
4. **Write tests that play without a terminal.** They press keys like a person and reach the ending.
5. **Turn frames into images and look at them.** No test says "too dark" or "the background is distracting".
6. **Drive the real executable.** Starting, input, exiting, and restoring the terminal can only be checked there.

## The big rewrite

The first version used Clione 0.2 with a hand-written simulation and hand-written terminal input and output, because the standard plugins of 0.2 did not handle the mouse or the width of Japanese characters.

Clione 0.3 then added both, and `clione_pxphysics` appeared, so the hand-written parts were thrown away. The rules of the game hardly changed, because all matter was hidden behind one type, `Grid`. **Wrap what you depend on in your own words.** The book uses the same structure.

The encyclopedia came after the first release, when the damage of shots and details about enemies were asked for. Damage values and intervals that had been written inside the rules became constants, so that the rules and the encyclopedia read the same numbers. This book shows the code after that change.

## Things that went wrong

| Symptom | Cause | Fix |
|---|---|---|
| Levels without a way to the exit | The start platform blocked the route; water froze in it | Let the start float in a shaft, and dig the route again after the level has settled (chapter 9) |
| Too little money | The threshold for veins was too low | Measured 12 seeds × 4 depths in a test and changed it |
| Dark picture, busy background | Chosen by numbers alone | Looked at images, then changed the light and the wall pattern |
| The boss weakened by itself | It flew into the water tanks at the ceiling | A limit on the height of its target (chapter 12) |
| A system stopped at startup | It requested the same type twice | Split the system (chapter 4) |
| The wheel scrolled the encyclopedia backwards | Its positive direction was assumed, not checked | Noticed by driving the real executable; corrected, and a test was added |

A test, an image, or the driven executable found each of these. None was fixed by guessing.

## If you work with an AI

- **State when it is finished.** Name the end ("until it is complete") and the target environment.
- **Point to the documentation.** For new libraries, documentation and source beat the model's memory.
- **Have it build the means of checking too.** With tests, images, and a driven executable, both of you can talk about facts.
- **Ask what was not checked.** Here, how the sound is heard and how hard the game is remained for a human to judge.
