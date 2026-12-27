#!/usr/bin/env python3
"""Check the catalogue and the formulas (data/) against each other and against the brief.

    python3 devtools/check_docs.py            check all; exit code 1 on an error
    python3 devtools/check_docs.py --seeds    print the seed test values of README section 3
    python3 devtools/check_docs.py --make ITEM FORMULA   print the inputs of one example object
"""
import re
import sys
from collections import Counter
from functools import lru_cache
from math import log

from data_tools import DATA, ITEMS, all_formulas, check_formulas, check_level, level, read

ROOT = DATA.parent
GALAXY = 830007985
M = (1 << 64) - 1


def mix(z):
    z = (z + 0x9E3779B97F4A7C15) & M
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
    return z ^ (z >> 31)


def seed(*words):
    h = 0
    for w in words:
        h = mix(h ^ (w & M))
    return h


@lru_cache(None)
def text_hash(s):
    return seed(*s.encode("utf-8"))


def u01(h):
    return (h >> 11) / 2**53


def cell_seed(frame, exponent, x, y, z, channel, *more):
    """The seed of a cell. The exponent (cell size = 10^exponent m) stays when LODs get new numbers."""
    return seed(GALAXY, frame, exponent, x, y, z, text_hash(channel), *more)


def choose(cell, items):
    """Weighted choice of an item from {name: weight}. Each item draws its own lot and the best lot
    wins. Thus a new item only takes the cells that it wins; the others do not notice it."""
    return min(items, key=lambda n: -log(1 - u01(seed(cell, text_hash(n)))) / items[n])


def reflect(t):
    t = abs(t) % 2.0
    return 2.0 - t if t > 1.0 else t


def catalogue():
    """[(lod, group, formula, [items])]"""
    return [(n, g["name"], g["formula"], list(g["items"])) for n in range(28) for g in level(n)["groups"]]


@lru_cache(None)
def item_sets():
    """{(item, formula): {input: value}}: the inputs that an item fixes for itself"""
    return {(i, g["formula"]): {k: float(v) for k, v in s.items() if k != "weight"}
            for n in range(28) for g in level(n)["groups"] for i, s in g["items"].items() if s}


@lru_cache(None)
def group_sets():
    """{(item, formula): {input: number or [low, high]}}: what the group of an item says"""
    return {(i, g["formula"]): g["set"] for n in range(28) for g in level(n)["groups"] if g.get("set") for i in g["items"]}


def head(item):
    """The part of a name that says what it is: 'seal with a glass ball' -> 'seal'"""
    return re.split(r" (?:with|of|in|on|at|that|like|from|for|by|under|over|after|before|made|to|and|who|which)\b|,",
                    item)[0]


@lru_cache(None)
def formulas():
    """{name: [(input, lo, hi, unit text)]}"""
    return {n: [(i, *r) for i, r in f["inputs"].items()] for n, f in all_formulas().items()}


def fixed_items():
    """{item: {"formula": name, "inputs": {input: value}}}: the inputs that are set by hand"""
    return read(DATA / "fixed.json")


def want(lod):
    return 300 if 16 <= lod <= 24 else 30


def check():
    bad, cat, forms = [], catalogue(), formulas()
    count = Counter()
    for lod, group, formula, items in cat:
        count[lod] += len(items)
        if formula not in forms:
            bad.append(f"L{lod} {group}: no formula {formula}")
    for lod in range(28):
        check_level(lod, bad)
        if count[lod] < want(lod):
            bad.append(f"L{lod}: {count[lod]} items, want {want(lod)}")
    used = {f for _, _, f, _ in cat}
    bad += [f"{g}: context formula {f} is missing" for f in CONTEXT - forms.keys() for g in ["docs"]]
    helper = {"PALETTE", "COAT"}
    bad += [f"formula not used: {f}" for f in forms if f not in used | helper]
    check_formulas(bad)
    for item, fix in fixed_items().items():
        r = {n: (lo, hi) for n, lo, hi, _ in forms.get(fix["formula"], [])}
        bad += [f"fixed.json: {item}.{n} {v} does not fit {fix['formula']}"
                for n, v in fix["inputs"].items() if n not in r or not r[n][0] <= v <= r[n][1]]
    inputs = {i[0] for ins in forms.values() for i in ins}
    bad += [f"name word {w!r}: no formula has the input {n}"
            for w, sets in name_words() for n in sets if n not in inputs]
    print("items per LOD:", " ".join(f"L{l}={count[l]}" for l in range(28)))
    n = [len(i) for i in forms.values()]
    if n:
        print(f"{sum(count.values())} items, {len(cat)} groups, {len(forms)} formulas, "
              f"{sum(n)} inputs ({min(n)} to {max(n)} per formula)")
    print("\n".join(bad) if bad else "all checks passed")
    return 1 if bad else 0


