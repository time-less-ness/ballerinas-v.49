#!/usr/bin/env python3
"""Go from the galaxy to a planet with the real seeds. It prints the numbers of README section 15.

A small model of README sections 3 to 6, for one galaxy cell region. It is not the explorer.
"""
from math import atan2, exp, hypot, log, pi, sin, sqrt, tan

from check_docs import STEPS, cell_seed, fixed_items, formulas, make, seed, strangeness, text_hash, u01

# Ballerinas itself is tuned by hand: data/fixed.json holds its inputs.
G = {k: v[0] for k, v in make("Ballerinas", "GALAXY", fixed=fixed_items()["Ballerinas-v.49"]["inputs"]).items()}
LY = 105700 / 10000                    # one L4 cell in light years
HALF_YEAR = 182.5
FREE = text_hash("free")
PLANET = {n: (lo, hi, unit.endswith("log")) for n, lo, hi, unit in formulas()["PLANET"]}


def stars(x, y, z):
    """Star density in the disc at a point in ly from the centre (no units)."""
    r = hypot(x, y) + 1e-6
    disc = exp(-r / G["disc_length"]) / (0.5 * (exp(z / G["disc_height"]) + exp(-z / G["disc_height"]))) ** 2
    arm = 0.0
    for m in range(int(G["arms"])):
        a = atan2(y, x) - log(r / G["arm_start"]) / tan(G["pitch"] * pi / 180) - 2 * pi * m / G["arms"]
        a = (a + pi) % (2 * pi) - pi
        arm += exp(-((a * r / G["arm_width"]) ** 2))
    bulge = (1 + (x * x + y * y + z * z) / G["bulge_radius"] ** 2) ** -2.5
    return disc * (G["between_arms"] + G["arm_gain"] * arm) + G["bulge_gain"] * bulge


def norm():
    """Mean of stars() in the disc, so that a mean disc cell holds 0.8 stars of this band."""
    s = n = 0
    for i in range(20000):
        x, y, z = (100000 * u01(seed(7, i, k)) - 50000 for k in range(3))
        z *= 0.01
        if hypot(x, y) < 50000:
            s, n = s + stars(x, y, z), n + 1
    return s / n


def poisson(mean, u):
    k, p = 0, exp(-mean)
    c = p
    while u > c and k < 8:
        k += 1
        p *= mean / k
        c += p
    return k


def star(sys_seed):
    """Mass from a power law (0.8 to 8 Suns in this band); brightness and heat from STAR."""
    q, u = 2.3, u01(seed(sys_seed, text_hash("mass")))
    lo, hi = 0.8 ** (1 - q), 8 ** (1 - q)
    mass = (lo + u * (hi - lo)) ** (1 / (1 - q))
    bright = mass ** 3.5
    return mass, bright, 5772 * (bright / mass**1.6) ** 0.25


def planets(sys_seed, mass, bright):
    v = {k: x[0] for k, x in make("", "SYSTEM", 0, sys_seed).items()}
    out = []
    for i in range(round(v["bodies"])):
        a = v["first"] * v["ratio"] ** (i + v["jitter"] * (u01(seed(sys_seed, i, text_hash("jitter"))) - 0.5))
        heat = 278 * bright**0.25 / sqrt(a) * 0.7**0.25
        kind = 235 < heat < 290 and u01(seed(sys_seed, i, text_hash("kind"))) < v["kindness"]
        out.append((a, 365.25 * sqrt(a**3 / mass), heat, a > 2.7 * sqrt(bright), kind))
    return out


def ss(a, b, x):
    x = min(1.0, max(0.0, (x - a) / (b - a)))
    return x * x * (3 - 2 * x)


