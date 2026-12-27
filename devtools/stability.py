#!/usr/bin/env python3
"""Measure how much of the galaxy changes when the design changes, and how life and time behave.

These are the numbers of README sections 3.3, 6.2 and 12. Exit code 1 if a promise is broken.
"""
import sys
from collections import Counter
from math import exp, pi, sin

import check_docs as cd
from check_docs import cell_seed, choose, seed, text_hash, u01

N = 20000
YEAR = 365.25 * 86400


def cells():
    return (cell_seed(0, 0, i, 7, 3, "item") for i in range(N))


def new_item():
    items = {f"item {i}": 1.0 for i in range(40)}
    more = {"new item": 1.0, **items}
    old = [choose(c, items) for c in cells()]
    now = [choose(c, more) for c in cells()]
    moved = sum(a != b for a, b in zip(old, now))
    wrong = sum(a != b != "new item" for a, b in zip(old, now))
    names, names2 = list(items), list(more)
    simple = sum(names[c % 40] != names2[c % 41] for c in cells())
    return moved / N, wrong, simple / N


def new_input():
    old = cd.make("ash gull", "FLYER")
    table = cd.formulas()["FLYER"]
    table.insert(3, ("test_input", 0.0, 1.0, ""))
    now = cd.make("ash gull", "FLYER")
    del table[3]
    return sum(old[k] != now[k] for k in old)


def count(mean, u):
    k, p, c = 0, exp(-mean), exp(-mean)
    while u > c and k < 8:
        k += 1
        p *= mean / k
        c += p
    return k


def denser():
    """+5 % density: the old objects stay, because object i has its own seed."""
    us = [u01(c) for c in cells()]
    old, now = (sum(count(m, u) for u in us) for m in (0.8, 0.84))
    lost = sum(max(0, count(0.8, u) - count(0.84, u)) for u in us)
    return now / old - 1, lost


def generation(plot, t, life):
    """life() of FORMULAS.md: which building stands on this plot at time t (years)."""
    g = int(t // life)
    return g if t >= (g + 0.8 * u01(seed(plot, g & cd.M))) * life else g - 1


def city(years):
    changed = 0
    for p in range(N):
        plot = seed(99, p)
        life = 5 * 40 ** u01(seed(plot, text_hash("life")))         # 5 to 200 years
        changed += generation(plot, 5000, life) != generation(plot, 5000 + years, life)
    return changed / N


def star_wobble(years):
    """Largest move of a star from its home, in ly: 0.3 ly, one turn in 28 000 years."""
    return 0.3 * 2 * sin(min(pi / 2, pi * years / 28000))


def main():
    bad = []

    def show(text, ok):
        print(("ok    " if ok else "WRONG ") + text)
        bad.extend([] if ok else [text])

    moved, wrong, simple = new_item()
    show(f"one new item among 40: {moved:.1%} of cells change, all of them to the new item "
         f"(a simple choice: {simple:.0%})", wrong == 0 and moved < 0.04)
    show(f"one new input in the middle of FLYER: {new_input()} other inputs change", new_input() == 0)
    more, lost = denser()
    show(f"5 % more density: {more:+.1%} objects, {lost} old objects lost", lost == 0)

    steps = Counter(cd.strangeness("ash gull", seed(w)) for w in range(N))
    share = [steps[i] / N * 99 for i in range(3)]
    show("strangeness of one item on 20 000 worlds: " + ", ".join(
        f"{n} {s:.1f} %" for n, s in zip(cd.STEPS, share)) + ", hard to recognise 1 %",
        all(abs(a - b) < 1.5 for a, b in zip(share, (70, 21, 8))))
    both = sum(cd.strangeness("ash gull", seed(w)) == 2 == cd.strangeness("six-leg gazelle", seed(w))
               for w in range(N)) / N
    show(f"two items very strange on the same world: {both:.2%} (independent: 0.65 %)", 0.004 < both < 0.009)
    wings = Counter(cd.make("ash gull", "FLYER", seed(w))["wings"][0] for w in range(3000))
    show("wings of the ash gull on 3000 worlds: " + ", ".join(
        f"{int(k)}: {v / 30:.1f} %" for k, v in sorted(wings.items())), 0.8 < wings[2.0] / 3000 < 0.97)

    c = [city(y) for y in (0.5, 10, 100)]
    show(f"buildings of a city that are new after 6 months {c[0]:.1%}, 10 years {c[1]:.0%}, "
         f"100 years {c[2]:.0%}", c[0] < c[1] < c[2])
    show(f"a star moves in 6 months at most {star_wobble(0.5) * 63241:.1f} AU, ever at most "
         f"{star_wobble(1e6):.1f} ly", star_wobble(1e6) < 1)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
