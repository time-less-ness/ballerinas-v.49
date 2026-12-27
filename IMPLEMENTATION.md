# Ballerinas-v.49: an Artist's Rendition of a Spiral Galaxy

## Development

| File | Contents |
|---|---|
| `IMPLEMENTATION.md` | Method, rules, examples, build plan |
| `CATALOGUE.md` | How to read the items, and the list of their files |
| `FORMULAS.md` | How to read the formulas, their shared tools, and an index |
| `data/ObjectCatalogue/LOD-L0.json` ... | The items to find at each level of detail (LOD) |
| `data/ObjectFormulas/LOD-L0.json` ... | The formula for each family of items, with its inputs |
| `data/LanguageModule/French.json` ... | One language each: words, names, phrases |
| `data/fixed.json` | The inputs that are set by hand, such as the form of Ballerinas-v.49 |
| `data/README.md` | The form of these files, and how to add to them |
| `devtools/data_tools.py` | Shows, adds, changes and checks items, formulas and languages |
| `Makefile` | `make` shows all commands. `make explore` starts the explorer |
| `crates/core/` | Seeds, galaxy, names, catalogue, and the formulas that are Rust code now (`src/form/`, section 6), animals that move (`src/motion/`), stars, systems and clouds (`src/space/`). No Godot here |
| `crates/stage/` | What the explorer and the game share on the Godot side: mouse, cameras, pie menus, drawing, a land to walk on, space |
| `crates/explorer/` | The explorer (section 13.5) |
| `crates/tools/` | The command line program `ballerinas`: lists of names, checks, pictures with no window |
| `godot/` | The Godot project: scenes and shaders |
| `examples/names.sh` | Writes things and names at each LOD for 20 random places |
| `devtools/check_docs.py` | Checks that the catalogue and the formulas agree; prints the seed test values |
| `devtools/walk.py` | Goes from the galaxy to a planet and its animals with the real seeds (section 15) |
| `devtools/stability.py` | Measures what changes when the design changes, and how life and time behave |
| `INITIAL.md` | The first draft of the idea |

