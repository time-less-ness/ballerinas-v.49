# Life on the land: the work list

The land is too empty. There is no weather, no grass, no land animals, and the trees are small lumps. The land
does not agree with the planet that you came down from. This file lists the work and the shared rules.

All names in the lists are items of `data/ObjectCatalogue`. When a formula is in Rust, all its items of the
catalogue get a form, not only the items here. The items here are the ones we check by eye.

## Shared rules for all work

1. README section 1 applies: the same place and time give the same thing. No `rand` that is not from a seed.
2. A thing on the land melds into the land. Its foot goes into the ground with no line (see `touch` and
   `ground_colour` in `render/paint.rs` and `skin.gdshader`). Its colours come from the world palette and the biome,
   not from a fixed list. It moves in the same wind as the grass.
3. Low poly is the style, but with many parts: a far tree is a few faces, a near tree is not a ball on a stick.
4. Look at the result. `make shot ARGS="--mode=land ..."` writes a picture; `make draw ITEM="..."` and
   `make film ITEM="..."` draw one thing with no window. Compare with photos of nature (search "nature pictures").
5. `make test` and `make check` pass. Comments and documents use the style of the README: short sentences, simple
   words (ASD-STE100).
6. Keep changes to shared files small: `scene/land/mod.rs`, `explorer/src/app.rs`, `form/mod.rs`,
   `form/recipes/mod.rs`. Put new work in new files.

## Shared interfaces

| What | Where | Who writes it | Who reads it |
|---|---|---|---|
| `Biome`: warm, wet, high, sea, ice, green, hour, planet colours | `crates/core/src/biome.rs` | biome work | all |
| `weather::sky(land, biome, time) -> Sky`: sun, day, clouds, rain, snow, dust, fog, wind, wet ground | `crates/core/src/weather.rs` | sky work | all |
| Shader global `land_wind`: x, z wind in m/s, gust 0 to 1, time in seconds | `godot/project.godot` | sky work | grass, plants, animals, rain |
| Shader globals `land_roll`, `land_way`, `land_gone`: the gusts, and how far the air has gone. Do not read them; include `land_wind.gdshaderinc` and call `wind_at(p)`, `wind_bend(...)` or `wind_carry(p)` | `crates/core/src/weather/air.rs` | sky work | all that the wind moves |
| Shader global `land_weather`: wet ground, snow cover, dust, fog | `godot/project.godot` | sky work | ground, grass, plants |
| Shader global `land_sun`: direction to the sun (x, y, z), daylight 0 to 1 | `godot/project.godot` | sky work | glow at night, flowers that close |

A shader reads them as `global uniform vec4 land_wind;` and so on.

**The sky.** The sun, the moons, the ring and the band of the galaxy come from `crates/core/src/heavens.rs`: the same orbits
as in space. A planet with no moon has none in its sky. A day on a land is 24 minutes, so the hour turns the sky, and
the date (`--date`) gives the season and the moons. The stars are only a pattern for now.

**Wind.** The wind at a place is a sum of sine waves of different length that roll downwind. All things use the same waves, so
one gust goes through the grass, the trees and the snow. Never write `wind * time` or `sin(time * f(wind))`: when the wind
changes a little, all things jump or race. Use `land_gone`, or a beat that does not change (`wind_beat`).

## List 1: 50 animals

Each animal has 5 movements. The usual five are: stand (breathe, look round), walk, run, feed (graze, dig,
peck), and one of its own (below). A group of the kind lives in the right biome, and runs from you when you come
near (`shy`).

