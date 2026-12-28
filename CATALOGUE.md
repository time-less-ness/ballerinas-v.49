# Catalogue of Items

The things you can find in Ballerinas-v.49, from 100 000 light years to 1 micrometre. `README.md` tells how
the program uses this list. `FORMULAS.md` gives the formula for each group.

## How to read it

The items are in `data/ObjectCatalogue/`, one file for each LOD. Each file has groups, and each group has:

| Key | Meaning |
|---|---|
| `name`, `formula` | what the group is, and what draws it |
| `set` | values or ranges for all items of the group |
| `preset` | the same in words, in the oldest groups. Build step 3 turns them into numbers |
| `needs` | the context that must be true |
| `items` | each item, with the inputs that it sets for itself |

- **Needs** is the context that must be true. No "needs" means that the group can be anywhere at
  that LOD. `life` and `tech` go from 0 to 5.
- **Items** share the formula and the ranges. The hash of the item name sets its species values, so
  each item has its own look. The same item is a little different on each world (README section 6).
- An item is at the LOD of its own size, about 0.3 to 3 times the size of the LOD.
- All items are fictional or general. A name such as "gull" means "an animal with that job and
  that general shape".

## Common needs

| Word | Meaning |
|---|---|
| *arm*, *core*, *halo* | the part of the galaxy |
| *ground* | a body with a solid surface |
| *air* | air pressure more than 0.01 bar |
| *sea*, *shore*, *river*, *lake* | in or at a liquid (water, methane, ammonia or other) |
| *cold*, *mild*, *hot* | below 0 °C, 0 to 40 °C, above 40 °C |
| *dry*, *wet* | little or much liquid in the ground |
| *life N* | the level is N or more |
| *tech N* | builders reached level N here, once. Nearly always they are gone: the item is a ruin, or machines keep it going (IMPLEMENTATION section 12.3) |
| *ruin* | only as a ruin |
| *hearth* | only at a hearth: one of the 30 to 50 places with living builders. The explorer has none yet |

**"Hard to recognise" groups** are the strangest 1 % of life. The formula is not one for animals: it
is a cloud, a dune, a stain. The thing is alive all the same. It has a `HERD` path, it eats, it avoids
you. The annotate key first calls it "cloud". It learns better when you have watched long enough.

## Preset words

`very low`, `low`, `high`, `very high` are parts of the input range: 0 to 0.15, 0 to 0.35, 0.65 to 1,
0.85 to 1. A number sets the input. Other words ("herbivore", "crown narrow") are short for a set of
inputs. Turn them into numbers when you build the group (README section 17, step 3).

## Name words

A name is also data. If one of the words in `data/ObjectCatalogue/_NameWords.json` is in an item name, it
sets an input, if the formula has it. Example: "four wing" sets `wings 4`. A name word wins against the
usual value and the group, at every step of strangeness. The own values of an item win against its name
words. Only the first part of a name counts, up to a word such as "with", "of" or "in": a "seal with a
glass ball" is not a glass seal. In names, `-` counts as a space.

---

## The files

`python3 devtools/data_tools.py show L21` prints a level. `data/README.md` tells how to add items.

| File | Size |
|---|---|
| `LOD-L0.json` | 100 000 ly |
| `LOD-L1.json` | 10 000 ly |
| `LOD-L2.json` | 1000 ly |
| `LOD-L3.json` | 100 ly |
| `LOD-L4.json` | 10 ly |
| `LOD-L5.json` | 1 ly |
| `LOD-L6.json` | 0.1 ly |
| `LOD-L7.json` | 670 AU |
| `LOD-L8.json` | 67 AU |
| `LOD-L9.json` | 6.7 AU |
| `LOD-L10.json` | 0.67 AU |
| `LOD-L11.json` | 10 million km |
| `LOD-L12.json` | 1 million km |
| `LOD-L13.json` | 100 000 km |
| `LOD-L14.json` | 10 000 km |
| `LOD-L15.json` | 1000 km |
| `LOD-L16.json` | 100 km |
| `LOD-L17.json` | 10 km |
| `LOD-L18.json` | 1 km |
| `LOD-L19.json` | 100 m |
| `LOD-L20.json` | 10 m |
| `LOD-L21.json` | 1 m |
| `LOD-L22.json` | 10 cm |
| `LOD-L23.json` | 1 cm |
| `LOD-L24.json` | 1 mm |
| `LOD-L25.json` | 100 µm |
| `LOD-L26.json` | 10 µm |
| `LOD-L27.json` | 1 µm |

---

## The edge of the world

Below 1 µm there is nothing new. The last level fades to soft colour. This is a rule of the design:
light itself has a wave of about 0.5 µm, so there is nothing smaller to see with eyes.