def planet(sys_seed, i, sun_heat):
    """A kind planet: try seeds until one can live (FORMULAS.md, PLANET)."""
    for n in range(256):
        s = seed(sys_seed, i, text_hash("try"), n)

        def val(name):                  # one input, as make() gives it for a context formula
            lo, hi, log_scale = PLANET[name]
            t = u01(seed(s, text_hash(name), FREE))
            return lo * (hi / lo) ** t if log_scale else lo + (hi - lo) * t

        heat = sun_heat * (1 + 0.75 * val("greenhouse")) ** 0.25        # cheap tests first
        if not 274 < heat < 312:
            continue
        gravity = val("radius") * val("density")
        air = val("air_mass") * gravity
        holds_air = 11.2 * sqrt(gravity * val("radius")) > 6 * 0.5      # km/s, nitrogen
        life = 5 * val("life_seed") * ss(0, 0.2, val("liquid_cover")) * ss(1e8, 2e9, val("age"))
        if holds_air and 0.3 < air < 3 and life >= 3:
            return n, s, {k: x[0] for k, x in make("", "PLANET", 0, s).items()}, gravity, heat, air, life
    return None


def main():
    k, tested, found, kinds, best = 0.8 / norm(), 0, 0, 0, None
    for x in range(5210, 5230):
        for y in range(6885, 6905):
            for z in range(4998, 5003):
                tested += 1
                cell = (x, y, z)
                here = k * stars(*((c - 4999.5) * LY for c in cell))
                for n in range(poisson(here, u01(cell_seed(0, 17, *cell, "count")))):
                    found += 1
                    s = cell_seed(0, 17, *cell, "object", n)
                    m, b, t = star(s)
                    if not m < 1.3:
                        continue
                    for i, p in enumerate(planets(s, m, b)):
                        if p[4] and (life := planet(s, i, p[2])):
                            kinds += 1
                            best = best or (cell, n, s, m, b, t, i, here, life)
    cell, n, s, m, b, t, i, here, (tries, ps, p, g, heat, air, life) = best
    print(f"{tested} L4 cells, {found} stars, {kinds} living planets round Sun-like stars")
    print(f"star {'.'.join(map(str, cell))}#{n}  seed 0x{s:016x}  mean in this cell {here:.3f}")
    print(f"  mass {m:.2f}, brightness {b:.2f}, heat {t:.0f} K")
    for j, (a, year, h, icy, _) in enumerate(planets(s, m, b), 1):
        print(f"  b{j}  {a:6.2f} AU  {year:8.0f} days  {h:4.0f} K  {'beyond frost' if icy else 'rock'}"
              + ("   <--" if j == i + 1 else ""))
    world = seed(s, i, text_hash("planet"))         # the identity: it does not contain the try
    print(f"planet b{i + 1}  seed 0x{world:016x}  try {tries}")
    a, year, *_ = planets(s, m, b)[i]
    turn = 2 * pi * (HALF_YEAR / year % 1)
    print(f"  after half a year: {HALF_YEAR / year:.2f} orbits; it is {2 * a * abs(sin(turn / 2)) * 149.6:.0f}"
          " million km from its old place")
    print(f"  gravity {g:.2f} g, air {air:.2f} bar, mean {heat - 273.15:.0f} C, life {life:.1f}")
    show = ("radius", "density", "liquid_cover", "greenhouse", "tilt", "day", "ice_caps",
            "tech_seed", "rock_hue", "plate_count", "volcano", "oxygen")
    print("  PLANET ", ", ".join(f"{a} {p[a]:.3g}" for a in show))
    for item, f, show in (
            ("ash gull", "FLYER", ("span", "wings", "wing_long", "beat", "glide_ratio", "body", "beak",
                                   "webbed", "crest", "hover", "flock")),
            ("six-leg gazelle", "WALKER", ("length", "legs", "leg", "neck", "horns", "eyes", "tail", "speed"))):
        for name, where, me in (("this world, animal 1", world, 1), ("this world, animal 2", world, 2),
                                ("world 2", seed(2), 1), ("world 3", seed(3), 1), ("world 4", seed(4), 1)):
            v = make(item, f, where, me)
            print(f"  {item} | {name} | {STEPS[strangeness(item, where)]} |",
                  ", ".join(f"{a} {v[a][0]:.2f}" for a in show))


if __name__ == "__main__":
    main()