| # | Item | Formula | Its own movement |
|---|---|---|---|
| 1 | deer-like browser | WALKER | bounds with all four feet |
| 2 | horse-like runner | WALKER | gallop and rear |
| 3 | goat-like climber | WALKER | jumps up steep rock |
| 4 | pig-like digger | WALKER | roots in the soil with its snout |
| 5 | antelope-like jumper | WALKER | stiff-leg jump (pronk) |
| 6 | sheep-like grazer | WALKER | follows the one in front, in a line |
| 7 | camel-like store-back | WALKER | kneels to lie down |
| 8 | wolf-like hunter | WALKER | trots in a pack, howls |
| 9 | big cat-like hunter | WALKER | stalks low, then springs |
| 10 | bear-like beast | WALKER | stands up on its hind legs |
| 11 | fox-like hunter | WALKER | high pounce into grass |
| 12 | badger-like digger | WALKER | digs, earth flies behind |
| 13 | two-leg raptor | WALKER | runs on two legs, tail straight |
| 14 | crocodile-like ambusher | WALKER | belly slide, high walk |
| 15 | monitor-like lizard | WALKER | swings its body, tongue out |
| 16 | six-leg stalker | WALKER | tripod gait, freezes |
| 17 | three-leg pouncer | WALKER | turns by thirds as it goes |
| 18 | monkey-like climber | WALKER | knuckle walk, sits and scratches |
| 19 | kangaroo-like jumper | WALKER | hops on its hind legs, tail as a spring |
| 20 | ape-like climber | WALKER | sits up, beats its chest |
| 21 | frog-like giant | WALKER | long jump |
| 22 | capybara-like calm one | WALKER | lies in a heap with others |
| 23 | elephant-like grazer | WALKER | swings its trunk, sprays dust |
| 24 | long-neck browser | WALKER | lifts its neck to tree tops |
| 25 | frilled three-horn | WALKER | lowers its horns, shows its frill |
| 26 | shaggy ice beast | WALKER | sweeps snow with its head |
| 27 | six-leg ox | WALKER | six-leg plod in a herd |
| 28 | mouse-like runner | WALKER | runs in short dashes, stops |
| 29 | squirrel-like climber | WALKER | sits up with food in its hands |
| 30 | rabbit-like jumper | WALKER | hops, thumps a foot |
| 31 | hedgehog-like roller | WALKER | rolls into a ball |
| 32 | star-pattern tortoise-like walker | WALKER | pulls in its head |
| 33 | salamander | WALKER | slow side-bend crawl |
| 34 | frilled lizard | WALKER | opens its frill, runs on two legs |
| 35 | giant crab | ARTHROPOD | walks to the side, lifts its claws |
| 36 | giant scorpion-like hunter | ARTHROPOD | lifts its sting over its back |
| 37 | giant millipede | ARTHROPOD | leg wave from back to front, curls up |
| 38 | mantis | ARTHROPOD | sways like a leaf, strikes |
| 39 | tarantula-like spider | ARTHROPOD | rears with its front legs up |
| 40 | giant beetle | ARTHROPOD | opens its wing case, short flight |
| 41 | stick insect | ARTHROPOD | rocks to and fro like a twig |
| 42 | hermit crab | ARTHROPOD | goes into its shell |
| 43 | viper-like snake | SLITHER | coils, strikes |
| 44 | python-like snake | SLITHER | straight creep (no side waves) |
| 45 | hooded snake | SLITHER | rises and opens its hood |
| 46 | rattle-tail snake | SLITHER | coils and shakes its tail |
| 47 | giant earthworm | SLITHER | squeeze waves, goes into the soil |
| 48 | legless lizard | SLITHER | fast side waves, stops dead |
| 49 | sand worm | SLITHER | dives into sand and comes up |
| 50 | velvet worm | SLITHER | soft legs in a wave, lifts its head |

## List 2: 50 plants

