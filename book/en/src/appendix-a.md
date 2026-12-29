# Appendix A. Tables and names

The numbers come directly from the source code. The Japanese names are what the game displays.

## Materials

Flammability is in 1/256.

| Code | In the game | English | Kind | Density | Hardness | Flammability | Glow | Conducts |
|---|---|---|---|---|---|---|---|---|
| `Air` | 空気 | Air | Empty | 0 | 1 | – | – |  |
| `Bedrock` | 基岩 | Bedrock | Solid | 255 | 255 | – | – |  |
| `Rock` | 岩 | Rock | Solid | 255 | 20 | – | – |  |
| `Dense` | 緻密岩 | Dense rock | Solid | 255 | 60 | – | – |  |
| `Ice` | 氷 | Ice | Solid | 255 | 14 | – | – |  |
| `Wood` | 木材 | Wood | Solid | 255 | 12 | 9 | – |  |
| `Metal` | 鋼材 | Steel | Solid | 255 | 90 | – | – | ✓ |
| `Coal` | 石炭 | Coal | Solid | 255 | 12 | 5 | – |  |
| `Moss` | 苔 | Moss | Solid | 255 | 4 | 40 | – |  |
| `Sand` | 砂 | Sand | Powder | 180 | 1 | – | – |  |
| `Rubble` | 瓦礫 | Rubble | Powder | 190 | 1 | – | – |  |
| `Powder` | 爆薬 | Explosive | Powder | 170 | 1 | 200 | – |  |
| `Glim` | 燐砂 | Glim | Powder | 230 | 1 | – | 0.28 |  |
| `Water` | 水 | Water | Liquid | 100 | 1 | – | – | ✓ |
| `Oil` | 油 | Oil | Liquid | 80 | 1 | 90 | – |  |
| `Acid` | 酸 | Acid | Liquid | 110 | 1 | – | 0.3 | ✓ |
| `Lava` | 溶岩 | Lava | Liquid | 160 | 1 | – | 0.95 |  |
| `Coolant` | 冷媒 | Coolant | Liquid | 105 | 1 | – | 0.15 |  |
| `Sludge` | 毒泥 | Sludge (toxic) | Liquid | 120 | 1 | – | – | ✓ |
| `Verdant` | 翠液 | Verdant fluid (heals) | Liquid | 95 | 1 | – | 0.45 |  |
| `Steam` | 蒸気 | Steam | Gas | 2 | 1 | – | – |  |
| `Gas` | 可燃ガス | Flammable gas | Gas | 1 | 1 | 255 | – |  |
| `Smoke` | 煙 | Smoke | Gas | 3 | 1 | – | – |  |
| `Fire` | 炎 | Fire | Fire | 0 | 1 | – | 0.85 |  |

## Cartridges

Delay is in steps (60 per second). Depth is the first one where it appears.

