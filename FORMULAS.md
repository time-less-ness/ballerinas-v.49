# Formulas

One formula for each family of items in the catalogue. `README.md` section 6 tells how an item, a
world and one object choose the inputs.

**The formulas move to Rust.** `FLYER`, `TREE`, `GRASS`, `FROND`, `SUCCULENT`, `FLOWER`, `FUNGUS`, `TERRAIN`,
`PALETTE` and `COAT` have their inputs in `crates/core/src/form/`. There the code is the truth, and the text here is only the idea. `COAT` and `PALETTE`
do not use all of their inputs yet. A test compares the ranges in Rust with the ranges in the data.

`HERD` is `crates/core/src/motion/`: how one animal moves, the rules of a group, and 12 ways of life. `GALAXY`, `SYSTEM`,
`PLANET` and `GASGIANT` give their inputs to `crates/core/src/space/`, and the shaders `space_*.gdshader` draw them.

`NEBULA`, `SHELL`, `CLUSTER`, `JET`, `SHEET`, `THREAD`, `WAKE` and `DISC` are `crates/core/src/space/gas.rs`, with their
items from the catalogue. Their inputs are in `gas_inputs.rs`. No gas has a hard edge: the shader adds two wider, weaker
copies to each sheet, thread and jet, and a long thin haze to each cloud and shell. All of them also have detail with no end:
octaves of noise, each 3 times smaller, until one is smaller than 2 pixels, drawn out along the gas (`fine` in their math),
with a few odd cells (`oddity`). It crumples the skin of a nebula, a shell and a sheet, and changes the density of the
others. Near the eye a step of the ray is cut into 2 or 4 parts. What is read in a step that moves with the eye must not
change with it, or the gas boils: a jet reads its detail once for each ray. A nebula also shows what its hot stars did
(`Galaxy::sculpt` in `gas.rs`): its own stars and bright ones near it cut hollows, light the rims that look at them, and
comb the fine detail into pillars that point at them. The stars come first and the gas reads them, so nothing changes in time.

**A size has a log spread.** `size 0.3..3 of LOD` with an even spread gives 3 of 4 things a size from 1 to 3, so all
look the same size. All such inputs are `log` now. **Not all inputs are in the mathematics yet:** in the text of most
formulas, more than half of the inputs have no line that says what they do. Write that line when the formula goes to Rust.

To add a kind of thing, add a recipe in `crates/core/src/form/recipes/`. To add a shape, add a part in `parts/`.

## How to read it

- **Inputs** give `name low..high unit`. `log` means: spread the values evenly on a log scale,
  `value = lo * (hi/lo)^t`. An input with no unit is a pure number.
- `n(p)` is smooth noise from −1 to 1. `u` is a random number from 0 to 1. `r` is the distance from
  the centre, with the object radius as 1 if not stated. `θ, φ` are angles.
- `n` marks a whole number (a count or a kind): round it.
- **Usual** gives the body plan that is normal on Earth. How often an item keeps it depends on the
  strangeness of the item on that world (README section 6.2).
- An input with a low end of 0 is an **optional feature** (not `hue` inputs, and not inputs with a
  usual value). It is off, exactly 0, for many items: 65 % of the Earth-like, 20 % of the very strange.
- **Context formulas** (`PALETTE`, `GALAXY`, `ARM`, `CLUSTER`, `STAR`, `SYSTEM`, `PLANET`, `CLIMATE`)
  are different. They come before the choice of an item, so each input comes from the seed of the
  object alone, over the full range, with no optional features.
- Inputs named `hue` are steps round the colour wheel (0..1), mixed into the palette of the world.
- The formulas give good looks at low cost. They are not a physics simulation. Constants are first
  values: tune them by eye.
- A field formula gives a density or a height at a point. A body formula gives a mesh.

## Tools used by all formulas

| Tool | Formula |
|---|---|
| Fractal noise | `fbm(p) = Σ g^i · n(p · 2^i)`, i = 0 .. octaves − 1, g = 0.5 |
| Ridges | `ridge(p) = Σ g^i · (1 − abs(n(p · 2^i)))²` |
| Bend | `bend(p, a) = p + a · (fbm(p + k1), fbm(p + k2), fbm(p + k3))` |
| Cells | `cell(p)` = distance to the nearest random point; `cell2 − cell1` is 0 on the cell walls |
| Hexagon | `hexd(p) = max(abs(p.x), abs(p.x)/2 + abs(p.y)·√3/2)`: the hexagon of width 1 is `hexd(p) < 0.5` |
| Hexagon cells | `hex(p)` = the nearest centre of two grids with step (1, √3), the second moved by (½, √3/2). It gives the cell number, the local point `q`, and the distance to the wall, `0.5 − hexd(q)`. For natural things, use `hex(bend(p, a))` |
| Edge | `E(f, c, w) = exp(−((f − c) / w)²)` |
| Step | `ss(a, b, x)` = smoothstep |
| Soft union | `smin(a, b, k) = −k · ln(e^(−a/k) + e^(−b/k))` |
| Power law | `x = (lo^(1−q) + u · (hi^(1−q) − lo^(1−q)))^(1/(1−q))`, q ≠ 1 |
| Heat colour | `B(λ, T) = λ^(−5) / (e^(0.014388 / (λT)) − 1)`, λ in metres |
| Golden angle | 137.508° between a leaf and the next leaf |
| Superformula | `R(φ) = (abs(cos(mφ/4))^n2 + abs(sin(mφ/4))^n3)^(−1/n1)` |
| Tube | sweep a circle of radius `ρ(s)` along a curve `C(s)`, s = 0..1 |
| Two-bone leg | hip, knee and foot from the cosine rule, foot on the ground |

