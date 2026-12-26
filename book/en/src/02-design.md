# 2. What to build

Decide what you are making before writing code. Otherwise every number later has nothing to stand on.

## Borrow the genre, not a work

"Dive through a world of falling sand with weapons you assemble" is a genre, and anyone may use such ideas. The names, characters, art, levels, text, and music of an existing game are not yours to copy. So the setting came first:

> A sunken alchemical factory. A worker in a diving suit goes down to recover the Heartflame, the factory's pilot light, from the cauldron at the bottom.

The rest follows from that sentence. Not wands but **high-pressure nozzles**, not spells but **cartridges**, not gold but the glowing sand **glim**. The enemies are creatures that moved into the factory, and machines that went wrong.

## The loop

```text
go down → collect glim and cartridges → exit hatch
   ↑                                        ↓
next depth  ←  one refit, shop, repair  ←  workshop
```

After four rounds you face the master of the core, the Great Cauldron. There is one life per run.

## Three pillars

When in doubt about a feature, check it against these.

1. **Matter is the protagonist.** Weaknesses and weapons should work through materials wherever possible. Water cracks the boss. Moths spill fire, jellyfish spill acid.
2. **Combinations are the weapon.** You get stronger by arranging parts, not by finding a better gun.
3. **You are part of the world.** Light the oil and you burn too.

## The limits of the screen

A terminal cell is tall and has two colors: foreground and background. The character `▀` fills the upper half, so one cell shows two nearly square pixels.

```text
one cell = ▀   upper pixel = foreground color
               lower pixel = background color
```

A 120x35 window minus 4 rows for the HUD gives 120x62 pixels. The hero is 5x7 pixels because of that.

## The materials

Write the table first; it becomes code in chapter 5. The numbers are in [Appendix A](appendix-a.md).

| Group | Materials |
|---|---|
| Solids | bedrock, rock, dense rock, ice, wood, steel, coal, moss |
| Powders | sand, rubble, explosive, glim |
| Liquids | water, oil, acid, lava, coolant, sludge, verdant fluid |
| Gases and fire | steam, flammable gas, smoke, fire |

With air, that makes 24.