| Code | In the game | English | Icon | Role | Pressure | Delay | Price | Depth | Effect |
|---|---|---|---|---|---|---|---|---|---|
| `Spark` | 火花弾 | Spark | `*` | Shot | 4.0 | 6 | 40 | 1 | Basic straight shot. Ignites oil and gas |
| `Drill` | 掘削弾 | Drill | `D` | Shot | 5.0 | 4 | 60 | 1 | Short range. Digs deep into rock |
| `Bomb` | 榴弾 | Bomb | `O` | Shot | 26.0 | 26 | 90 | 1 | Flies in an arc and explodes on impact |
| `Water` | 放水 | Water jet | `w` | Shot | 3.0 | 2 | 50 | 1 | Sprays water: extinguishes, cools, conducts |
| `Oil` | 放油 | Oil jet | `o` | Shot | 3.0 | 2 | 50 | 1 | Sprays oil. Combine it with fire |
| `Acid` | 酸弾 | Acid shot | `a` | Shot | 14.0 | 14 | 110 | 2 | Bursts and scatters acid that dissolves even rock |
| `Flame` | 火炎 | Flame | `f` | Shot | 3.0 | 2 | 80 | 1 | Short-range flamethrower |
| `Frost` | 凍結弾 | Frost shot | `F` | Shot | 9.0 | 10 | 100 | 2 | Slows enemies, freezes water, hardens lava |
| `Arc` | 雷撃 | Lightning | `z` | Shot | 16.0 | 14 | 140 | 2 | Discharges through water and steel at the impact |
| `Bounce` | 反射弾 | Bouncer | `%` | Shot | 5.0 | 7 | 70 | 1 | Bounces off walls many times |
| `Seeker` | 追尾虫 | Seeker | `@` | Shot | 9.0 | 11 | 120 | 2 | A living shot that turns toward enemies |
| `Magma` | 溶岩弾 | Magma shot | `L` | Shot | 22.0 | 22 | 160 | 3 | Leaves lava at the impact. Mind your feet |
| `Warp` | 転移弾 | Warp shot | `T` | Shot | 24.0 | 16 | 170 | 2 | Moves you to the impact |
| `Sand` | 砂壁 | Sand wall | `s` | Shot | 6.0 | 3 | 40 | 1 | Sprays sand for footholds and filling holes |
| `Twin` | 二連結 | Twin link | `2` | Link | 2.0 | 2 | 110 | 1 | Fires the next 2 shots together |
| `Triple` | 三連結 | Triple link | `3` | Link | 5.0 | 5 | 190 | 3 | Fires the next 3 shots together |
| `Force` | 増圧 | Force | `+` | Modifier | 5.0 | 3 | 90 | 1 | Damage +60% |
| `Haste` | 加速 | Haste | `>` | Modifier | 1.0 | 0 | 50 | 1 | Speed +60% and more range |
| `Homing` | 誘導 | Homing | `?` | Modifier | 5.0 | 2 | 130 | 2 | The shot turns toward enemies |
| `Fuse` | 信管 | Fuse | `!` | Fuse | 4.0 | 2 | 150 | 2 | The next shot carries the one after it and releases it on impact |
| `Burst` | 爆裂化 | Burst | `X` | Modifier | 14.0 | 10 | 170 | 2 | Small explosion on impact |
| `OilTrail` | 油の尾 | Oil trail | `~` | Modifier | 3.0 | 1 | 70 | 1 | Leaves oil along the path |
| `FireTrail` | 火の尾 | Fire trail | `^` | Modifier | 5.0 | 1 | 100 | 2 | Leaves fire along the path |
| `Rapid` | 速射 | Rapid | `-` | Modifier | 0.0 | -5 | 120 | 1 | Shortens the time to the next shot |
| `Bore` | 穿孔 | Bore | `=` | Modifier | 6.0 | 3 | 140 | 2 | Digs through rock and pierces enemies |
| `Rubber` | ゴム被覆 | Rubber coat | `b` | Modifier | 1.0 | 0 | 60 | 1 | Bounces 3 times |

## Damage and flight

Speed is in pixels per step, and lifetime is in steps. The water, oil, and sand jets have no direct hit and release 4 pixels per shot.

| Code | Direct hit | Speed | Lifetime | Also |
|---|---|---|---|---|
| `Spark` | 7.0 | 2.8 | 75 | – |
| `Drill` | 3.0 | 2.6 | 9 | Digs 16 |
| `Bomb` | 14.0 | 1.7 | 200 | Blast 42, radius 12 |
| `Acid` | 8.0 | 1.8 | 160 | 46 pixels of acid |
| `Flame` | 2.2 | 1.9 | 20 | Burning, 4.5 per second |
| `Frost` | 7.0 | 2.4 | 90 | Freezes radius 5 |
| `Arc` | 14.0 | 4.0 | 40 | Discharge 26 (12 to you) |
| `Bounce` | 7.0 | 2.2 | 170 | 6 bounces |
| `Seeker` | 9.0 | 1.4 | 170 | Follows enemies within 80 pixels |
| `Magma` | 14.0 | 1.5 | 200 | 30 pixels of lava |
| `Warp` | 2.0 | 3.0 | 60 | Moves you |

## Creatures

