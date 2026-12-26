# 19. Tuning

## The knobs of difficulty

| To change | Look at | Now |
|---|---|---|
| Health of the hero | `Breed::Diver` in `actors.rs` | 100 |
| Number of enemies | `want` in `level.rs` | 24 + 5 × depth |
| Amount of glim | `v < 0.245` in `level.rs` | Larger is more |
| Jet use and recovery | `0.95`, `3.2`, `0.22` in `sim.rs` | Per step |
| Health of the boss | `Breed::Boiler` in `actors.rs` | 1100 |
| Damage of water to the boss | `0.075` in `sim.rs` | Per pixel of water and step |
| Invulnerability after a hit | `c.grace = ...` in `sim.rs` | 14 for shots |

**Change one thing at a time, then play.** With two changes, you do not know which one worked. A fixed level such as `--seed 42` makes comparing easier.

## Speed

In the heaviest level at 200x60, the average step took about 0.65 milliseconds on the development machine, without terminal output. The budget at 60 frames per second is about 16.7 milliseconds. What helps:

- Matter at rest is not computed.
- Distant enemies do not move.
- Light is approximated on 2x2 pixels.
- Brightness has 14 levels, which reduces the output.
- The frame is limited to 260x80.

If it is slow, first check that you use `--release`, then make the window smaller. If that helps, the cause is the terminal's drawing and not the computation.

## Readability

- Enemy shots are drawn larger than your own.
- Attacks are announced by a flash or a roar.
- Whatever costs health is always shown by a color or a word.