def print_seeds():
    for args in [(0, 21, 0, 0, 0, "count"), (0, 17, 5216, 6893, 5021, "count"),
                 (0, 17, 6893, 5216, 5021, "count"), (0, 17, 5216, 6893, 5021, "place")]:
        h = cell_seed(*args)
        print(args, f"0x{h:016x}", f"{u01(h):.12f}")


@lru_cache(None)
def usual_values():
    return {n: f.get("usual", {}) for n, f in all_formulas().items()}


@lru_cache(None)
def name_words():
    """[(word, {input: value})]"""
    return list(read(ITEMS / "_NameWords.json")["words"].items())


CONTEXT = {"PALETTE", "GALAXY", "ARM", "CLUSTER", "STAR", "SYSTEM", "PLANET", "CLIMATE"}
STEPS = ("Earth-like", "notable", "very strange")       # the last 1 % has groups of its own
FEATURE_ON = (0.35, 0.50, 0.80)


def strangeness(item, world):
    """0, 1 or 2, with 70 : 21 : 8. The same for all animals of this item on this world."""
    u = 99 * u01(seed(world, text_hash(item), text_hash("strangeness")))
    return 0 if u < 70 else 1 if u < 91 else 2


def make(item, formula, world=1, me=1, fixed=None, step=None):
    """The rules of README section 6. Returns {input: (value, unit)}."""
    usual, vals, h = usual_values().get(formula, {}), {}, text_hash(item)
    own = formula in CONTEXT        # these come before the item: the object seed sets all
    step = 0 if own else strangeness(item, world) if step is None else step
    words = {}
    for w, sets in name_words():
        if f" {w} " in f" {head(item).replace('-', ' ')} ":
            words.update(sets)
    r = {n: (lo, hi) for n, lo, hi, _ in formulas()[formula]}
    words = {n: v for n, v in words.items() if n in r and r[n][0] <= v <= r[n][1]}
    group = {n: v for n, v in group_sets().get((item, formula), {}).items() if n != "weight"}
    words = {**{n: float(v) for n, v in group.items() if not isinstance(v, list)}, **words}
    words.update(item_sets().get((item, formula), {}))
    words.update(fixed or {})

    def lot(name, use):             # one hash for each input name and use
        return u01(seed(me if own else seed(world, h), text_hash(name), text_hash(use)))

    free = sorted((n for n in usual if n not in words), key=lambda n: lot(n, "break"))
    if own:
        broken = {n for n in usual if lot(n, "break") > 0.85}
    elif step == 0:
        broken = set()
    elif step == 1:
        broken = set(free[:1 + (lot("", "break") > 0.5)])           # one or two things are odd
    else:
        broken = {n for n in usual if lot(n, "break") < 0.7}
    for name, lo, hi, unit in formulas()[formula]:
        if isinstance(group.get(name), list):
            lo, hi = group[name]
        k, count = text_hash(name), unit.split()[:1] == ["n"]
        t = reflect(u01(seed(h, k)) + 0.35 * (lot(name, "world") - 0.5)
                    + (0 if count else 0.10 * (u01(seed(me, k)) - 0.5)))
        if own or name in broken:
            t = lot(name, "free")
        val = lo * (hi / lo) ** t if unit.endswith("log") else lo + (hi - lo) * t
        if count:
            val = float(round(val))
            if name in broken and val == usual[name]:       # odd must not be normal by accident
                val = val + 1 if val < hi else val - 1
        if name in words:
            val = words[name]
        elif isinstance(group.get(name), list) and name in usual and not lo <= usual[name] <= hi:
            pass                                    # the group says that the usual value is not usual here
        elif name in usual:
            val = val if name in broken else usual[name]
        elif not own and lo == 0 and "hue" not in name and lot(name, "feature") > FEATURE_ON[step]:
            val = 0.0
        vals[name] = (val, unit)
    return vals


if __name__ == "__main__":
    if "--seeds" in sys.argv:
        print_seeds()
    elif "--reference" in sys.argv:         # for the test same_values_as_python in crates/core/src/form/mod.rs
        rows = (", ".join(f"{float(v[0]):.6f}" for v in make("zq", "FLYER", w).values()) for w in range(1, 81))
        print("[" + ",\n".join(f"&[{r}]" for r in rows) + "]")
    elif "--make" in sys.argv:
        item, formula = sys.argv[-2:]
        runs = [make(item, formula, *wm) for wm in ((1, 1), (1, 2), (2, 1))]
        print(f"strangeness: world 1 {STEPS[strangeness(item, 1)]}, world 2 {STEPS[strangeness(item, 2)]}")
        print(f"{item}: world 1 self 1 | world 1 self 2 | world 2 self 1")
        for k in runs[0]:
            print(f"  {k:12}", *(f"{r[k][0]:10.3g}" for r in runs), runs[0][k][1])
    else:
        sys.exit(check())
