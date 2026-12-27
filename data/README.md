# The data files

All content of Ballerinas-v.49 is here. The program and the scripts read these files.

| Folder | Contents |
|---|---|
| `ObjectCatalogue/LOD-L<n>.json` | The items of one LOD. `_NameWords.json`: words in a name that set an input. `_Moments.json`: words that show a moment or a herd of a type |
| `ObjectFormulas/LOD-L<n>.json` | The formulas. A formula is in the file of the largest LOD that uses it, and smaller LODs use it too, by name. `_Shared.json`: `PALETTE` and `COAT` |
| `LanguageModule/<Language>.json` | One language each: words, names, phrases. `_Concepts.json`: the meanings that all languages share, with near words. `_Zones.json`: the odds of the language families. `_UniqueEnds.json`: made by `data_tools.py unique-ends`, do this after a new language |
| `fixed.json` | Inputs that are set by hand, such as the form of the galaxy |

You can edit the JSON by hand, or write a **draft** in the short form below and add it with
`devtools/data_tools.py`. A draft with an error changes nothing, and the tool lists the errors.

```
python3 devtools/data_tools.py show L21              print the items of a level
python3 devtools/data_tools.py show FLYER            print a formula with its inputs and ranges
python3 devtools/data_tools.py add-items 21 draft.txt
python3 devtools/data_tools.py change-items draft.txt    set more inputs, rename, remove
python3 devtools/data_tools.py todo ARTEFACT             items whose form is not set yet
python3 devtools/data_tools.py add-formulas 21 draft.txt
python3 devtools/data_tools.py add-language draft.txt
python3 devtools/data_tools.py check --lod 21        (or --language French, or nothing for all)
```

## Items

```
# Large birds and flyers | FLYER | span 0.5..2, legs 2 | life 3, air
ash gull
lantern heron: glow 1, leg 1.4
six-wing storm bird: wings 6, span 2.8, weight 0.2
```

- **Header:** group name, formula, ranges or values for the full group, needs. Use the same name and formula
  as an old group to add items to it.
- **Item:** a name, then the inputs that this name must have. The other inputs come from the hash, so a
  set value is needed when the name promises something ("long-neck", "red", "ringed", "giant").
- **Animals** can also set the inputs of `COAT` (skin, fur, colours, glow). Hues go from 0 to 1: red 0.08, orange
  0.15, yellow 0.28, green 0.4, blue 0.7, violet 0.82, pink 0.98.
- **Codes:** some inputs choose a form. Write its name, not its number: `hand bell: kind bell, material metal`.
  `show ARTEFACT` lists the names. If you do not set a code, the hash picks one.
- **Name words** count only in the first part of a name, before "with", "of", "in" and so on. The values that you set win.
- **weight** says how common the item is in its level: 1 is normal, 0.1 is rare. Range 0 to 10.
- **Needs**, with commas between them (all must be true) or `or`:
  `life 0`..`life 5`, `tech 0`..`tech 5`, and the words in `NEEDS` in `devtools/data_tools.py`.

**A good item** is a thing that you would stop to look at, and that looks different from its neighbours.
A name is short (1 to 9 words is good, 14 is the limit), in small letters, and says what the thing looks like or does. All things are
fictional or general, with no names of real people, brands or places.

**Not good:** the same thing in ten colours, a list made by joining two word lists, a number in a name.

**To change items:**

```
@L21
ash gull: crest 0.4              sets this input, the others stay
old name => new name             gives a new name (and so a new look)
bad item =>                      removes it
```

## Formulas

The form that `show` prints: `### NAME`, one line about it, a block of math between ``` lines, `Inputs:` (12 or more, each
`name low..high unit`, with `;` between them), `Family:` (one of the seven in `FORMULAS.md`),
`Codes form: 0 disc, 1 boat, 2 ball` for each input that chooses a form, `Called: lake, pond` if such a place has a proper
name (words from `_Concepts.json`; `any` for towns), `Type: animal; wing, bird` if its types have a local name (class, words
for the thing, and maybe `; fog, mist`: only items with one of these words), and `Usual:` if there is a usual body plan.

## Languages

A draft has sections. `@places`, `@given`, `@surnames` and `@ends` are lists with commas.

```
@name French
@family Romance
@weight 1                         its share inside its family; `_Zones.json` has the odds of the families
@vowels y                         letters that are vowels here, other than a e i o u (leave out if none)
@swaps ch=ч; ya=я                 only for a language with another alphabet: letters a zone may show
@grammar Word order, articles, plural, adjectives, questions, in 3 to 8 short sentences.
@words
mountain = mont / montagne ; river = rivière / fleuve        every concept; the best form first
@bound
river = rive ; mountain = mont    the form used inside a compound name, if it is different
@places Orléans, Vaucouleurs, ...
@given Amélie, Bastien, ...
@surnames Lefèvre, Moreau, ...
@ends ville, mont, ette, ...      25 or more common endings of place names, plain letters, 2 to 9 long
@patterns
6 {terrain} {colour} = 0          weight, how place names are built from words, = what says what the thing is
3 Saint-{given} = town
2 Mont-{colour} = mountain hill
4 {quality} {name}
@types
5 {thing}-{look}                  names for a type of animal, plant or weather. {thing}: bird, storm
5 {thing} de {of}                 {look}: red, quiet. {of}: night, river. Want both kinds
@phrases
hello = Bonjour
my_name_is = Je m'appelle {name}
```

- Write all in Latin letters, with the accents of the language, or in a usual transcription.
- **Slots** in patterns: a group of `_Concepts.json` ({terrain}, {water}, {colour}, {quality}, ...), one
  concept ({river}), or {name}, {given}, {surname}. `~` takes the bound form: `{colour~}{terrain~}`.
- **After `=`:** a number is the slot that says what the thing is (0 is the first slot). Words say that the fixed text
  means this. Leave it out if the name says nothing about the thing: then it fits all.
- `genders` in a language file (edit the JSON): `f` and `n` have the feminine and neuter nouns (`ends`, `words`, and `not` for
  exceptions) and the changes of adjectives (`adj`: `["o", "a"]`, `adj_words`). Leave it out if adjectives do not change.
- `types` in `_Concepts.json` has the words for `{look}` and `{of}` that are safe for any animal, plant or weather.
- `@places` teaches the program how names sound. Use real places of all sizes, small ones above all. The
  program makes new names from their pieces. It does not copy them.