| # | Item | Formula | Where |
|---|---|---|---|
| 1 | oak-like tree | TREE | mild woods, plain |
| 2 | maple-like tree | TREE | mild woods |
| 3 | cherry-like tree | TREE | mild woods, edges |
| 4 | weeping tree | TREE | wet ground, river |
| 5 | white-bark tree | TREE | cool woods (birch) |
| 6 | silver-leaf tree | TREE | mild, dry |
| 7 | twisted olive-like tree | TREE | warm, dry hills |
| 8 | fig with hanging roots | TREE | hot, wet |
| 9 | flat-top thorn tree | TREE | hot plain (savanna) |
| 10 | pine-like tree | TREE | cool, dry, mountain |
| 11 | spruce-like tree | TREE | cold woods |
| 12 | cypress-like tree | TREE | warm, dry |
| 13 | larch-like tree | TREE | cold, mountain |
| 14 | bottle tree | TREE | hot, dry |
| 15 | tree on tall stilt roots | TREE | hot coast, swamp |
| 16 | berry bush | TREE | mild woods edge |
| 17 | thorn bush | TREE | dry plain |
| 18 | juniper-like bush | TREE | cool, dry hill |
| 19 | sage-like bush | TREE | dry |
| 20 | holly-like bush | TREE | mild woods floor |
| 21 | tumbleweed | TREE | desert (rolls in the wind) |
| 22 | palm | FROND | hot coast |
| 23 | tree fern | FROND | hot, wet |
| 24 | cycad-like plant | FROND | warm |
| 25 | banana-like plant | FROND | hot, wet |
| 26 | bracken-like fern | FROND | mild woods floor |
| 27 | horsetail group | FROND | wet ground |
| 28 | giant-leaf plant | FROND | hot, wet floor |
| 29 | tall grass tuft | GRASS | plain, all mild land |
| 30 | reed clump | GRASS | water edge |
| 31 | pampas-like plume | GRASS | warm plain |
| 32 | wheat-like stand | GRASS | dry plain |
| 33 | sedge tussock | GRASS | wet, cold |
| 34 | bamboo shoot group | GRASS | warm, wet |
| 35 | blue grass tuft | GRASS | cool plain |
| 36 | papyrus-like stem group | GRASS | hot water edge |
| 37 | barrel cactus | SUCCULENT | desert |
| 38 | column cactus | SUCCULENT | desert |
| 39 | agave-like rosette | SUCCULENT | dry, hot |
| 40 | prickly-pear-like pads | SUCCULENT | dry |
| 41 | aloe-like clump | SUCCULENT | dry, warm |
| 42 | sunflower-like flower | FLOWER | plain |
| 43 | foxglove-like spire | FLOWER | woods edge |
| 44 | poppy-like flower | FLOWER | plain, dry |
| 45 | daisy-like flower | FLOWER | meadow |
| 46 | glowing night flower | FLOWER | woods, glows at night |
| 47 | giant cap mushroom | FUNGUS | wet woods |
| 48 | bracket fungus | FUNGUS | on dead wood |
| 49 | mushroom ring | FUNGUS | wet meadow |
| 50 | ivy wall | VINE | on trees and rock |

Next to these, the ground itself has a carpet of short grass, moss, small flowers, stones and fallen leaves
near the eyes (no catalogue item: a part of the ground).

## List 3: 10 kinds of weather

`weather::Kind` has the same list. The biome and the seed choose the weather; it changes slowly with time.

| # | Kind | What you see | Where it is usual |
|---|---|---|---|
| 1 | clear | blue sky, a few thin high clouds, hard shadows | dry, all |
| 2 | fair clouds | white heaps of cloud, their shadows move over the land | mild, all |
| 3 | overcast | one grey sheet, soft light, no shadows | wet, cool |
| 4 | rain showers | dark clouds, rain in streaks, wet ground that shines, puddles | wet, mild |
| 5 | thunderstorm | tall dark clouds, heavy rain, lightning and flashes, strong gusts | hot, wet |
| 6 | fog | white air in the valleys, things go grey with distance, morning | wet, cool, coast |
| 7 | snow | slow flakes, snow lies on flat ground and on the tops of things | cold |
| 8 | dust storm | brown air, sand that blows along the ground, plants bend | hot, dry |
| 9 | drizzle and low cloud | fine rain, the clouds cut the tops of hills | cool, wet, high |
| 10 | heat haze | pale sky, the air shimmers near the horizon, dust whirls | hot, dry |

Day and night: the hour comes from the place on the planet where you came down (day side or night side). A
day on the land is 24 minutes (`weather::DAY`). At night: stars, a dark blue sky, little light.

## Order of work

1. Frameworks, at the same time: sky and weather; biome from the planet; ground carpet; trees and plant forms;
   WALKER body and its movements.
2. Then: the animals of list 1 in groups, the plants of list 2 in groups, the effects of list 3 that are left.
3. Then: walk round, look, mend.