## Inputs that change with time

All other inputs stay fixed. These move slowly. The seed never contains the time:

```
slow(x, t) = lerp(u(x, k), u(x, k + 1), ss(0, 1, frac(t / T))),   k = floor(t / T)
u(x, k)    = u01(seed(object seed, hash(input name), k))
life(p, t) = the generation g at place p, and its age:  start_g = (g + 0.8 · u(p, g)) · T
```

The cost is two hashes, for any t. `slow` changes a value. `life` replaces a thing by its child.

| What | Method | T |
|---|---|---|
| Star spots, flares, pulses | `slow`, sine | 1 hour to 30 years |
| Storms on giants, `GASGIANT` colours | `slow` | 1 to 300 years |
| Lava, smoke, `VOLCANO` activity | `slow` | 10 days to 1000 years |
| `DUNE` place, `RIVER` bends, `COAST` bars | `slow` | 5 to 500 years |
| `TREE`, `FOREST` places | `life` | 30 to 3000 years |
| `HERD` size, members | `slow`, `life` | 1 to 80 years |
| `NEST`, `FLOWER`, `FUNGUS`, `MAT` | `life` | 5 days to 5 years |
| `CITY` people, light, edge | `slow` | 20 to 200 years |
| `BUILDING` on one plot | `life` | 5 to 200 years |
| `RUIN` decay | grows with t − end | 50 to 1 million years |

---

**Things have mass.** What goes to and fro (a wing, a tail, a jaw, a branch) slows down before it turns, and speeds
up after. Use `swing(phase, haste)` from `tools.rs`, never a straight line that turns back at once. The body
answers too: it rises while the wings go down.

## The formulas

They are in `data/ObjectFormulas/`. `python3 devtools/data_tools.py show FLYER` prints one in a form that is easy to read.
A formula is in the file of the largest LOD that uses it. Smaller LODs use it too, by name.

| Family | Formulas |
|---|---|
| Animals | `ARTHROPOD`, `FLOATER`, `FLYER`, `HERD`, `MODULAR`, `NEST`, `RADIAL`, `REMAINS`, `SHELLED`, `SLITHER`, `SPACELIFE`, `SWIMMER`, `VOIDLIFE`, `WALKER` |
| Land | `CAVE`, `CLIMATE`, `COAST`, `CRATER`, `DUNE`, `FLOODSCAR`, `FRONTIER`, `ICE`, `KARST`, `LAKE`, `PATTERNLAND`, `RIFT`, `RIVER`, `ROCKFORM`, `SEA`, `SKYLAND`, `SLIDE`, `TERRAIN`, `VOLCANO` |
| Plants and like | `FLOWER`, `FOREST`, `FROND`, `FRUIT`, `FUNGUS`, `GRASS`, `LEAF`, `MAT`, `REEF`, `SUCCULENT`, `TREE`, `VINE` |
| Shared formulas | `COAT`, `PALETTE` |
| Small things | `CAPSID`, `CELL`, `CRYSTAL`, `DENDRITE`, `DIATOM`, `DROPLET`, `FIBRE`, `GRAIN`, `MICROFAUNA`, `MICROSCENE`, `PHASE`, `SPORE`, `TEXTURE`, `TISSUE`, `VIGNETTE` |
| Space | `ARM`, `BLACKHOLE`, `BREAKUP`, `CLUSTER`, `COMPACT`, `COSMICWEB`, `DISC`, `ECHO`, `ECLIPSE`, `FARGALAXY`, `FOAM`, `GALAXY`, `GASGIANT`, `JET`, `MAGNETO`, `MEGA`, `NEBULA`, `ODDWORLD`, `PLANET`, `ROCHE`, `SCATTER`, `SHEET`, `SHELL`, `SMALLBODY`, `STAR`, `STARFACE`, `SWARM`, `SYSTEM`, `TAIL`, `THREAD`, `WAKE` |
| Weather, liquid and light | `AIRLIGHT`, `BOLT`, `CLOUD`, `LIGHTFALL`, `LIGHTPLAY`, `PLUME`, `SKYGLOW`, `SMALLFLAME`, `STORM`, `SURGE`, `WAVE`, `WHIRL` |
| Works of thinking beings | `ARTEFACT`, `BARRAGE`, `BUILDING`, `CANOPY`, `CITY`, `CLOTH`, `DRAPE`, `FIELD`, `FOOD`, `GATHER`, `GATHERING`, `GLYPH`, `LATTICE`, `MACHINE`, `MICROWORK`, `MONUMENT`, `REALM`, `ROADNET`, `ROOM`, `RUIN`, `SCENE`, `SHIP`, `STATION` |

**Codes.** Some inputs choose a form by a number. The `codes` of the formula give the names: `ARTEFACT.kind` 0 is a
cup, 1 a vase, 2 a bell. In a draft you write the name: `hand bell: kind bell`.

**Called.** A formula of a place has the words that fit its proper name: `LAKE` is called lake or pond (README section
14.2). Things of a formula without `called` have no proper name on a planet.

**Type.** A formula of life or weather has the words for the local name of a type: `FLYER` has "animal; wing, bird".

**Animals** also read all inputs of `COAT`: colours, fur, glow.

---

## How to add a formula

1. Copy a formula that is near your idea (`show`). Give it 12 inputs or more. Few inputs make all items look
   the same.
2. Put a new input anywhere in the list. The channel of an input is the hash of its **name**, so no
   other input changes. Do not rename an input: that gives it new values everywhere.
3. Add it with `python3 devtools/data_tools.py add-formulas <LOD> draft.txt`, and a group of items that uses it with
   `add-items` (`data/README.md` tells the forms).
4. Run `python3 devtools/check_docs.py`.