| Code | In the game | English | Health | Size | Touch damage | Flies | Spills |
|---|---|---|---|---|---|---|---|
| `Diver` | 潜工 | Diver (you) | 100.0 | 5x7 | 0.0 |  | – |
| `Crab` | 泥ガニ | Mud crab | 26.0 | 7x4 | 9.0 |  | Sludge (toxic) |
| `Moth` | 灯籠蛾 | Lantern moth | 12.0 | 5x4 | 4.0 | ✓ | Fire |
| `Stalk` | 噴き茸 | Spore stalk | 24.0 | 5x7 | 5.0 |  | Sludge (toxic) |
| `Jelly` | 酸クラゲ | Acid jelly | 30.0 | 7x6 | 7.0 | ✓ | Acid |
| `Drone` | 鋲打ち機 | Riveter | 28.0 | 7x4 | 6.0 | ✓ | Oil |
| `Wisp` | 霜だま | Frost orb | 24.0 | 5x5 | 7.0 | ✓ | Coolant |
| `Slug` | 熔ナメクジ | Molten slug | 48.0 | 9x4 | 12.0 |  | Lava |
| `Borer` | 岩食い | Rock eater | 42.0 | 5x5 | 11.0 | ✓ | Sludge (toxic) |
| `Keg` | 樽背負い | Keg carrier | 14.0 | 6x5 | 0.0 |  | Explosive |
| `Boiler` | 炉心の主「大釜」 | Great Cauldron | 1100.0 | 23x17 | 18.0 | ✓ | Oil |

## Enemy attacks

Intervals are in steps.

| Code | Attack | Damage | Interval |
|---|---|---|---|
| `Stalk` | Spore (toxic) | 9 | 100 |
| `Slug` | Lava spit | 10 | 130 |
| `Drone` | Two rivets | 8 × 2 | 85 |
| `Wisp` | Chilling shot | 7 | 95 |
| `Keg` | Blows itself up, radius 12 | 34 | Within 9 pixels, or when it dies |
| `Boiler` | Fireballs / spit and rivets | 10 / 11 | 95, or 62 in the second phase |

## Refits

| Code | In the game | English | Effect |
|---|---|---|---|
| `Armor` | 増加装甲 | Extra armor | Maximum health +40, repaired at once |
| `FireSuit` | 耐火服 | Fire suit | You do not catch fire. Half damage from lava |
| `FuelTank` | 噴射燃料増槽 | Fuel tank | About twice the jet fuel |
| `BlastPlate` | 防爆板 | Blast plate | 75% less damage from explosions |
| `AcidCoat` | 耐蝕塗装 | Acid coating | Immune to acid and toxic sludge |
| `Salvage` | 部品回収 | Salvage | Each kill restores 3 health |
| `Magnet` | 燐砂磁石 | Glim magnet | Pulls in nearby glim |
| `Furnace` | 増圧炉 | Pressure furnace | Nozzle pressure recovers 60% faster |
| `Servo` | 高速サーボ | Fast servos | Movement speed +25% |
| `Spare` | 予備動力 | Reserve power | Returns you from destruction once |
| `Lamp` | 大型探照灯 | Large lamp | Lights a much larger area |
| `Insulator` | 絶縁体 | Insulator | Immune to discharge, shorter chill |

## Places

| Place | In the game | English |
|---|---|---|
| Depth 1 | 沈泥坑道 | Silt Galleries |
| Depth 2 | 油槽街区 | Oil Tank District |
| Depth 3 | 霜晶洞 | Rime Caverns |
| Depth 4 | 熔鉱底 | Foundry Floor |
| Bottom | 炉心 | The Core |

## Words on the screen

| In the game | English |
|---|---|
| 沈泥の潜工 | The Diver of the Silt (subtitle) |
| 耐久 / ジェット / 圧力 / タンク | Health / jet fuel / pressure / tank |
| 燐砂 | Glim, the money |
| 心火 | Heartflame, the goal |
| ハッチ | Hatch, the exit |
| 整備室 | Workshop |
| 備品箱 / 動力核 / 修理台 | Supply crate / power core / repair station |
| 延焼 / 毒 / 凍え / 濡れ | Burning / poisoned / chilled / wet |
| ノズル整備 / カートリッジ袋 | Nozzle editor / cartridge bag |
| 探査図 | Map |
| 一時停止 / 消音 | Paused / muted |
| 自己ベスト | Best score |

## Controls

| Input | Action |
|---|---|
| `A` `D` / `W` `Space` | Move / jet |
| Mouse or arrow keys | Aim |
| Left button / `J` | Fire the nozzle |
| Right button / `K` | Spray the tank |
| `F` | Draw liquid into the tank |
| `1`–`4` / `Q` / wheel | Switch nozzles |
| `E` | Take, buy, enter the hatch |
| `Tab` | Edit cartridges (`X` dismantles) |
| `B` | Encyclopedia (tabs: cartridges, enemies, items, materials) |
| `M` / `N` / `Esc` / `Ctrl+C` | Map / mute / pause / quit |