**Contents:** [1 Rules](#1-rules) · [2 Scale](#2-scale-the-lod-ladder) · [3 Seeds](#3-seeds) ·
[4 Addresses](#4-frames-and-addresses) · [5 Placement](#5-placement-what-is-in-a-cell) ·
[6 Items](#6-from-item-to-object) · [7 Sight](#7-what-the-camera-can-see) ·
[8 Drawing](#8-drawing-27-orders-of-magnitude) · [9 Beauty](#9-beauty-boundaries) ·
[10 Movement](#10-movement) · [11 Spectrum](#11-spectrum) · [12 Time](#12-time) ·
[13 Controls](#13-controls-and-screen) · [14 Places](#14-places) · [15 Examples](#15-worked-examples) ·
[16 Tech](#16-tech-and-size) · [17 Build plan](#17-build-plan) · [18 Decisions](#18-decisions) ·
[19 Toward a game](#19-toward-a-game)

## Design Rules

1. **Same place, same thing.** An object is a pure function of the seed, its address and the time.
   The order in which you visit places has no effect.
2. **Information flows down only.** A small cell can read its larger parents. A large cell never
   reads its children. Thus we never generate a planet to draw a galaxy.
3. **An object lives at the LOD of its own size.** A 1 m snake is made by a 1 m cell. A star cluster
   is made by a 10 ly cell.
4. **Start from an interesting state.** We do not simulate billions of years. The formulas describe
   the result: orbits that are already stable, rivers that already have valleys.
5. **Every view needs an edge.** A view with no boundary in it is a defect (section 9).
6. **Looks come before physics.** Use real physics where it is cheap and gives good pictures. Break
   it where it gives an empty screen. Record each break in section 18.
7. **A change stays small.** If we change one formula or add one item, the rest
   of the galaxy largely stays as it was (section 3.3).
8. **Life is not a copy of Earth.** Most looks familiar. Some does not (section 6.2).
9. **Few words on the screen.** Text comes only when you ask for it.

## 2. Scale: the LOD ladder

One LOD is one power of ten. The draft used light years at the top and metres at the bottom. These
do not line up (1 ly = 9.46 × 10¹⁵ m), so the ladder uses metres all the way. The top level is
10²¹ m, which is 105 700 ly: a galaxy as large as the Milky Way.

**LOD n has the size s(n) = 10^(21 − n) metres.** There are 28 levels, L0 to L27.

| LOD | Size | About | You look at |
|---|---|---|---|
| L0 | 10²¹ m | 100 000 ly | the galaxy |
| L1 | 10²⁰ m | 10 000 ly | the bar, the bulge, satellite galaxies |
| L2 | 10¹⁹ m | 1000 ly | parts of an arm, star seas, great bubbles |
| L3 | 10¹⁸ m | 100 ly | giant clouds, arm spurs, star groups |
| L4 | 10¹⁷ m | 10 ly | nebulae, star clusters |
| L5 | 10¹⁶ m | 1 ly | pillars, supernova shells, comet clouds |
| L6 | 10¹⁵ m | 0.1 ly | dark globules, planetary nebulae |
| L7 | 10¹⁴ m | 670 AU | discs of young stars, wide double stars |
| L8 | 10¹³ m | 67 AU | whole planetary systems |
| L9 | 10¹² m | 6.7 AU | inner systems, the largest stars |
| L10 | 10¹¹ m | 0.67 AU | giant stars, close orbits |
| L11 | 10¹⁰ m | 10 million km | black holes, moon systems |
| L12 | 10⁹ m | 1 million km | stars, wide rings |
| L13 | 10⁸ m | 100 000 km | gas giants |
| L14 | 10⁷ m | 10 000 km | rocky planets |
| L15 | 10⁶ m | 1000 km | moons, seas, storms |
| L16 | 10⁵ m | 100 km | mountain ranges, craters |
| L17 | 10⁴ m | 10 km | cities, volcanoes, islands |
| L18 | 10³ m | 1 km | hills, lakes, villages |
| L19 | 10² m | 100 m | cliffs, groves, large ships |
| L20 | 10 m | 10 m | trees, houses, large animals |
| L21 | 1 m | 1 m | animals, bushes, furniture |
| L22 | 10⁻¹ m | 10 cm | birds, flowers, tools |
| L23 | 10⁻² m | 1 cm | insects, leaves, pebbles |
| L24 | 10⁻³ m | 1 mm | ants, seeds, sand |
| L25 | 10⁻⁴ m | 100 µm | mites, pollen, frost |
| L26 | 10⁻⁵ m | 10 µm | cells, diatoms |
| L27 | 10⁻⁶ m | 1 µm | bacteria, crystal faces |

An object belongs to the LOD nearest to its size on a log scale: `n = round(21 − log10(size))`.
Thus L21 holds things from about 0.32 m to 3.2 m.

The full range is 27 powers of ten. A position in whole micrometres needs 90 bits per axis, so a
128-bit integer per axis is sufficient for any point in the galaxy.

## 3. Seeds

### 3.1 The hash

The draft adds the coordinates to the seed. Do not add them: cell (1, 2, 3) and cell (3, 2, 1) would
then get the same number, and the galaxy would repeat itself along diagonals. **Mix** them with a
hash.

```
mix(z):                                     # SplitMix64, all arithmetic modulo 2^64
    z = z + 0x9E3779B97F4A7C15
    z = (z xor (z >> 30)) * 0xBF58476D1CE4E5B9
    z = (z xor (z >> 27)) * 0x94D049BB133111EB
    return z xor (z >> 31)

seed(w0, w1, ... wn):
    h = 0
    for w in words:  h = mix(h xor w)
    return h

cell_seed = seed(GALAXY_SEED, frame, e, ix, iy, iz, name(channel))
u01(h)    = (h >> 11) / 2^53                # a number from 0 up to, not including, 1
name(s)   = seed(the bytes of the text s)
```

- **frame**: the seed of the parent's *address*. It is 0 for the galaxy itself.
- **e**: the size of the cell as a power of ten in metres. It is used, not the LOD number, so new
  numbers for the LODs do no harm.
- **ix, iy, iz**: the whole-number cell position.
- **channel**: the *name* of the use: "count", "place", "item", or the name of an input.

Test values for the galaxy seed 830007985 (`devtools/check_docs.py --seeds` prints these):

| frame, e, x, y, z, channel | Hash | u01 |
|---|---|---|
| 0, 21, 0, 0, 0, count | `0x5dd2d9f1d9e08c37` | 0.366498586221 |
| 0, 17, 5216, 6893, 5021, count | `0x6ff677977a5eb2a1` | 0.437354540331 |
| 0, 17, 6893, 5216, 5021, count (x and y swapped) | `0x8d32231e3c8d4309` | 0.551546282656 |
| 0, 17, 5216, 6893, 5021, place (other channel) | `0xb9643f0a6865ab3a` | 0.724185886422 |

### 3.2 The same result on every computer

Hashes use whole numbers, so they always agree. Floating
point does not always agree between a CPU and a GPU, or between two GPUs. Therefore:

- Decisions (does it exist, which item, how many) run on the CPU, from hashes.
- The GPU makes only looks (surface detail, colour, glow).
- `sin`, `exp` and `pow` in decisions come from one maths library that we ship, not from the
  operating system.

### 3.3 A change must not cascade

We will tune this galaxy for years. A small change at one LOD must not make a new world below it. The
seeds use the idea of *consistent hashing*: each thing draws its own lot, from its own name, and does
not care about the others.

| Rule | So this change ... | ... has only this effect |
|---|---|---|
| A child seed comes from the parent's **address**, never from its values | new colours for a planet | its forests, rivers and animals keep their seeds |
| An input takes its channel from its **name** | a new input in a formula | the other inputs keep their values |
| Items draw lots; the best lot wins: `−ln(1 − u(cell, item)) / weight`, lowest wins | a new item in the catalogue | it takes the cells that it wins; no other cell changes |
| Object number i has its own seed. A higher density adds numbers at the end | 5 % more stars | all old stars stay |
| Retries (section 6.4) are not part of the address | a different try wins | moons and land keep their seeds |

`devtools/stability.py` measures this:

| Change | Result |
|---|---|
| 1 new item among 40 | 2.5 % of the cells change, all to the new item. A simple `hash mod 40` would change 97 % |
| 1 new input in the middle of `FLYER` | 0 other inputs change |
| 5 % more density | 4.9 % more objects, 0 old objects lost |

**What still goes down: facts.** If a change turns land into sea, the trees there go. That is correct.
But it is local: a forest on the next hill does not notice. If the sea goes away again, the same trees
come back.

**To make one level new on purpose,** add a version word to the channel of that level only, for
example "count/2". All other levels stay.

## 4. Frames and addresses

### Why one grid is not enough

A fixed grid is correct for the galaxy, if the grid turns with it (below). It is wrong
for a planet. A planet moves about 30 km each second, so it would leave its grid cell before you could
look at it, and a tree on it would get a new seed each moment.

The solution is the hierarchy that the draft suspected. A grid that travels with a thing is a *frame*.

**Everything moves, except the galaxy.** The galaxy is the zero point: it stands still because we
measure all else from it. So "does it move?" does not decide who gets a frame. The question is **"does
it carry smaller things that must stay with it?"** A planet carries forests, so it gets a frame. A gull
carries feathers and mites, so it gets one when you look that close. A star moves too, but only a
little, so the galaxy grid can hold it (see below). Its planets are in the frame of its system.

| Frame | Origin | Turns with | Holds |
|---|---|---|---|
| Galaxy | galaxy centre | the galaxy | L0 to L7: arms, nebulae, clusters, stars |
| System | centre of mass of a star system | nothing | planets, belts, comets, on orbits |
| Body | centre of a planet, moon, station or ship | the body | land, weather, forests, cities, animals |
| Object | centre of one object | the object | its small details: bark, scales, mites on a wing |

### The decimal trick

Each LOD is one power of ten, so each LOD is **one more decimal digit** on each axis. A cell address
is three decimal numbers. Cut a digit from each, and you have the parent cell.

```
galaxy cell at L5:   x 52104   y 68861   z 50017
its parent at L4:    x 5210    y 6886    z 5001
its parent at L3:    x 521     y 688     z 500
```

The length of the numbers tells you the LOD. The same rule works in a body frame: the cube round the
body is the first cell, and each digit makes it ten times smaller. For a planet of 12 000 km that
first cube is 10⁸ m, so 8 digits give a 1 m cell.

Body frames use a plain 3D grid, not a map with longitude and latitude. A map has poles and seams; a
3D grid has none. It also works for caves, floating animals and the inside of a space station.

### The address

```
<seed> / <galaxy cell>#<n> / b<path> / <body cell> [/ #<n> / <object cell>]
```

| Part | Example | Meaning |
|---|---|---|
| seed | `830007985` | the galaxy |
| galaxy cell | `5210.6886.5001#5` | object 5 of this L4 cell: a star system |
| body path | `b5.1` | planet 5, moon 1. `b5` alone is the planet |
| body cell | `52210736.48190025.57365272` | a 1 m cell on that body |
| object | `#2` | object 2 made by that cell |
| object cell | `417.533.208` | a small cell on that object |

Full example:

```
830007985/5210.6886.5001#5/b5/52210736.48190025.57365272/#2/417.533.208
```

Read it from left to right: this galaxy, this star, its fifth planet, this square metre, the third
thing there, this scale on its wing. The seed of a frame is the hash of the address before it. Thus
an address is also the full recipe for the seed.

### An address is a name, not a point in space

This answers the worry about marks that become wrong. The address says *which* star, *which* planet
and *which* ground. It does not say where they are now. "Now" comes from the address **and** a time:

```
position(address, t) = home(star) + wobble(t) + orbit(planet, t) + spin(t) · place on the ground
```

- **The galaxy turns.** The galaxy grid turns with it, so its turn changes no address.
- **Stars move against each other.** Each star moves on a small loop round its home cell: at most
  0.3 ly out, one turn in 28 000 years (0.03 ly for the small bodies of L6). So it is always in its
  cell or the next one, at any time, and the search for near stars stays cheap. In six months it moves
  about 2 AU at most.
- **Planets move millions of kilometres.** The body path `b5` finds the planet wherever it is.
- **A city on the ground** is in the grid of its planet, which turns with it.

So a mark on a city stays on that city, after six months or after ten thousand years. What the city
*looks like* then is the subject of section 12.

## 5. Placement: what is in a cell

### Size bands

Each cell makes only the objects of its own LOD. This solves two problems at the same time:

- **No disagreement between levels.** A 100 ly cell does not say "I hold 40 stars" and then get 38
  from its children. It does not count small stars at all.
- **Distant bright things come free.** Bright stars are rare, so put them at a coarse level. To draw
  the night sky, read all coarse cells and only the near fine cells.

For stars, the band is brightness, not size:

| Band | Stars | Cells in the disc | Stars per cell | Total |
|---|---|---|---|---|
| L2 | supergiants | about 7000 | 8 | 50 000 |
| L3 | red giants, bright blue stars | about 7 million | 4 | 30 million |
| L4 | 0.8 to 8 Suns: white, yellow and orange stars | about 7 billion | 0.8 | 5 billion |
| L5 | red and orange dwarfs | about 7 trillion | 0.013 | 90 billion |
| L6 | brown dwarfs, planets with no star | about 7000 trillion | 0.00001 | 70 billion |

Gas and clusters use size, so each level from L2 to L6 makes its own (`crates/core/src/space/gas.rs`).
A cell in the middle of an arm has 0.09 of them at L2, 0.022 at L3, 0.002 at L4, 0.0005 at L5 and 0.00015 at L6. Inside a
large cloud the small ones are 60 times as many. So most of space is empty: with key 4 (50 ly) you see about one of them in
the outer disc, 3 at 12 000 ly from the core and 8 to 10 near the core. 90 % are from 0.4 to 2100 ly long, and the middle one is 39 ly.

**Height.** Far out, half of them are less than 50 ly from the plane of the disc, and near the core about 100 ly. One in
five is in a second, thin layer that goes out to 1000 ly and more.

**Direction.** The disc turns and pulls all gas flat. Far out things lie in the disc, drawn out along its turn, and lean about
10 degrees. Jets stand on the disc. From 24 000 ly inward this order gets weaker, and near the core things stand in all directions.

**The tide of the core.** The inner side of a cloud goes round the core faster than its outer side, so the core winds it up.
Each layer turns by `Ω(R) · tide_age · loose`, where Ω is 200 km/s / √(R · (R + 300 ly)), and `tide_age` is an input from 0.5 to 8
million years. `loose` compares the density of the cloud with the density that the tide can pull apart. Small and dusty clouds
are dense, so they hold together longest. At 500 ly from the core 70 % of the clouds are drawn out, at 1500 ly a third, at 4000 ly one in
eleven, and at 12 000 ly none. The limits are 4 widths and 2.2 radians. Bubbles use their own age. Jets, and discs round a star,
do not change (`Gas::torn` in `crates/core/src/space/gas.rs`).

That is about 100 billion stars. Nobody ever makes them all. The bands also decide how far you see
(section 7).

### The steps

For a cell at LOD n:

```
1  ctx    = context(parent cells)                     # section below
2  mean   = density(ctx, cell centre) * band(n)
3  count  = poisson(mean, channel 0)                  # at most 8; make the cells finer if more
4  for each i:  position = 3 random numbers in the cell, channel 1 + i
5               keep it only if  u(object, "keep") < exact density at that point / mean
6               item   = best lot from the catalogue of LOD n that ctx permits   (section 3.3)
7               object = make(item, seed)             # section 6
```

**On the ground.** Take random points in the 3D cell. Keep a point if its height above the ground is
less than half a cell. Then move it straight down to the ground. This gives an equal number per
square metre on all slopes, with no seam anywhere.

**Near an edge of a cell.** An object can stick out of its cell by up to its own size. Therefore,
always read the 26 cells round the cell that you draw.

**No overlaps.** Give each object a rank from its hash. An object is removed if a higher rank is too
close. The test needs only the near cells, so the order of the visits does not matter.

### Context

Context is what a parent tells a child. It is a short, fixed list of numbers:

| Group | Values |
|---|---|
| Space | star density, gas density, dust density, age, metals, radiation, distance from the core |
| System | star temperature and brightness, orbit distance, year, day, tilt |
| Body | gravity, air pressure, air mix, mean temperature, liquid type, rock type, life level (0 to 5), level that builders once reached (0 to 5) |
| Place | height, slope, wetness, local temperature, wind, light, distance to water, distance to a road |
| Object | item, age, health, material, part (bark, leaf, scale) |

Each item in the catalogue states what it needs. Example: a palm needs life ≥ 3, 12 to 40 °C and
water within 300 m.

**Nothing is stored.** The program makes the context again when it needs it, from the top down, and
keeps the last few hundred parents in a cache. From the galaxy to a mite that is about 8 frames and
formulas, not 27 levels, because empty levels add nothing. Example of the chain:

| Step | Gives to the next step |
|---|---|
| `GALAXY` at the star's cell | 3.0 stars in this cell, the edge of an arm, medium metals |
| `STAR` | brightness 0.48, 5220 K, yellow-orange light |
| `SYSTEM` | planet 5 at 0.60 AU, 272 K before air is counted |
| `PLANET` | 0.95 g, 1.4 bar, sea on 72 %, life 3, palette |
| `TERRAIN`, `CLIMATE` | height 340 m, slope 4°, wet, 14 °C: grass plain |
| `HERD` | gazelles here now, moving east |
| `WALKER` | wool on the neck, skin at 33 °C |
| `MICROFAUNA` | a mite that lives in wool |

**A parent wins.** If the parent says "sea", the child cannot make a hill there. A child may only add
detail that is smaller than its own cell.

## 6. From item to object

An **item** is a line in the catalogue, such as *ash gull*. A **formula** is a program with inputs,
such as `FLYER`. Many items share one formula. The inputs make them different.

Formulas become Rust code in `crates/core/src/form/`, in five layers. Each layer uses the ones below:

| Layer | Example | Form |
|---|---|---|
| 5 Recipe | heron, owl, oak, badlands | a few lines: a body, its parts, smaller ranges. There can be thousands |
| 4 Body | `FLYER`, `WALKER`, `TREE`, `TERRAIN` | a function that reads the inputs and places parts |
| 3 Part | beak, eye, foot, crest, feather | a function or a table; it draws nothing when it is smaller than a pixel or two |
| 2 Surface | plumage, scales, bark, horn | the colour and gloss of a point |
| 1 Tool | noise, cells, tubes | mathematics |

An item takes its recipe from a word in its name ("ash **gull**"), or else from its catalogue group. `FLYER`, `WALKER`,
`TREE` and `TERRAIN` are done, and `NEBULA`, `SHELL`, `CLUSTER`, `JET`, `SHEET`, `THREAD`, `WAKE` and `DISC` for space. The others are still text in `data/ObjectFormulas/`.

### 6.1 Three layers

The value of one input comes from three layers, inside the range that the formula and the group give:

```
species = u01(seed(name(item), name(input)))
world   = u01(seed(planet, name(item), name(input)))
self    = u01(seed(object, name(input)))

t     = species + 0.35 * (world - 0.5) + 0.10 * (self - 0.5)
value = lo + (hi - lo) * reflect(t)                   # reflect folds t back into 0..1
```

- All ash gulls have a family look (species).
- The ash gulls of one planet are different from those of the next planet (world).
- Two gulls in one flock are a little different (self). Counts do not use this layer: all gulls of
  one world have the same number of wings.

### 6.2 How strange is life?

We do not force the rules of Earth on the universe. We also do not want a circus: if all things are
strange, nothing is. So each item draws its strangeness once **for each world**:

| Step | Share | Body plan | Optional features that are on | Example |
|---|---|---|---|---|
| Earth-like | 70 % | as usual | 35 % | a gull with two wings, a different beak and colour |
| Notable | 21 % | 1 or 2 usual things are different | 50 % | a gull with four wings |
| Very strange | 8 % | 70 % of the usual things are different | 80 % | five wings, no legs, a fan of ribbons |
| Hard to recognise | 1 % | not an animal formula at all | – | a cloud that grazes |

"Usual" is the entry of that name in the formula: two wings, four legs, two eyes. Measured on 20 000
worlds: 69.9 %, 20.8 %, 8.3 %. The last 1 % is set by the weight of its groups. Because the step belongs to an item *on a world*, gulls with four wings
are normal there: all of them have four, and the herd next to them can be quite Earth-like.

**A world can have its own habit.** Let one number of the planet move the shares, from a calm world
(85, 11, 3.5, 0.5) to a wild one (40, 35, 21, 4). The mean over all worlds must stay 70, 21, 8, 1.

**The last 1 %** has its own catalogue groups, "Hard to recognise". Such a thing uses the formula of a
cloud, a dune, a stain or a spark, with the behaviour of an animal: it has a path, it feeds, it moves
away from you. Nothing tells you. The annotate key says "cloud" at first. If you watch for a minute,
the card changes to "cloud?", and then to a name. The first time that this happens is one of the best
moments that this program can give.

### 6.3 The order of the rules

1. **Strangeness** sets which usual values hold and which optional features (inputs with a low end of
   0) are on.
2. **The group** in the catalogue narrows the range of an input, or sets it.
3. **Name words** win against both. "Six-leg gazelle" has six legs, because the name says so. Only the
   first part of a name counts: a "seal with a glass ball" is not a glass seal.
4. **The own values of an item** win always. They are in the catalogue, next to its name.

Rocks, buildings and stars use the same steps. A very strange house is welcome also.

### 6.4 Things that come before the item

Galaxies, stars, systems and planets come before the choice of an item, so their inputs come from the
object seed alone. Then the program chooses the item that fits: a planet with life 3 and grass can be
a "plain-and-herd world"; a dry one cannot.

**Living planets** are too rare if all is left to chance. So a planet at a good distance from its star
tries up to 256 seeds, in order, and keeps the first that can hold air, water and life. The search is
always the same, so the planet is always the same.

Colours use the same method, but the *world* layer is stronger. Each planet has one palette
(the formula `PALETTE`), so its plants, rocks and sky go together.

### 6.5 How much variety?

The catalogue has 42 631 items in 2304 groups. They use 128 formulas with 3569 inputs; a formula has 14 to 40
inputs, 28 on average. L16 to L24 (1 mm to 100 km) have 3500 to 4500 items each, the other levels 300 to 733.

The number of worlds is not the limit. The limit is how different things *look*, so tune the ranges by eye.

**Hand work stays possible.** Any item can fix any input, next to its name in the catalogue. Things that exist
only once, such as Ballerinas-v.49 itself, are in `data/fixed.json`.

## 7. What the camera can see

The size bands of section 5 answer this too. The camera asks each band one question: **how far away
can a thing of this band be, and still show?** That distance is the *reach* of the band. The program
reads the cells of a band only to its reach.

### Reach by light

A thing that shines is a point at any distance, until it is too faint. In the dark:

| Band | Stars | Reach | In cells |
|---|---|---|---|
| L2 | supergiants | 10 000 ly | 10 |
| L3 | giants | 1000 ly | 10 |
| L4 | Sun-like and brighter white stars | about 100 ly | 10 |
| L5 | red dwarfs | 10 ly | 10 |

It is 10 cells each time: about 4000 cells for each band, most of them empty or out of view. The result
is nearly what an eye sees from Earth, so the night sky is right with no extra work. City lights,
lava and explosions use the same rule.

### Reach by size

A thing that does not shine must cover some pixels. On a real screen (1080 lines, 60° view):

| Distance | An object of size s covers | Draw it as |
|---|---|---|
| 10 s | 100 pixels | full detail |
| 100 s | 10 pixels | simple shape |
| 1000 s | 1 pixel | a point |

- **In space** the reach is 10 cells.
- **On the ground** cells lie in a flat layer, so the reach can be 100 cells: about 8000 cells in view.
- **Further away the parent takes over.** You do not see trees there but the forest, as a colour and a
  rough edge that `FOREST` gives. The two forms fade into each other.

The rule of the draft comes out by itself: at LOD n, the band three levels up has a reach of
10 × s(n − 3) = 10 000 × s(n).

### The light round you moves the reach

An automatic exposure works like an eye: the brightest large thing in the view sets the faintest thing
that shows. Star brightness is counted in magnitudes (a larger number is fainter). **5 magnitudes less
make each reach 10 times shorter.** So one number moves all bands together.

| Where you are | Faintest star | A Sun-like star shows to | You see |
|---|---|---|---|
| In the shade of a planet, or on its night side | 6.5 | 70 ly | the full sky, the glow of the arms |
| Night, with a large bright moon | 4 | 22 ly | the moon and the brighter stars |
| Sunny side, no air, bright ground in view | 0 | 3.5 ly | your star, planets, a few stars |
| Sunny side, under air | −4 | 0.6 ly | **your star only**, perhaps a moon |

So the same planet gives two very different skies. Fly from the sunny side into the shade, and the
stars come out over a few seconds, the brightest first. The values are first values: tune them by eye.

### What stands in the way

- **A body** hides all that is behind it. In the shade of a planet, the planet itself is a black disc
  with a thin bright ring of air, and the stars are round it.
- **The horizon.** A person on Venutia sees 5 km of flat ground, but 126 km from a hill of 1 km. Cells
  below the horizon are not read.
- **Air and dust** make each reach shorter. In a dark cloud you see almost no stars. An infrared
  spectrum (section 11) gives them back.

### Always drawn

1. **The parent bodies.** The planet under you, its moons and its star.
2. **The sky picture.** All stars past their reach together give the glow of the galaxy. It is drawn
   into a cube map, and made again only when the camera moves more than 1 % of the distance to what it
   shows. The exposure works on it also.

The work per frame is nearly the same at each LOD. That is why the galaxy can be large and the program
small.

## 8. Drawing 27 orders of magnitude

**The problem.** A graphics card uses 32-bit numbers with about 7 digits. The galaxy needs 27.

**The solution.** The camera address is exact (128-bit whole numbers). The graphics card gets only
the *difference* from the camera, in units of the current LOD size:

```
gpu_position = (object_address - camera_address) / s(n)      # subtract first, then convert
```

The largest value is 10 000 and the smallest that matters is about 0.001. That is 7 digits: it fits.

**Changing the LOD.** When you go down one level, all numbers become ten times larger. The picture
does not move, because the camera zoom and the objects change together. The new band fades in over
the last third of the step:

```
f      = fractional part of the camera LOD          # 0 to 1
fade   = smoothstep(0.66, 1.0, f)
```

**Three ways to draw:**

| Way | For | Method |
|---|---|---|
| Volume | nebulae, clouds, discs, tails, auroras | march a ray through a density function on the GPU |
| Surface | planets, ground, asteroids | a mesh that gets finer near the camera; the height comes from the formula |
| Body | trees, animals, houses, ships | a mesh made once on the CPU, kept in a cache, drawn many times |

**Detail never ends early.** At each LOD the surface adds one more octave of shape. The next octave
is smaller than one pixel, so you do not see it arrive.

**Budget for one frame at 60 per second** (targets, not measurements):

| Part | Time | Note |
|---|---|---|
| Volumes | 5 ms | at half size (400 lines); a slow graphics card gets fewer lines, down to 220, and the 28 clouds that show most |
| Surface | 3 ms | about 1 million triangles |
| Bodies | 3 ms | 20 000 copies of 300 meshes |
| Sky, light, spectrum, exposure | 2 ms | |
| New cells | 2 ms | the rest runs on other threads and arrives later |
| Spare | 1.6 ms | |

Memory target: 1 GB, all of it a cache. If a new cell is late, its objects fade in later. The picture
must never stop.

## 9. Beauty: boundaries

People like the edge between order and chaos: the rim of the Mandelbrot set, a coast, the skin of a
gas cloud. Inside the cloud there is only pink fog. Far outside there is only black. The interest is
at the edge. So the program must do three things: make edges, make them fractal, and take the camera
to them.

### 9.1 Make edges

Every field (gas density, height, heat, wetness, age) has one or more **threshold values** where
something changes. The edge strength at a point is:

```
E(x) = exp( -((f(x) - c) / w)^2 )        # 1 on the boundary, 0 far away
```

Use E in the formulas. Put the detail, the bright colours and the rare items where E is high: new
stars on the skin of a cloud, foam and birds on a coast, flowers at the edge of a forest.

### 9.2 Make them fractal

Bend the input of the field before you read it, and add octaves:

```
f'(x) = f( x + a * noise(x / L) + (a/2) * noise(2x / L) + ... )
```

The *fractal dimension* D of the edge tells how rough it is: 1.0 is a smooth line, 2.0 fills the
page. Studies of what people like point to a middle range, about 1.3 to 1.5. Aim for this in coasts,
clouds and skylines. Leave it on purpose for effect: smooth ice, harsh lava.

### 9.3 Guarantee them

Each cell must have a boundary in it or near it. The test is cheap: read the field at the 8 corners
of the cell. (Cells are cubes. They are only a way to count space, and you never see them.)

```
if all 8 corners are on the same side of every threshold:
    with probability 0.7, add one FEATURE to the cell   # a lake, a rock, a dark lane, a storm
```

The other 30 % stays empty. Empty space makes the full places better.

### 9.4 Measure them: the interest score

Make a 64 × 64 grey copy of the view, four times each second:

```
edges  = mean edge strength at 3 scales                      # is there structure?
spread = entropy of the brightness histogram / 6 bits        # is it more than one tone?
depth  = min(1, number of bands with something visible / 5)   # is there near and far?
score  = edges^0.4 * spread^0.3 * depth^0.3                  # 0 to 1, after calibration
```

A view full of one blue star gets nearly 0. A view of 30 new stars in the skin of a cloud gets a
high score. Use the score for four things:

- **A hint.** If the score stays low for 3 seconds, a faint ring shows the direction and the zoom of
  a better view near you.
- **Arrival.** A jump to an object ends at the best distance (usually 2 to 4 times its size) with
  the light from the side, not at its centre.
- **The tour.** A key flies you from one good view to the next.
- **Tests.** Make 1000 random views at each LOD. If more than 30 % are dull, the formulas are bad.

### 9.5 The hexagon: one shape at all scales

Nature makes hexagons again and again, because they fill a surface with the least wall. So the hexagon
is a shared shape (`hexd` and `hex` in `FORMULAS.md`), and it comes back at many scales:

| LOD | Where |
|---|---|
| L0 | the six arms of Ballerinas-v.49, 60° apart |
| L14 | the jet stream round the pole of a giant |
| L17 | crack land, city blocks |
| L20 | basalt columns |
| L23 | honeycomb |
| L24 | snow crystals, the lenses of an insect eye |
| L25 | pores and scales on the skin of an animal |
| L26 | the net of a glass shell |

- **Not too perfect.** Bend natural hexagons and change their sizes a little. Only builders and
  crystals make exact ones.
- **Not for the address grid.** Hexagons do not divide into smaller hexagons, and they do not fill 3D
  space. The grid stays a cube, and hexagons are drawn in it. So nothing in 9.3 changes.

## 10. Movement

### 10.1 Scale drive (the standard)

Speed follows the LOD. At LOD n the speed is `k × s(n)` per second, with k from 0.1 to 10. The view
feels the same at each scale: you cross your surroundings in some seconds.

- Zoom out one LOD, and the speed is ten times higher.
- Near a surface the speed is limited to the height above it, per second. You cannot hit a planet by
  accident. You arrive softly at each scale.
- Zoom goes to the point under the mouse, so you can dive at a star, then its planet, then a beach.
- From the full galaxy to a 1 m stone is 21 levels. At 2 levels per second that is about 11 seconds.

### 10.2 The Spinner Ship

Speeds up for half of the trip, turns, and slows down for the other half. But
does it so fast the player doesn't have to walk away for months to get a
realistic travel time. We need a fictional ship that can accelerate all
subatomic particles inside a field simultaneously. And prevent things from
outside the field entering the field.

**How strong is the push?** 1 g is a push that adds 9.8 m/s to the speed each
second. A trip to the nearest star (4.2 ly), with the real rules of relativity:

| Push | Time on the ship | Time outside |
|---|---|---|
| 1 g | 3.5 years | 5.8 years |
| 100 g | 43 days | 4.2 years |
| 1.6 million g | 10 minutes | 4.2 years |
| **2.2 million g (standard)** | **7.4 minutes** | **4.2 years** |
| 3.4 million g | 5 minutes | 4.2 years |

The player picks the trip time, 5 to 10 minutes, and the program computes the
push. For a distance d, a push a, and the speed of light c:

```
time on the ship = (2c / a) · acosh(1 + a·d / 2c²)
time outside     = 2 · sqrt((d / 2c)² + d / a)
```

**Long trips take only a little longer.** With the standard push:

| Trip | Time on the ship | Time outside |
|---|---|---|
| Planet to moon (384 000 km) | 8 seconds | 9 seconds |
| Star to planet (1 AU) | 1.7 minutes | 8.8 minutes |
| Nearest star (4.2 ly) | 7.4 minutes | 4.2 years |
| Across a cluster (50 ly) | 8.6 minutes | 50 years |
| Along an arm (1000 ly) | 10 minutes | 1000 years |
| Across Ballerinas-v.49 (100 000 ly) | 12 minutes | 100 000 years |

No material can hold such accel/decel at those fast rates. The spinner ship has
a field that pushes each atom equally using subatomic spin fields, so the crew
feels nothing.

Spinner ship's field also prevents outside matter from coming in via bent (spun)
spacetime around the ship. Otherwise tiny neutrons in space flying through the
ship and occupants at nearly light speed and at millions per second would probably
tear everyone into shreds.

### 10.3 The view near the speed of light

**The true view.** For speed β (a part of the speed of light), with
γ = 1/√(1 − β²) and θ
the angle from the direction of travel:

```
direction:   cos θ' = (cos θ + β) / (1 + β cos θ)
colour:      D = γ (1 + β cos θ)         every wavelength is divided by D
brightness:  total light is multiplied by D^4 for wide objects
```

At 0.9 c, the front half of the sky shrinks into a circle of 26° round the
front. In the middle of a torch trip γ is about 5 million: the full sky is one
point ahead, and its light is gamma rays. This is correct, but nobody can read
it.

**Relativistic View Slider** During a trip, a slider r goes from calm to true:

| r | Name | You see |
|---|---|---|
| 0 | Calm | the sky as from a ship that stands still at this place. Stars have normal colours and stream past, as in films |
| **0.5** | **Standard** | nearly all the sky is in the front half of the view, a little blue ahead, red and dark behind |
| 1 | True | the true directions and brightness. The spectrum follows the speed, so the light stays visible |

```
angle:       θ_show = (1 − r) · θ + r · θ'
colour:      D_show = (D / γ)^r = (1 + β cos θ)^r
brightness:  multiply by D_show^4, then the automatic exposure
```

Division by γ is the step that keeps the light visible: it moves the red, green and blue points of the
spectrum (section 11) with the speed. What stays is the difference between front and back. Turn this
off in the spectrum dialogue, and at r = 1 you get the raw view: move the points by hand to see at all.

The slider changes only the picture, never the trip or the clocks. The stars and the sky get this
effect. Near objects bend also, but we do not simulate that: a ship at this speed is never near things
for long.

## 11. Spectrum

Much of space is interesting only in light that people cannot see. So the program does not keep red,
green and blue. Each source gives its light as a **simple spectrum**, and the view turns it into
colour at the last step.

A source is the sum of three parts:

| Part | Inputs | Examples |
|---|---|---|
| Heat | temperature, amount | stars, lava, warm dust, animals |
| Lines | up to 4 wavelengths, amounts | red hydrogen 656 nm, green oxygen 501 nm, neon |
| Power law | slope, amount | jets, pulsar winds, X-ray sources |

The **S**pectrum dialogue has a bar from radio (1 m) to gamma rays (1 pm) on a log scale, with five
handles: the low end, the high end, and the points for red, green and blue. The GPU computes the
light at the three points, so a change is immediate and nothing is generated again.

| Preset | Red, green, blue points | Good for |
|---|---|---|
| Eye | 610, 550, 465 nm | everything normal |
| Warm dust | 160, 70, 24 µm | clouds where stars form |
| Through the dust | 2.2, 1.6, 1.2 µm | the galaxy core |
| Heat | 12, 10, 8 µm | animals at night, volcanoes |
| Ultraviolet | 300, 220, 150 nm | hot stars, auroras, flower marks |
| X-ray | 4, 1, 0.3 nm | black holes, neutron stars |
| Hydrogen radio | 21 cm, three speeds | how the arms turn |

Surfaces that reflect light have a colour curve with 8 values, from 100 nm to 20 µm. Flowers can thus
have marks that only an ultraviolet view shows.

## 12. Time

Come back in six months, and the planets have moved, some houses are new, and the forest is a little
different. This is possible, and it costs almost nothing.

TODO: Really? How. Fill this out. I need technical details in this section.

### 12.1 Time is an input, never a seed

If the time were in the seed, each second would give a different world. So the
seed gives the *thing*, and time only moves it. No step reads the state of an
earlier step. **To draw the year 5000 costs the same as to draw today**,
because nothing between them is computed.

`t` is the galaxy time in milliseconds, a 64-bit whole number. t = 0 is 1
January 2026, 00:00 UTC.  The normal clock is the real clock. Thus the galaxy
lives on while the program is closed.

TODO: Set t=0 as year 0 CE. Do we need this at millisecond levels? I guess if
we want to watch fast-moving phenomena like eruptions, supernovae, etc, we do
need at least sub-second resolution. How far in the future can we go with
64-bit milliseconds?

### 12.2 Four ways to change

| Way | For | How |
|---|---|---|
| **Exact** | orbits, days, tides, pulsars, herd paths | a function of t; go to any date at once |
| **Slow** | dunes, rivers, storms on giants, size and lights of a city | two random values and a smooth line between them; new values each T years |
| **Life** | trees, animals, houses, nests | each place has a series of lives; the seed is (place, number of the life) |
| **Events** | lightning, eruptions, supernovas | the start time comes from the hash of `floor(t / period)` |

`FORMULAS.md` ("Inputs that change with time") gives the two formulas and T for each kind of thing.

**A city as an example.** Each plot has a life time between 5 and 200 years, and its own start. So the
city never jumps; it changes house by house. Measured on 20 000 plots:

| You come back after | Houses that are new |
|---|---|
| 6 months | 2.8 % |
| 10 years | 43 % |
| 100 years | 93 % |

The streets and the harbour change more slowly than the houses. So you know the place again, but it
is not the same.

**Speed.** Meshes stay in the cache with the number of their life and a coarse age (16 steps). If
nothing passed a step, nothing is built again. At normal speed almost no mesh changes.

**Near you, things are live.** A herd follows its path as a function of t. When you are close, a live
simulation takes over, from that state. When you go away, it is dropped.

**The clock** can stop, run normally, run back, or run up to 10⁹ times faster (30 years per second).

### 12.3 Marks: Then, Now, Follow

A mark (section 14) holds the address **and** the time. When you open it, you choose:

| Key | Name | You get |
|---|---|---|
| T | **Then** | the exact view that you marked: same light, same clouds, same birds |
| N | **Now** | the same place today. The camera has the same position relative to the thing |
| F | **Follow** | you start at Then and the time runs to Now, with the camera tied to the thing |

**Follow** is your idea, and it is worth a key of its own. In 20 seconds, six months pass: the planet
runs round its star, seasons go over the land, dunes walk, a tower grows. Then the clock becomes slow
and stops at Now. Details:

- **Time curve:** start slowly, then fast, then slowly again:
  `t(x) = then + (now − then) · ss(0, 1, x)`, x from 0 to 1 in 20 seconds. Hold a key to go
  slower. Drag to move through time by hand.
- **What the camera is tied to:** the frame of the mark. For a city it is the ground, for a planet it
  is the orbit frame. Alt + F ties it one frame higher, to see the planet run instead of the city grow.
- **No flicker.** In fast time, days would flash many times each second. That is ugly, and it is
  dangerous for some people. When a day is shorter than 2 seconds, the light goes softly to the mean
  light of the day. Clouds and waves go to their mean also.
- **If the thing is gone:** an animal dies, a house falls. The mark then goes to the next thing above
  it: from the gull to its flock, from the house to its street. The card says what happened: "This
  gull died 3 months ago. This is its flock."

### 12.4 Limits

- **Arms and clouds** change so slowly that Then and Now look the same. In the time of a supernova
  shell (100 to 10 000 years) you can see growth. Run the clock fast to see it.
- **Before and after.** Some 10 000 years each way are good everywhere. Further away, seeds still
  work, but planets do not get older and stars do not die. For journeys of 100 000 years this is
  accepted: only ruins and life change.
- **Weather** at a given t is always the same weather. So a marked sunset stays a marked sunset.

### 12.5 Builders: lights and ruins

Thinking life is rare at any one moment, but the galaxy is old. So:

- **Ruins** are the normal trace. `tech` tells what builders reached *once*. Each place has a year
  when it was left, most often 1000 to 10 million years ago, and the ruin has that age.
- **Lights** are rare: about 1 in 100 ruin worlds. Nobody is at home. Machines still light the
  streets, and still repair and build. These are the cities that change while you are away.
- **Hearths** are places with living builders. There will be 30 to 50, in one list, set by hand or by
  the game. The list is empty in the explorer. The catalogue items that need a hearth stay hidden.

A hearth is a line in a file (address, kind, time from and to), not a rule in a formula. So the game
can add one without a change to the galaxy.

## 13. Controls and screen

### 13.1 Flight keys

| Keys | Action |
|---|---|
| W S / A D / R F | forward, back / left, right / up, down |
| Q E | roll |
| Mouse drag, or two fingers on a trackpad | look and turn |
| Shift + drag | pan |
| Wheel, pinch, or `+` `-` | zoom: change the LOD at the point under the mouse |
| Shift, Ctrl (hold) | 10 × faster, 10 × slower |
| O | orbit the object in the centre |
| G | go to the object under the mouse |
| Space | stop; press again to stop the clock |
| B | go back to the last place |
| T | tour |
| I | annotate (13.3) |
| K | snapshot (section 14) |
| `/` or `?` | help |
| N, P, V | pie menus (13.2) |

### 13.2 Pie menus

A key opens a pie at the mouse. Each item shows its key. Press the key or click. Backspace goes back
one menu, and Esc closes. The pattern is the same as in `adviser-botarena` (`client/game/src/pie.rs`).

```
N/avigation
  S/peed (per second)   A/uto  1/Light year  2/Light hour  3/Light second  4/10 km  5/1 km  6/100 m
  L/OD change           1/Galaxy L0  2/Cluster L4  3/System L8  4/Planet L14  5/Land L17
                        6/Human L21  7/Insect L24  8/Cell L26
  D/rive                S/cale  T/orch ship (then: trip time to the nearest star, 5 to 10 min)
  C/lock                S/top  N/ormal  F/aster x10  R/everse

P/lace
  C/oordinates of this view (copies the address)
  N/ame this view (snapshot)
  O/bject names on or off
  G/o to an address (paste)
  S/aved places         then: T/hen  N/ow  F/ollow (section 12.3)
  R/andom good place at this LOD

V/iew
  B/rightness           A/uto  H/igh  M/edium  L/ow
  C/ontrast             H/igh  M/edium  L/ow
  S/pectrum             (opens the dialogue)
  F/ield of view        W/ide  N/ormal  T/ele
  R/elativity           slider: 0 calm sky ... 1 true sky, normally 0.5 (section 10.3)
  H/ide everything
```

The draft had the same list for speed and for LOD change. The LOD list now uses the levels, because
"100 m" as a speed and "100 m" as a view size are different things.

### 13.3 Annotate

Press **I**. The program marks up to 12 objects, the most interesting first, with thin lines and
names. Click one, or hold the mouse on it, for its card:

```
VENUTIA                                        rocky planet, L14
  Size        15 800 km across, 0.95 g
  Made of     basalt; air 1.4 bar: nitrogen 76 %, oxygen 22 %
  Weather     10 °C mean, sea on 72 %, 3 storms now
  Orbit       planet 5 of 7, 191 days, 2 moons
  Interest    0.81, best view from 40 000 km
  Formulas    PLANET, TERRAIN, CLIMATE, CLOUD, RIVER          [Tab: all inputs]
  Address     830007985/5210.6886.5001#5/b5
```

**The card can be wrong.** It says what a careful traveller would think. For the strangest 1 % of
life it says "cloud" until you have watched long enough (section 6.2). Tab always tells the truth.

**Tab** shows every formula, input and value. This is also the best tool to find errors in the
generator, so build it early.

### 13.4 Help

`/` or `?` (with or without Shift) shows all keys on a dark layer over the picture. It lists first the
keys that do something in the present view. The list comes from the same table as the keys, so it is
never out of date.

### 13.5 The explorer of today

`make explore` shows the things that have a formula in Rust. It is the place to judge how things look. Some keys of
13.1 have another use here. Press `/` for the list.

| View | What it shows |
|---|---|
| One thing | Turn it, go near: the mesh becomes finer. Space: it moves |
| Many worlds | The same kind on 15 worlds |
| Individuals | 15 of one kind on one world |
| Kinds like it | 15 kinds with the same recipe. If their sizes are very different, all are shown at one size |
| Stand on the land | Walk (W S A D) between trees and birds. Zoom changes the height of your eyes |
| Fly in space | From 45 km over a planet to the full galaxy |

**From the ground to the galaxy.** Hold `-` to go up and `=` to come down. The longer you hold the key, the faster it
goes. The wheel and a pinch do the same, to the thing under the mouse. There is no wall between the land and space:
at 4 km over the ground you go up through the clouds, and at 45 km over a planet with life you come down through them.

- **Speed follows the level.** W S A D and R F move at 0.8 of the distance to the target each second. On a land it is
  1 m/s with the eyes of a mouse and 6 m/s with those of a person. In space it is 40 ly/s in a view from 50 ly, 100 ly/s in a view from 125 ly, and more above that. The corner of the
  window shows both numbers. Shift is 10 times faster, Ctrl is 10 times slower.
- **Keys 1 to 8** fly to a level: land, planet, star system, near stars (50 ly), clouds (1500 ly), galaxy, core (from
  50 ly), black hole. `N`, `L` has the same list.
- **Click a name** to fly there. B flies back.
- **The place** is always in the lower left corner: the region, how far it is from the core and from the disc, and how many
  stars are there. **I** opens the card of the thing you selected: the last name that you clicked, or the star or planet that
  the view came to. The card stays open while you fly.
- **Space** lets time run fast, so the planets move. Real time is too slow to see.

**Gas is faint.** From a planet or a star system a cloud is only a haze. It becomes clear when the view is as wide as
the cloud, as in a photograph that waits for the light. It also sinks away with distance: half of it shows from 7
radii and a tenth from 30, and what is many views away is dim too (`crates/core/src/space/sight.rs`). At the speed of key 4 a
cloud needs about 3 seconds to come up. The place in the window changes nothing. No gas ends at a line: thin wisps go on to about 5 times the size. Inside the disc the sky is nearly
black. Dust has almost no light of its own, and it hides the stars and the gas behind it.

What is there: the disc of the galaxy as light, stars in four bands (section 5), star clusters, gas clouds, shells,
jets, curtains, threads, tails and gas discs from the catalogue (section 5), the black hole and its jet, and for each star its planets, moons and rings. A living planet has the colours of its lands. Limits of today:

- Only a planet with life has a land to stand on. The land is not yet the exact place that you saw from space.
- Stars do not move, and there are no double stars, belts, comets or stations yet.
- `FOAM`, `ECHO` and `ARM` are not drawn yet. A `THREAD` shows 12 threads at most.
- The ring of gas at the core has its own form in the shader, and does not come from a formula yet.
- The inputs of `GALAXY`, `SYSTEM`, `PLANET` and `GASGIANT` give the numbers. The looks are in the shaders
  `godot/shaders/space_*.gdshader`.

**Flocks.** Birds and bats live in groups with the three rules of *boids*: stay apart, fly the same way, stay near. Each
one looks at its 7 nearest neighbours only, as real starlings do, so a fright goes through the group as a wave. 12 ways
of life (`crates/core/src/motion/style.rs`) change the rules: a cloud, a V, a row, a circle in warm air, a dart, a swarm,
a group on foot. Each body has mass: it rolls to turn, beats its wings harder to climb, and brakes to land.

**No holes in thin gas.** A ray goes through a cloud in about 25 steps. What changes along a thin surface is read where the
ray meets the surface, not at the end of a step, and one step ends where the ray is deepest in a round one. A surface
nearer to the eye than 0.22 radii of its cloud, or 0.6 of the view, fades, so you never see it cut open. Jets and threads are
soft lines and do not fade: the jet of the black hole is as bright from near as from far (`godot/shaders/space_glow.gdshader`).

**Nothing appears in one frame.** A new mesh shares the pixels with the old one while they change, far plants come out
of nothing slowly, and the ground moves from its coarse form to its fine form. This is a rule for all that we add
(`crates/stage/src/render/fade.rs`).

**No line is straight.** On a land and on the stage, a pass after the picture moves the pixels near an outline or a
crease by a small offset. The offset is noise that stays on the thing in the world, so it does not crawl when you move.
The roughness of the surface gives its size: glass and polished metal (0.01) keep a straight edge, 0.5 is ragged, 1 is
very ragged. The noise has octaves of 2 to 30 pixels, so an edge is equally ragged near and far. A thing in front also
pushes its edge out, not only in. The same pass mends a pixel that is not a number (NaN or infinite), so that the glow
cannot spread it into a flash. `--rough=0` turns the offset off (`crates/stage/src/render/rough.rs`).

**Trees of few faces.** Leaves are clumps: lumpy balls of 20 to 320 faces round the last forks. A clump stands for all
twigs past it. When a part of a tree is small on the screen, a few larger lumps take the place of its clumps, so a far
tree keeps its full crown: a trunk and one to three lumps, 20 to 120 triangles. A fir far away is one cone. Woods go
on to 2 km. Past that, the woods are the colour of their leaves on the ground, from the same map of woods and
clearings (`plants::woods`), so the trees have no edge. Where a plant goes into the ground, it takes the colour and the
light of the ground over a ragged line, and a branch has a collar where it grows from its parent: two things that
touch have no hard line between them (`touch` in `godot/shaders/skin.gdshader`).

**Living World Explorer** (in the menu of `~`): Next, Previous and Random. World number k of a run is a fixed random
point in the disc (from the seed of the run and k), and then the first star along a line from it that has a planet with
life (`Place::random`, `Galaxy::near`). So each number is always the same world, and no list is kept. Previous is B:
the view before, as for all views.

N, P and V open the pie menus. **Explore fauna** and **Explore flora** are in N: the next kind, a name, a random one,
another individual, another world. That menu stays open, so N, F and then N, N, N goes from animal to animal (N, E for plants). They have no other keys. C copies the command that opens the same view again, so
you can send a view with your comment. `make explore ARGS=--help` lists the arguments.

Tests and pictures of forms need no window: `make selftest` (two robots, some seconds), `make draw`, `make film` (one beat, 5 to 10 frames).

## 14. Places

Press **K**. The program suggests a name (section 14.2), you change it or press Enter, and it is
saved. A place is an address, a camera direction, a LOD and a time.

### 14.1 The file

One text file, `places.txt`, sorted by LOD. You can read it, edit it and send a line to a friend.
Each line works alone.

```
# <name> | <address> | look <yaw> <pitch> <roll> | L<camera LOD> | t <seconds> | <spectrum, if not Eye>

[Galactic L0-L4]
Pink Curtain     | 830007985/5216.6893.5021 | look 118.2 -6.0 0.0 | L4.4 | t 31190400 | Warm dust

[Stellar L5-L10]
Old Lantern      | 830007985/5210.6886.5001#5 | look 12.0 3.5 0.0 | L8.1 | t 31190460

[Planetary L11-L16]
Venutia          | 830007985/5210.6886.5001#5/b5 | look 201.7 14.0 -8.0 | L14.3 | t 31190460

[Land L17-L21]
Snake on Ridge   | 830007985/5210.6886.5001#5/b5/52210736.48190025.57365272 | look 77.0 -12.5 0.0 | L21.0 | t 31195804

[Small L22-L27]
```

`t` is the galaxy time in seconds (section 12.1). It is a part of each mark, always. Then, Now and
Follow all need it.

The camera position is the address itself. Add digits to make it more exact. A line of about 120
characters is sufficient for any point in the galaxy.

**Generator version.** If a formula changes, places can change. The first line of the file is
`version 1`. The rules of section 3.3 keep nearly all places as they were. If a change is
necessary, the version goes up and the program tells you.

### 14.2 Names

Each region has its own sound. When you fly to another part of the galaxy, you hear it in the names.

**Rules**

1. A name comes from the seed, the address and the language of the place. Nothing is stored or searched.
2. The language comes from the **naming zone**. It drifts a little at each step down.
3. Common pieces are common, and rare pieces are rare. Names are not evenly random.
4. At L1 and L2 no two names are equal. Further down, equal names become more and more normal.
5. Most names use A to Z. Some zones add accents, or a few Cyrillic or Greek letters.

The languages are in `data/LanguageModule/`, one file each. The generator (`crates/core/src/names/`) makes the
names. `ballerinas show French` prints examples. `ballerinas check` tests these rules and measures the numbers below.

**Naming zones.** The disc has a grid of 5000 ly squares, each with one centre at a random point in it. A place
belongs to the nearest centre. This gives 342 zones with natural borders, and the program reads
only 9 centres to find one (25 in rare cases). Each zone draws three things:

| Draws | From |
|---|---|
| Language | 50, see below. 46 are from Earth, and 4 are like nothing on Earth (Strange, Glass, Drone, Click) |
| Dialect | the weight of each piece moves a little, so two French zones are not the same (L3 and below) |
| Marks | 55 % of zones: none. 30 %: 4 of 10 words keep their accents. 15 %: all words keep them |

**Which language a zone gets.** First the family, then a language of that family:

| Family | Odds | Then |
|---|---|---|
| Germanic | 40 % | English about half of these, then German, Nordic, Dutch, Old English, Icelandic |
| Romance | 30 % | French, Italian, Latin, Portuguese, Romanian, Spanish: equal odds |
| All others | 30 % | 38 languages: equal odds, about 0.8 % each |

The odds are in `_Zones.json`, and `weight` in a language file sets the odds inside its family. So most of the
galaxy sounds near to home, and a strange sound is a small event. English has 66 zones, and most other
languages have 2 or 3.

| Zone | Large things (L1, L2) | Stars | Lakes, hills, towns |
|---|---|---|---|
| English | Pedeborough, Cary Vethwaite | Cambasle, Stoviry | Olddon (old hill), Showery |
| German | Rornekirchen, Thomburg Mahofen | Biessau, Kolbau | Grassee (grass lake), Donnergebirge (thunder mountain) |
| French | Moligny, Blasse Chaleville | Lassand, Annere | Lac-Goupil (fox lake), Mont-Jaune (yellow mountain) |
| Japanese | Hikashima, Suyo Hashima v.3 | Yoji, Kosunai | Omomine (heavy peak), Futazaki (two capes) |
| Strange | Isiloanu, Liamao Lainuiel v.3 | Soiraolou, Luleiar | Moarloun (iron lake), Lairoaloun |

**Which rule a thing gets.** Its size decides:

| LOD | Things | Rule |
|---|---|---|
| L0 | the galaxy | Ballerinas-v.49 only; other galaxies have no name |
| L1, L2 | arms, star seas, bubbles | a unique name, in the language of the zone at the centre of its own cell |
| L3 to L6 | clouds, clusters, shells, jets | a long name by sound, 6 to 9 runs, in the language of the zone, no drift |
| L7 to L12 | stars, and all that is as large as a star system or a star: discs, comets, stations | the star rule: 4 to 6 runs, drift 0.5 %, 3 % have a meaning |
| L13, L14 | planets, giants, large works | the planet rule: 6 of 10 use the stem of their star |
| L15 to L19 | lands, seas, hills; towns and works | the land rule or the town rule |
| L20 to L27 | all smaller things | no proper name, only the item |
| L3 to L27 | a **type** of animal, plant or lasting weather | a local name, see "Names for types" below |

A single animal, plant or cloud has no name at any size, but its type has one. On a planet, any other thing has
a name only if its formula has a `called` list (see "By meaning" below).

**Names for types.** The ash gulls of one planet differ from those of the next planet (section 6.1). So each
planet has its own name for them, and all ash gulls of that planet share it. The card shows both: "Moruvel (ash gull)".

| Type | One name for each | Which |
|---|---|---|
| Animals, plants, fungi | planet | nearly all of the 11 190 types. Not: nests, remains, single leaves, microbes |
| Weather | region | only what lasts or returns: storms, fogs, auroras, whirlpools, tidal bores. Not: a cloud, a sunset, a flash |
| Life in space | naming zone (L3 to L6), star (L7 to L12) | all. At L1 and L2 the unique rule stays |

- The seed is `seed(home, "type", item)`. So the name is the same all over its home, and nothing is stored.
- The language is that of the planet or region, with its drift. 4 % of types have a foreign name, as "kangaroo" in English.
- Half of the names are by sound, half have a meaning: *Oiseau de Cendre* (ash bird), *Schwarzsturm* (black storm).
- **The meaning fits.** Words such as "red", "snow" or "giant" come only from the name of the item. The other words
  say nothing that the picture can deny: "quiet", "night", "king". Passing states ("young", "broken") are not used.
  A word for a part only is not used: a serpent with small wings is not a "small snake".
- The word for the thing can be a likeness, as in "starfish": a jelly can be a bell, and a beetle a shield.
- Two types on one planet can have the same name: about 2.5 % of 300 types. That is normal, as with "robin" on Earth.
- **A moment has the name of its type.** Of the 12 473 items with a local name, 9830 are types. The others show one moment
  or a group: "paper bat asleep in a leaf" is a *paper bat*, "bird at its door" is one of the birds of this world, and a
  herd has the name of one of its animals. The card shows it: "Moruvel (herd in fog)". Such an item also takes the body of
  its type: use the hash of the type, not of the item, in the layers of section 6.1.
- All this is done when the data loads. At run time a moment costs one seed and one look into a list: 6 ns. The rules are
  words in `data/ObjectCatalogue/_Moments.json`. They are simple, so a few items get a type that is not the best.
- **Adjectives follow the noun** in 14 languages: *Tormenta Negra*, but *Orage Noir*. The forms are made at the start.

**Drift.** Each thing takes the language of its parent. Two small chances change this:

| Step | Drift: this thing and a part of all in it | Foreign: this one name only | Still in the language of the zone |
|---|---|---|---|
| L1 to L6 | 0 | 0 | 100 % |
| Star (L7 to L12) | 0.5 % | 0 | 99.5 % |
| Planet, moon | 4 % | 1 % | 95 % |
| Continent, sea, region | 8 % | 3 % | 88 % |
| Town, works | 5 % | 5 % | 86 % |
| Type of animal, plant, weather | 0 | 4 % | that of its planet or region, less 4 % |

After a drift, 30 to 70 % of the names inside come from the new language. So a planet in a French zone
can sound a bit English, and one of its continents a bit Spanish. In 60 % of the cases the new language
comes from a zone next door, so there is a reason for it.

**A language file** has about 600 place names, large and small, and 200 given names, 621 words with their meaning, building patterns, and 60 phrases. From them the program makes
three kinds of names:

| Kind | How | Where |
|---|---|---|
| By sound | It cuts the real names into runs of consonants and runs of vowels, and counts which run follows which. A new name walks through these counts | all levels |
| By meaning | A pattern takes words: `{terrain} {animal}` gives Roche-Loup, "wolf rock". The card can show the meaning | 40 % of lands, 30 % of towns, few stars |
| Popular | A short list for each world, used again and again, as Newtown is on Earth | 30 % of towns |

Common runs come often and rare runs seldom, because the real names are like that. The popular names
follow Zipf's law: number 2 is half as common as number 1, number 3 a third.

**The meaning fits the thing.** A lake must not be "Red Mountain". So:

- Each formula of a place has fitting words (`called`): `LAKE` has lake and pond, `DUNE` has dune, desert and sand.
- The item can say it better. Its last word before "with", "of" or "in" counts: a *wave-shaped rock* is a rock,
  also when its formula has other words first. `_Concepts.json` has lists of near words and of other words
  for the same thing ("gorge" is a canyon).
- Each pattern knows which part says what the thing is. In `{colour}{terrain}` it is the second word, and a lake puts
  "lake" there. In `Mont-{colour}` it is the fixed word "Mont", so only mountains use this pattern.
- A town can take any name: real towns have names such as Blackrock and Fishlake.

**No equal names at L1 and L2, with no search.** The place itself is written as a name:

```
slot   = the number of the place: (cell, object 0..7)      # L1: 8000 places, L2: 8 million
code   = slot · step mod size                              # step near 0.618 · size, no common factor
name   = read the code: each run takes a part of the range 0..size as large as its count,
         and the code tells which part we are in; go on inside that part; then a unique ending
number = what is left of the code when the name is full    # 0: write nothing, else " v.<number + 1>"
```

- Two places have two codes. So at some piece they go different ways, or they get different numbers.
- `step` uses the golden ratio, so places next to each other get names that are far apart.
- Common names leave more of the code over. So they get the version numbers: "Liamao Lainuiel v.3". About 1 in 6
  names has one. Ballerinas-v.49 fits this pattern.
- L1 names have one word and L2 names have two, so the two levels cannot meet.
- The endings of L1 and L2 belong to one language each, and no ending closes another one (`_UniqueEnds.json`).
  So two languages cannot make the same name. The check tests this.
- Vowels and consonants take turns, so a name can be cut in one way only. Marks do not count as a difference.

All 8 million L2 places were tested: 0 equal names.

**Below that, equal names are welcome.** The code is a hash, and what is left of it is dropped:

| Names | How many | Repeat a name that is already used | The most common name is used |
|---|---|---|---|
| L3 to L6 things in one zone | 30 000 | 5 % | 12 times |
| Stars within 100 ly | 3000 | 4 % | 5 times |
| Mountains of a planet | 1000 | 17 % | 27 times |
| Towns of a planet | 20 000 | 44 % | 248 times |

The address tells them apart. If two equal names are in one view or one list, the program adds the parent:
"Starograd (Gorovo)".

**Speed.** At the start the JSON files become compact tables: about 50 ms for all 50 languages. After that a name needs no
memory from the heap and no floating-point numbers, and each run of letters costs one random number and one look into
a table, for a table of any size (the alias method). Measured on an M2 Ultra:

| 10 000 names | One core | All cores |
|---|---|---|
| Stars of one zone | 0.96 ms | |
| Towns of one zone | 1.1 ms | |
| Types of animal, plant, weather | 1.3 ms | |
| L2, unique | 2.9 ms | |
| Mixed, each at a new place: find the zone, choose the language, write | 1.8 ms | 0.10 ms |

So JSON is fast enough as the source. If the start must be faster, save the tables in one binary file.

**Families.** 60 % of the planets take the stem of their star and a new ending: Eyanri*ck* has the
planets Eyanri*bourne*, Eyanri*bridge* and Eyanri*hampton*. Planet n takes the ending n places after that of the star, so
they always differ from the star, and from each other for the first 8 planets. Moons get short names.

**Marks have two kinds of names.** For a thing with a name, **K** suggests that name. For a view with no
main thing it describes: "Pink Curtain", "Snake on Ridge". You can also give any object your own name,
and the program then uses it everywhere.

**When the tables change.** A new place name in a file changes many names of that language, but nothing else.
A new language takes some zones. It also needs unique endings (`data_tools.py unique-ends`), and that can rename L1 and L2 things.
So finish the tables before version 1. Your marks keep their own names.

### 14.3 The Language Module is for more than names

The words and phrases are not needed for names alone. A sign over a shop, a word on an old stone, a greeting
at a hearth, a ship that calls you: all can come from the language of the place. Each file has a short grammar
in words (`grammar`), so that a later program, or a small language model, can make sentences. Not built yet.

The words were written from memory, not from dictionaries. Names need only the right sound. Before a
person reads real sentences in the game, somebody who knows the language must check that file.

## 15. Worked examples

### 15.1 From the galaxy to a gull

`python3 devtools/walk.py` makes these numbers from the seed 830007985. It is a small model of sections 3
to 6. (The names, the place on the ground and the text about looks are illustrations.)

**The region.** The script reads 2000 L4 cells (about 210 × 210 × 53 light years) in one arm. It finds
6958 stars of 0.8 to 8 Suns, and 388 living planets.

**The star.** Cell `5210.6886.5001` expects 3.0 such stars. Star 5 has 0.81 of the mass of the Sun,
0.48 of its light and a heat of 5220 K. Its light is a little more orange than ours.

**The system.** `SYSTEM` gives seven planets:

| Planet | Distance | Year | Heat without air | |
|---|---|---|---|---|
| b1 | 0.05 AU | 5 days | 928 K | bare hot rock |
| b2 | 0.11 AU | 14 days | 646 K | hot rock |
| b3 | 0.18 AU | 32 days | 495 K | hot rock |
| b4 | 0.38 AU | 95 days | 343 K | warm rock |
| **b5** | **0.60 AU** | **191 days** | **272 K** | **Venutia** |
| b6 | 1.31 AU | 612 days | 184 K | cold rock |
| b7 | 2.24 AU | 1357 days | 141 K | ice or giant |

**The planet.** Planet 5 is at a good distance. Tries 0 to 78 give a dead world. Try 79 gives Venutia:

| Value | Meaning for the view |
|---|---|
| 1.24 Earth radii, 0.95 g | nearly our weight: familiar trees and legs |
| 1.37 bar of air | flying is easy |
| 10 °C mean, sea on 72 %, ice caps | a cool blue world with many coasts |
| day 297 hours, year 191 days | a year has 15 long days: a sunset takes hours |
| volcano 0.05, 18 plates | calm, with long old mountain chains |

**The animals.** The same item on different worlds:

| Ash gull (`FLYER`) | Strangeness | Wings | Beak | Wing beat | Crest |
|---|---|---|---|---|---|
| Venutia, animal 1 | very strange | 5 | 1.03 | 49.8° | none |
| Venutia, animal 2 | very strange | 5 | 1.03 | 50.5° | none |
| world 2 | Earth-like | 2 | 0.40 | 49.2° | none |
| world 3 | Earth-like | 2 | 0.40 | 46.5° | 0.49 |
| world 4 | Earth-like | 2 | 0.40 | 39.7° | none |

On Venutia, *all* ash gulls have five wings and a very long beak. Nobody there finds this
odd. On 3000 worlds, 90 % of the ash gulls have two wings, and 10 % have three to six.

### 15.2 Make one gull

1. `HERD` gives the centre of the flock at time t and the offset of member 14.
2. `FLYER` reads its inputs. The wing area comes from weight, air and speed. Then it divides the area between the five wings.
3. The body is a soft union of 9 tubes. Feathers are LEAF shapes along the arm bones.
4. `COAT` paints it with the palette of Venutia: grey-pink back, dark wing tips.
5. At 100 m it is one mesh of 300 triangles from the cache. At 1 m it has feathers. At 1 cm,
   `TEXTURE` draws the hooks of one feather. At 0.1 mm, `MICROFAUNA` puts a feather mite there.

### 15.3 A cloud and its stars

The pillar nursery is an L4 item with the formula `NEBULA`.

- **From 100 ly:** a pink spot in an arm. Score low.
- **From 25 ly:** the skin of the cloud is a bright torn curtain, with some dark pillars. New stars
  shine at the pillar tips, because `NEBULA` puts them where `0 < shape < skin`. Score high. The tour
  stops here.
- **Inside:** density is even, no threshold is near. Pink fog. The score falls, and after 3 seconds
  the faint ring shows the way to the nearest pillar.
- **At a pillar tip (L5, L6):** new edges: a globule with a tail, a young disc in silhouette (L7).
- **V, S, "Through the dust":** the pillars become glass, and stars that were hidden in them appear.

One object gives five good views at five scales, and a bad one between them that the program knows is
bad.

### 15.4 A coast at five scales

The same `COAST` line, one more octave at each LOD:

| LOD | You see | New at this scale |
|---|---|---|
| L15 | the outline of a continent | plates |
| L17 | a bay with a cape | valleys that the sea filled |
| L19 | a beach between two rocks | sea stacks, foam lines |
| L21 | wet sand, a tide pool | ripples, shells, a crab |
| L24 | the last thin sheet of a wave | sand grains, bubbles with rainbow film |

The edge between land and sea is there each time. That is the full idea of section 9.

### 15.5 Six months later

You marked a city of lights, "Lamp Harbour", on 28 December 2026. On 28 June 2027 you open the mark and
press F.

1. **Then.** The same evening: the same clouds, the same lit windows.
2. **The clock starts.** The planet makes 0.96 of an orbit in these six months. The camera is tied to
   the ground, so the city stays in the centre, and the stars turn above it.
3. **Fast.** The light becomes the soft mean light of a day. Winter goes over the land. About 1 of 36
   houses is replaced by a new one. The sandbar at the harbour moves.
4. **Now.** The clock slows down. It is a different hour, with different weather. The planet is
   24 million km from its old place, and the star has moved less than 2 AU. You did not have to know.

### 15.6 Add a new item

You want a *lantern heron*. Write a draft of two lines, the group and the item:

```
# Large birds and flyers | FLYER
lantern heron
```

`python3 devtools/data_tools.py add-items 21 draft.txt` checks it and puts it into `LOD-L21.json`. Nothing more is
needed: "heron" gives long legs and a long neck, "lantern" makes it glow, the rest comes from the hash. If
you do not like it, set an input: `lantern heron: glow 0.6, leg 1.4`.

**What happens to old places?** The new item takes the cells that it wins: less than 1 % of the cells, because there
are thousands of items at this level. All others stay as they were (section 3.3).

## 16. Tech and size

### 16.1 Godot, with Rust for the generator

Use Godot 4 for the window, input, drawing and shaders. Write the generator in Rust, as a GDExtension.
This is the same pattern as in `adviser-botarena`, so its pie menu, help list and shader work can be
used again.

| Part | Language | Why |
|---|---|---|
| Seeds, addresses, placement, context | Rust | 128-bit numbers, the same result everywhere, tests without Godot |
| Meshes of bodies | Rust, many threads | many small loops |
| Volumes, surfaces, spectrum | Godot shaders | GPU |
| Camera, menus, places | Rust or GDScript | small |

Rejected: *Godot built with 64-bit positions*. It reaches the scale of a solar system, not of a
galaxy. The method of section 8 is necessary in any case, and then 32 bits are sufficient. Rejected:
*our own engine* (wgpu). It is smaller, but it costs months. Keep it as the plan if Godot is too large.

### 16.2 Size

| Part | Estimate |
|---|---|
| Catalogue, formulas and languages | 1.2 to 1.6 MB compressed, 5.4 MB as JSON (measured) |
| Generator in Rust | 3 to 6 MB |
| Shaders | 0.3 MB |
| One font | 0.1 MB |
| Sound | 0 MB, made from formulas too |
| Godot | **the main risk** |

Our own data is small. The engine sets the size. The normal Godot program for release is
probably larger than the full budget of 50 MB when it is not compressed. A build with only the needed
modules (no 2D physics, no 3D physics, no video, no XR) is much smaller. This is not measured yet, so
it is the first step of the plan.

## 17. Build plan

Each step ends with something you can look at, and a test.

| Step | Make | It is done when |
|---|---|---|
| 1 | An empty Godot + Rust program, built as small as possible | its size is known. More than 40 MB: decide about the engine now |
| 2 | Seeds (done), addresses, frames | the values of section 3 agree; parse and print of 1 million addresses gives no change |
| 3 | The table reader: catalogue, formulas, languages (begun: names are done; inputs of items are done for three formulas); the old presets as numbers | Rust gives the same numbers as `devtools/walk.py` |
| 4 | **Empty zoom:** a coloured cube at each LOD, L0 to L27 | you can zoom from 100 000 ly to 1 µm with no jump and no shake |
| 5 | `GALAXY`, `CLUSTER`, `STAR`, the sky | the galaxy looks good; you can go to any star |
| 6 | `NEBULA`, spectrum, interest score | 1000 random views: less than 30 % are dull |
| 7 | `SYSTEM`, `PLANET`, `GASGIANT`, `DISC` | Venutia is there, and is the same after a restart |
| 8 | Places, names, Then / Now / Follow, annotate, help, pie menus | send a line of `places.txt` to a second computer: same view; Follow has no flicker |
| 9 | `TERRAIN`, `CLIMATE`, `CLOUD`, `COAST`, `RIVER` | walk on Venutia; land from space with no loading screen |
| 10 | `TREE`, `GRASS`, `FLOWER`, `FOREST` | a forest at 60 frames per second |
| 11 | `WALKER`, `FLYER`, `HERD`, `COAT`, strangeness | gazelles walk; feet do not slide; a gull with five wings can fly |
| 12 | `CITY`, `BUILDING`, `SHIP` | lights of a city from orbit are the same streets on the ground; Follow shows it change |
| 13 | L22 to L27: `ARTHROPOD`, `TEXTURE`, `CELL`, `DIATOM` | dive from a gull to a mite on its feather |
| 14 | Torch ship, relativity slider, sound | fly from the Sun-like star to its neighbour in 5 to 10 minutes; the sky is clear at slider 0, 0.5 and 1 |
| 15 | The other formulas and their recipes | each group of the catalogue was looked at once |

Steps 1 and 4 carry the most risk. Do them first. Do step 15 one family at a time, for as long as it
is fun.

**Tests that always run:**

- Same address, two orders of visits: the same hash of the result.
- Same address, macOS and Linux: the same hash of all decisions.
- No object sticks out of the 27 cells that are read.
- Each formula with all inputs at the lowest value, at the highest, and 100 random sets: no error, no
  empty mesh, not too many triangles.
- Random views: the interest score by LOD.
- `devtools/check_docs.py`: counts, names and ranges.
- `devtools/stability.py`: a new item, input or density changes only what it must; strangeness is 70, 21, 8.
- `ballerinas check`: no equal names at L1 and L2 (all 8 million); drift, duplicates and speed stay as in section 14.2.
- `make test`: the seeds of section 3, and the same stars and planet as `devtools/walk.py`;
  the same input values as `devtools/check_docs.py`; the ranges in Rust and in the data agree; recipes fit their ranges.
- `ballerinas forms`: each item with a formula in Rust gives a good mesh.
- Go to t, away, and back to t: the same hash.

## 18. Decisions

### 18.1 Changes from the draft

| Draft | Now | Why |
|---|---|---|
| Seed + coordinates | hash of seed, frame, LOD, coordinates, channel | a sum gives the same number for many places |
| LODs in light years, then metres | powers of ten in metres, L0 to L27 | each LOD is one decimal digit |
| See 4 LODs above | each band has its own reach; the light round you makes it longer or shorter (section 7) | one rule for the night sky, for daylight and for a forest |
| A ship with 100 G | about 2.2 million g | the nearest star in 7 minutes of play (section 10.2) |
| Position in space gives the planet | the planet carries its own grid | planets move |
| Speed list = LOD list | two lists | they are different things |
| 300 to 500 items for each LOD from 1 mm to 100 km | 3504 to 4513 | done |
| 30 to 50 items for the other LODs | 300 to 733 | done |
| 20 to 40 pages for formulas and catalogue | JSON files, one for each LOD and each language | the catalogue is ten times larger now |
| The largest size is 1000 ly | 100 000 ly | decided by the owner: a full galaxy with a great black hole |

### 18.2 Facts that we break on purpose

- **Stars stay near home.** Real stars leave their neighbours in time. Ours go round a small loop, so
  that an address is good for ever.
- **The great black hole** has 140 million Suns, as in the Andromeda galaxy, not 4 million as in ours.
  Its dark disc is 14 AU wide: larger than the orbit of Jupiter. That is an L9 object with a good view.
- **Quasars and magellanic clouds.** A quasar is the active centre of a galaxy, so there can be only
  one here. The others are far lights in the sky. Magellanic clouds are small neighbour galaxies, not
  gas clouds. Here they are inside the halo (L1), so you can go there.
- **Life** is common: in the test region, about 1 in 18 stars of 0.8 to 8 Suns has a
  living world. Thinking life is as rare as it seems to be.
- **Giant animals and giant insects** ignore some limits of weight and breath.

### 18.3 Answers to questions in the draft

- **Ice clouds of methane and nitrogen: real?** Mostly yes. Titan has methane clouds and rain. Triton
  and Pluto have nitrogen ice and thin haze. Great lightning there is our addition.
- **Flight near the speed of light: possible and interesting?** Yes to both (section 10.3). It is a
  few formulas in the sky shader. A slider makes it easier to understand.
- **Godot?** Yes, with Rust. The size is the one open risk (section 16.2).
- **Coordinates or a hierarchy?** A hierarchy, and it is short: about 70 characters to reach a
  millimetre on an animal.

### 18.4 Decided by the owner

| Question | Decision |
|---|---|
| Size | 100 000 ly |
| Form | a spiral with 6 arms |
| Trip to the nearest star | 5 to 10 minutes of play |
| View near the speed of light | a slider from calm to true, normally in the middle |
| Names | naming zones with languages, drift at each step, unique at L1 and L2, duplicates further down |
| Strange life | 70 % Earth-like, 21 % notable, 8 % very strange, 1 % hard to recognise |
| Thinking beings | lights and ruins; later 30 to 50 hearths |
| Explorer or game | explorer first, a game later; game parts are welcome where they fit (section 19) |
| Time | the galaxy lives on; marks have a time; Then, Now, Follow |

## 19. Toward a game

The explorer comes first. But some rules of this design are already game rules, and they cost nothing
now. The first five fit the explorer also, so build them there.

| Idea | It uses | In play |
|---|---|---|
| **Old light** | time as an input (12) | You see a thing 500 ly away as it was 500 years ago: draw it at `t − distance / c`. You see a city of lights, fly there, and find a ruin |
| **The price of a journey** | the spinner ship (10.2) | 10 minutes for you are 1000 years for the others. Each long trip is a choice: what you leave will be gone |
| **The naturalist's book** | annotate (13.3), strangeness (6.2) | You fill a book by watching. Rare steps give more. The best page is a cloud that was an animal |
| **Eyes as tools** | spectrum (11) | A buried city shows only in heat. A flower path shows only in ultraviolet. You find new sensors in ruins |
| **Marks as trade** | places (14) | One line of text is a treasure map. Players send them to each other with no server |
| **Follow as a detective** | Then / Now / Follow (12.3) | Run the time of a ruin back. See the day when the lights went out |
| **Hearths** | the list (12.5) | 30 to 50 peoples, far apart. A message between them needs centuries, and you are the only one who travels |
| **Fuel and heat** | scale drive (10.1) | Brake at giants and stars to fill the tanks. A black hole gives a free push |
| **Traces** | the list of differences | A fire, a cairn or a name that you leave stays there. After 1000 years it is a ruin also |

**Three things to keep possible from the first day:**

1. **Differences.** What a player changes is a small list: address, time, change. The galaxy itself is
   never saved. Test: the program runs with an empty list, always.
2. **Position rules.** The generator (Rust) also answers "is this point solid?" and "what is here?"
   with no graphics. A game needs this for walking, and a server needs it also.
3. **Two clocks.** The time of the traveller and the time of the galaxy are different numbers. In the
   explorer they are equal. In the game the spinner ship pulls them apart.

