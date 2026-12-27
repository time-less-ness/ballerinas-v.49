#!/usr/bin/env python3
"""Read, write, check and add to the data files.

    python3 devtools/data_tools.py check [--lod N] [--language NAME]     check the data; exit code 1 on an error
    python3 devtools/data_tools.py add-items N DRAFT.txt                 add a draft of items to LOD N
    python3 devtools/data_tools.py change-items DRAFT.txt                set more inputs of items, rename or remove them
    python3 devtools/data_tools.py todo FORMULA ...                     items with a code input that is not set yet
    python3 devtools/data_tools.py add-formulas N DRAFT.txt              add new formulas to LOD N
    python3 devtools/data_tools.py add-language DRAFT.txt                make or replace one language
    python3 devtools/data_tools.py unique-ends                     choose the unique endings again: after a new language. Renames L1 and L2 things
    python3 devtools/data_tools.py show NAME                             print a formula (FLYER) or a level (L21)

data/README.md tells the formats. A draft with an error changes nothing.
"""
import fcntl
import json
import re
import sys
import unicodedata
from collections import Counter
from functools import lru_cache
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"
ITEMS, FORMULAS, LANGUAGES = DATA / "ObjectCatalogue", DATA / "ObjectFormulas", DATA / "LanguageModule"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def pretty(x, depth=0, flat=100):
    """JSON with short things on one line, so that a change is a small diff"""
    line = json.dumps(x, ensure_ascii=False)
    if not isinstance(x, (dict, list)) or not x or (depth > 0 and len(line) <= flat):
        return line
    pad = " " * (depth + 1)
    if isinstance(x, dict):
        body = [f"{pad}{json.dumps(k, ensure_ascii=False)}: {pretty(v, depth + 1)}" for k, v in x.items()]
        return "{\n" + ",\n".join(body) + "\n" + " " * depth + "}"
    if all(isinstance(v, str) for v in x):              # long word lists: fill the lines
        rows, row = [], ""
        for v in x:
            v = json.dumps(v, ensure_ascii=False)
            if row and len(row) + len(v) > 110:
                rows.append(row)
                row = ""
            row += (", " if row else "") + v
        return "[\n" + ",\n".join(pad + r for r in rows + [row]) + "\n" + " " * depth + "]"
    return "[\n" + ",\n".join(pad + pretty(v, depth + 1) for v in x) + "\n" + " " * depth + "]"


def write(path, data):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(pretty(data) + "\n", encoding="utf-8")
    tmp.replace(path)


# ---------------------------------------------------------------- items and formulas

@lru_cache(None)
def formula_files():
    """{file name: {formula: {about, family, math, inputs, usual}}}"""
    return {p.stem: read(p)["formulas"] for p in sorted(FORMULAS.glob("*.json"))}


def all_formulas():
    return {n: f for fs in formula_files().values() for n, f in fs.items()}


@lru_cache(None)
def level(n):
    return read(ITEMS / f"LOD-L{n}.json")


def range_error(formula, name, value):
    """value: a number, or [low, high]. Returns a text if it does not fit the formula."""
    if name == "weight":
        return None if isinstance(value, (int, float)) and 0 < value <= 10 else f"weight {value} is not in 0..10"
    inputs = formula["inputs"]
    if name not in inputs and formula.get("family") == "Animals":       # the skin of an animal is COAT
        inputs = all_formulas()["COAT"]["inputs"]
    if name not in inputs:
        return f"no input {name}"
    lo, hi, unit = inputs[name]
    vs = value if isinstance(value, list) else [value]
    if len(vs) > 2 or not all(isinstance(v, (int, float)) and lo <= v <= hi for v in vs) or vs != sorted(vs):
        return f"{name} {value} is not in {lo:g}..{hi:g}"
    if unit.split()[:1] == ["n"] and any(v != round(v) for v in vs):
        return f"{name} {value} must be a whole number"


def needs_errors(needs):
    known = NEEDS
    out = []
    for part in filter(None, (p.strip() for p in needs.split(","))):
        for w in re.split(r"\s+or\s+", part):
            w = re.sub(r"^(no|not) ", "", w)
            if w not in known and not re.fullmatch(r"(life|tech) [0-5]", w):
                out.append(f"unknown need {w!r}")
    return out


NEEDS = set("""arm core halo ground air sea shore river lake cold mild hot dry wet ruin hearth
thick air|thin air|no air|forest|plain|mountain|desert|cave|city|ice|volcanic|soil|snow|night|day|wind|storm|rain
gas giant|star|young star|old star|double star|disc|nebula|cluster|planet|moon|ring|belt|deep space|in water|deep water
fresh water|salt water|hot spring|swamp|cliff|road|building|ship|station|animal|plant|tree|flower|wood|rock|metal|dead thing
strong light|low light|high gravity|low gravity|radiation|magnetic field|methane|ammonia|acid|salt|sand|mud|coast|island|tide
spring|summer|autumn|winter|life|old|young|high|low|underground|factory|field|farm|grass|reef|glacier|crater""".replace("\n", "|").split("|"))
NEEDS |= set("arm core halo ground air sea shore river lake cold mild hot dry wet ruin hearth".split())


def check_level(n, bad):
    d, forms = level(n), all_formulas()
    names = Counter(i for g in d["groups"] for i in g["items"])
    bad += [f"L{n}: item twice: {i}" for i, c in names.items() if c > 1]
    groups = Counter((g["name"], g["formula"]) for g in d["groups"])
    bad += [f"L{n}: group twice: {g}" for g, c in groups.items() if c > 1]
    for g in d["groups"]:
        f = forms.get(g["formula"])
        if f is None:
            bad.append(f"L{n} {g['name']}: no formula {g['formula']}")
            continue
        for k, v in g.get("set", {}).items():
            if e := range_error(f, k, v):
                bad.append(f"L{n} {g['name']} ({g['formula']}): {e}")
        for i, sets in g["items"].items():
            if len(i.split()) > 14:
                bad.append(f"L{n}: more than 14 words: {i!r}")
            if i != i.strip() or not re.fullmatch(r"[^\W\d_][^:;|*#{}\"]{1,59}", i):
                bad.append(f"L{n}: bad item name {i!r}")
            for k, v in sets.items():
                if (e := range_error(f, k, v)) or isinstance(v, list):
                    bad.append(f"L{n} {i} ({g['formula']}): {e or 'an item takes one number, not a range'}")
    return sum(names.values())


def number(text):
    v = float(text)
    return int(v) if v == round(v) and abs(v) < 1e9 else v


def code_number(formula, name, word):
    """'kind bell' -> 2, from the code list of the formula"""
    words = (formula or {}).get("codes", {}).get(name, [])
    return words.index(word) if word in words else None


def parse_sets(text, where, bad, formula=None):
    out = {}
    for part in filter(None, (p.strip() for p in text.split(","))):
        m = re.fullmatch(r"(\w+) (-?\d*\.?\d+(?:e[+-]?\d+)?)(?:\.\.(-?\d*\.?\d+(?:e[+-]?\d+)?))?", part)
        name, _, word = part.partition(" ")
        if (code := code_number(formula, name, word)) is not None:
            out[name] = code
            continue
        if not m:
            bad.append(f"{where}: cannot read {part!r}; write 'input 0.5' or 'input 0.2..0.6'")
            continue
        try:
            a, b = (number(v) if v else None for v in (m[2], m[3]))
        except ValueError:
            bad.append(f"{where}: bad number in {part!r}")
            continue
        out[m[1]] = a if b is None else [a, b]
    return out


def add_items(n, draft):
    """# Group | FORMULA | sets | needs        then one item on each line:  name: input value, input value"""
    bad, d, group = [], level(n), None
    by_name = {(g["name"], g["formula"]): g for g in d["groups"]}
    have = {i for g in d["groups"] for i in g["items"]}
    added = 0
    for no, line in enumerate(Path(draft).read_text(encoding="utf-8").splitlines(), 1):
        line, where = line.strip(), f"line {no}"
        if not line:
            continue
        if line.startswith("#"):
            name, formula, sets, needs = ([c.strip() for c in line[1:].split("|")] + [""] * 4)[:4]
            sets = parse_sets(sets, where, bad, all_formulas().get(formula))
            bad += [f"{where}: {e}" for e in needs_errors(needs)]
            group = by_name.get((name, formula))
            if group is None:
                group = by_name[name, formula] = {"name": name, "formula": formula, "items": {}}
                if needs:
                    group["needs"] = needs
                d["groups"].append(group)
            elif needs and needs != group.get("needs"):
                bad.append(f"{where}: the group {name!r} is there already, with the needs {group.get('needs', '')!r}")
            if sets:
                group["set"] = {**group.get("set", {}), **sets}
            continue
        if group is None:
            bad.append(f"{where}: an item before the first group")
            continue
        name, _, sets = line.partition(":")
        name = name.strip()
        if name in have:
            bad.append(f"{where}: {name!r} is at L{n} already")
            continue
        have.add(name)
        group["items"][name] = parse_sets(sets, where, bad, all_formulas().get(group["formula"]))
        added += 1
    for g in d["groups"]:           # fixed key order
        items = g.pop("items")
        g["items"] = items
    total = check_level(n, bad)
    if bad:
        return bad
    write(ITEMS / f"LOD-L{n}.json", d)
    print(f"L{n}: {added} items added, {total} now, in {len(d['groups'])} groups")
    return []


def todo(names):
    """The items that could need a code, in the form of a draft for change-items"""
    for name in names:
        f = all_formulas()[name]
        print(f"# {name}. " + " ".join(f"{i}: {', '.join(w)}." for i, w in f.get("codes", {}).items()))
        for n in range(28):
            rows = []
            for g in level(n)["groups"]:
                for i, s in g["items"].items() if g["formula"] == name else ():
                    if any(c not in s and c not in g.get("set", {}) for c in f.get("codes", {})):
                        rows.append((g["name"], i, ", ".join(f"{c} {f['codes'][c][s[c]]}" for c in f["codes"] if c in s)))
            if rows:
                print(f"@L{n}")
            for k, (g, i, have) in enumerate(rows):
                if not k or rows[k - 1][0] != g:
                    print(f"# {g}")
                print(i + (f": {have}" if have else ""))


def change_items(draft):
    """@L21 starts a level. Then:  name: input value, ...   sets these inputs (the others stay);
    name => new name;   name => (nothing) removes. All or nothing for each level."""
    bad, parts, n = [], {}, None
    for no, line in enumerate(Path(draft).read_text(encoding="utf-8").splitlines(), 1):
        if m := re.fullmatch(r"@L(\d+)", line.strip()):
            n = int(m[1])
        elif line.strip() and not line.startswith("#"):
            if n is None:
                return ["the draft must start with a level, such as @L21"]
            parts.setdefault(n, []).append((no, line.strip()))
    for n, lines in parts.items():
        bad += change_level(n, lines)
    return bad


def change_level(n, lines):
    bad, d, done = [], level(n), 0
    at = {i: g for g in d["groups"] for i in g["items"]}
    for no, line in lines:
        where = f"line {no}"
        old, arrow, new = (x.strip() for x in line.partition("=>"))
        name, _, sets = (x.strip() for x in line.partition(":")) if not arrow else (old, "", "")
        if name not in at:
            bad.append(f"{where}: no item {name!r} at L{n}")
            continue
        g = at[name]
        if arrow:
            if new in at:
                bad.append(f"{where}: {new!r} is at L{n} already")
                continue
            g["items"] = {(new if k == old else k): v for k, v in g["items"].items() if k != old or new}
            at.pop(old)
            if new:
                at[new] = g
        else:
            g["items"][name].update(parse_sets(sets, where, bad, all_formulas().get(g["formula"])))
        done += 1
    total = check_level(n, bad)
    if bad:
        return bad
    write(ITEMS / f"LOD-L{n}.json", d)
    print(f"L{n}: {done} changes, {total} items")
    return []


def parse_formulas(text, bad):
    """The form of `show`: ### NAME, a line about it, a ``` block, Inputs: ..., Usual: ..."""
    out = {}
    for part in re.split(r"^### `?", text, flags=re.M)[1:]:
        name = re.match(r"\w+", part)[0]
        body = part.split("\n", 1)[1]
        m = re.search(r"```\n(.*?)\n```", body, re.S)
        ins = re.search(r"^Inputs[^:\n]*:(.*)$", body, re.M)
        usual = re.search(r"^Usual: (.*)$", body, re.M)
        if not ins:
            bad.append(f"{name}: no line 'Inputs: ...'")
            continue
        inputs = {}
        for p in ins[1].rstrip(". ").split(";"):
            q = re.match(r"\s*(\w+) ([-+\d.e]+?)\.\.([-+\d.e]+)(.*)", p)
            if not q:
                bad.append(f"{name}: cannot read the input {p!r}")
                continue
            if q[1] in inputs:
                bad.append(f"{name}: input twice: {q[1]}")
            inputs[q[1]] = [number(q[2]), number(q[3]), q[4].strip()]
        rest = body[m.end():] if m else body
        notes = [l for l in rest.splitlines() if l.strip() and not l.startswith(("Inputs", "Usual:", "Family:", "Called:", "Type:", "Codes ", "## ", "---"))]
        family = re.search(r"^Family: (.*)$", body, re.M)
        out[name] = {"about": " ".join(l.strip() for l in body[:m.start()].splitlines() if l.strip()) if m else "",
                     "math": m[1].splitlines() if m else [], "inputs": inputs}
        if family:
            out[name]["family"] = family[1].strip()
        for m in re.finditer(r"^Codes (\w+): (.*)$", body, re.M):
            out[name].setdefault("codes", {})[m[1]] = re.findall(r"\d+ ([\w-]+)", m[2])
        if called := re.search(r"^Called: (.*)$", body, re.M):
            out[name]["called"] = called[1].replace(",", " ").split()
        if type_ := re.search(r"^Type: (.*)$", body, re.M):
            out[name]["type"] = type_[1].strip()
        if notes:
            out[name]["notes"] = " ".join(notes)
        if usual:
            out[name]["usual"] = {k: number(v) for k, v in (p.split() for p in usual[1].rstrip(". ").split(";"))}
    return out


FAMILIES = {"Space", "Land", "Weather, liquid and light", "Plants and like", "Animals", "Works of thinking beings",
            "Small things"}


def check_types(bad):
    con, known = concepts()["types"], known_words()
    words = [w for t in con.values() if isinstance(t, dict) and "group" in t for w in t["look"] + t["of"]]
    bad += [f"_Concepts: types: unknown word {w!r}" for w in words + list(con["also"].values()) if w not in known]


def check_formulas(bad):
    check_types(bad)
    seen = Counter(n for fs in formula_files().values() for n in fs)
    bad += [f"formula twice: {n}" for n, c in seen.items() if c > 1]
    for name, f in all_formulas().items():
        if not f["math"] or len(f["inputs"]) < 12:
            bad.append(f"{name}: needs a math block and 12 inputs or more")
        for i, (lo, hi, unit) in f["inputs"].items():
            if lo >= hi or ("log" in unit and lo <= 0):
                bad.append(f"{name}.{i}: bad range {lo}..{hi} {unit}")
        if name not in {n for n in formula_files().get("_Shared", {})} and f.get("family") not in FAMILIES:
            bad.append(f"{name}: no family; write 'Family: ' and one of {', '.join(sorted(FAMILIES))}")
        for i, words in f.get("codes", {}).items():
            if i not in f["inputs"] or f["inputs"][i][:2] != [0, len(words) - 1]:
                bad.append(f"{name}.{i}: {len(words)} codes do not fit the range")
        bad += [f"{name}: called: unknown word {w!r}" for w in f.get("called", []) if w != "any" and w not in place_words()]
        if f.get("type", "herd") != "herd":
            kind, *rest = [p.replace(",", " ").split() for p in f["type"].split(";")]
            if len(kind) != 1 or kind[0] not in concepts()["types"] or not 1 <= len(rest) <= 2 or not rest[0]:
                bad.append(f"{name}: Type: want 'animal, plant, weather or space; words; only for items with these words'")
            else:
                bad += [f"{name}: Type: unknown word {w!r}" for w in rest[0] if w not in known_words()]
        for i, v in f.get("usual", {}).items():
            if e := range_error(f, i, v):
                bad.append(f"{name}: usual value: {e}")


def add_formulas(n, draft):
    bad = []
    new = parse_formulas(Path(draft).read_text(encoding="utf-8"), bad)
    path = FORMULAS / f"LOD-L{n}.json"
    d = read(path) if path.exists() else {"lod": n, "formulas": {}}
    bad += [f"{k}: this name is in use" for k in new if k in all_formulas()]
    d["formulas"].update(new)
    formula_files()[path.stem] = d["formulas"]
    check_formulas(bad)
    if not bad:
        write(path, d)
        print(f"L{n}: {len(new)} formulas added")
    return bad


# ---------------------------------------------------------------- languages

@lru_cache(None)
def concepts():
    """{group: [concept]}, and the phrases"""
    return read(LANGUAGES / "_Concepts.json")


def known_words():
    return {c for g in concepts()["groups"].values() for c in g}


def place_words():
    g = concepts()["groups"]
    return {*g["terrain"], *g["water"], *g["built"], "planet", "moon"}


def language_files():
    return [p for p in sorted(LANGUAGES.glob("*.json")) if not p.stem.startswith("_")]


def bare(s):
    """small letters with no accents: Órléans -> orleans"""
    s = unicodedata.normalize("NFD", s.lower())
    return "".join(c for c in s if not unicodedata.combining(c))


LISTS = {"places": 500, "given": 120, "surnames": 120, "ends": 25}
SLOT = re.compile(r"\{(\w+)(~?)\}")


def check_language(d, bad):
    name, con, known = d.get("name", "?"), concepts(), known_words()

    def say(t):
        bad.append(f"{name}: {t}")

    for k in ("name", "family", "weight", "grammar"):
        if not d.get(k):
            say(f"no @{k}")
    for part in ("words", "bound"):
        for k in d.get(part, {}).keys() - known:
            say(f"@{part}: unknown concept {k!r}")
    if gone := sorted(known - d.get("words", {}).keys()):
        say(f"@words: {len(gone)} concepts are missing: {', '.join(gone[:12])}")
    if gone := sorted(set(con["phrases"]) - d.get("phrases", {}).keys()):
        say(f"@phrases: missing: {', '.join(gone[:12])}")
    for k, n in LISTS.items():
        v = d.get(k, [])
        if len(v) < n:
            say(f"@{k}: {len(v)}, want {n} or more")
        if twice := [x for x, c in Counter(v).items() if c > 1]:
            say(f"@{k}: twice: {', '.join(twice[:12])}")
    if len(d.get("patterns", [])) < 8:
        say("@patterns: want 8 or more")
    for _, p, *what in d.get("patterns", []):
        slots = [s for s, _ in SLOT.findall(p)]
        if what and isinstance(what[0], int):
            if not 0 <= what[0] < len(slots) or slots[what[0]] not in place_words() | {"terrain", "water", "built"}:
                say(f"@patterns: {p!r}: slot {what[0]} is no place")
        elif what and (odd := set(what[0].split()) - place_words()):
            say(f"@patterns: {p!r}: unknown words {odd}")
        for s in slots:
            if s not in con["groups"] and s not in known and s not in ("name", "given", "surname"):
                say(f"@patterns: unknown slot {s!r} in {p!r}")
    slots = [{s for s, _ in SLOT.findall(p)} for _, p in d.get("types", [])]
    if any(s - {"thing", "look", "of"} or not s & {"look", "of"} for s in slots) or not {"look", "of"} <= set().union(*slots):
        say("@types: want patterns with {thing} and {look}, and with {thing} and {of}")
    for g, v in d.get("genders", {}).items():
        if g not in ("f", "n") or set(v) - {"ends", "not", "words", "adj", "adj_words"} or not v.get("ends", v.get("words")):
            say(f"genders: {g}: want f or n, with ends, not, words (nouns), adj (pairs) and adj_words")
    letters = "".join(d.get("places", []) + d.get("given", []) + d.get("surnames", []) + d.get("ends", []))
    if odd := sorted({c for c in bare(letters) if not ("a" <= c <= "z" or c in " '’ʻʼ-ıøæœßðþłđħŋəɓɗƙǀǁǂǃ.ħ")}):
        say(f"names must use Latin letters (accents are welcome), not {' '.join(odd[:20])}")
    for a, b in d.get("swaps", {}).items():
        if any(c in letters.lower() for c in b):
            say(f"@swaps: {b} is in the names already, so {a}={b} cannot be undone")
    vs = set("aeiou") | set(d.get("vowels", ""))
    for e in d.get("ends", []):
        if not 2 <= len(e) <= 9 or not all("a" <= c <= "z" or c == "'" for c in e):
            say(f"@ends: {e!r}: use 2 to 9 plain letters")
    if d.get("ends") and not (any(e[0] in vs for e in d["ends"]) and any(e[0] not in vs for e in d["ends"])):
        say("@ends: want endings that start with a vowel and endings that start with a consonant")


def add_language(draft):
    """Sections start with @name. See data/README.md."""
    bad, d, sect = [], {}, None
    for no, line in enumerate(Path(draft).read_text(encoding="utf-8").splitlines(), 1):
        line = unicodedata.normalize("NFC", line.strip())
        if not line:
            continue
        if line.startswith("@"):
            sect, _, rest = line[1:].partition(" ")
            if sect not in ("name", "family", "weight", "vowels", "grammar", "swaps", "words", "bound", "phrases",
                            "patterns", "types", *LISTS):
                bad.append(f"line {no}: unknown section @{sect}")
            line = rest.strip()
            if not line:
                continue
        if sect in LISTS:
            d.setdefault(sect, []).extend(x.strip() for x in line.split(",") if x.strip())
        elif sect in ("words", "bound", "phrases", "swaps"):
            for part in ([line] if sect == "phrases" else line.split(";")):
                k, eq, v = part.partition("=")
                k, v = k.strip(), v.strip()
                if not part.strip():
                    continue
                if not eq or not v:
                    bad.append(f"line {no}: want 'key = value', got {part!r}")
                elif k in d.setdefault(sect, {}):
                    bad.append(f"line {no}: {k!r} twice in @{sect}")
                else:
                    d[sect][k] = v if sect in ("phrases", "swaps") else [x.strip() for x in v.split("/")]
        elif sect in ("patterns", "types"):
            m = re.match(r"(\d+)\s+(.+?)(?:\s+=\s+(.+))?$", line)
            if m:
                what = [] if not m[3] else [int(m[3])] if m[3].isdigit() else [m[3]]
                d.setdefault(sect, []).append([int(m[1]), m[2], *what])
            else:
                bad.append(f"line {no}: want 'weight pattern', got {line!r}")
        elif sect == "weight":
            d["weight"] = float(line)
        elif sect:
            d[sect] = (d.get(sect, "") + " " + line).strip()
    check_language(d, bad)
    if bad:
        return bad
    path = LANGUAGES / f"{d['name'].replace(' ', '')}.json"
    write(path, d)
    print(f"{path.name}: {path.stat().st_size / 1000:.0f} kB, {len(d['words'])} concepts, {len(d['places'])} places")
    return []


LETTERS = {"ø": "o", "æ": "ae", "œ": "oe", "ß": "ss", "þ": "th", "ð": "d", "ł": "l", "đ": "d", "ħ": "h", "ŋ": "ng",
           "ə": "e", "ı": "i", "ɓ": "b", "ɗ": "d", "ƙ": "k", "’": "'", "ʻ": "'", "ʼ": "'"}


def flat(s):
    """Plain letters only. Two names are equal if they are equal in this form."""
    return "".join(LETTERS.get(c, c) for c in bare(s))


def choose_ends(want=12, least=3):
    """For each language, endings that close no other ending of any language. The best come first. An
    ending that would block many others is left out. If the list of a language is not enough, the common
    ends of its own places help."""
    lists, vowels = {}, {}
    for d in map(read, language_files()):
        real = Counter(flat(p.lower())[-n:] for p in d["places"] if " " not in p for n in (4, 5) if len(p) > n + 1)
        more = [e for e, c in real.most_common(60) if c > 1 and e.isalpha()]
        lists[d["name"]] = list(dict.fromkeys([e for e in d["ends"] if len(e) >= least] + more))
        vowels[d["name"]] = set("aeiou") | set(d.get("vowels", "").replace(" ", ""))
    every = {(g, e) for g, es in lists.items() for e in es}
    blocks = {e: sum(o.endswith(e) and g2 != g for g2, o in every) for g, e in every}
    for g, es in lists.items():
        es.sort(key=lambda e: blocks[e] > 2)            # keeps the order of the rest
    taken, out = [], {g: [] for g in sorted(lists)}
    for _ in range(want):
        for g in sorted(lists, key=lambda g: len(lists[g])):
            kinds = {e[0] in vowels[g] for e in out[g]}
            free = [e for e in lists[g] if not any(e.endswith(t) or t.endswith(e) for t in taken)]
            if len(out[g]) == 4 and len(kinds) == 1:    # each language needs both kinds
                free = [e for e in free if (e[0] in vowels[g]) not in kinds] or free
            if free:
                taken.append(free[0])
                out[g].append(free[0])
    write(LANGUAGES / "_UniqueEnds.json", {
        "about": "Endings that close no other ending of any language (data_tools.py unique-ends). They make L1 and L2 "
                 "names unique. A change here renames those things.", "ends": out})
    few = [g for g, es in out.items() if len(es) < 8 or len({e[0] in vowels[g] for e in es}) < 2]
    print(f"unique endings for {len(out)} languages; the fewest: {min(map(len, out.values()))}")
    return [f"{g}: want 8 unique endings or more, of both kinds" for g in few]


# ---------------------------------------------------------------- commands

def show(name):
    if re.fullmatch(r"L\d+", name):
        for g in level(int(name[1:]))["groups"]:
            print(f"\n{g['name']} | {g['formula']} | {g.get('preset', '')} {g.get('set', '')} | {g.get('needs', '')}\n  "
                  + ", ".join(g["items"]))
        return
    f = all_formulas()[name]
    print(f"### `{name}`\n{f['about']}\n```\n" + "\n".join(f["math"]) + "\n```\nInputs: "
          + "; ".join(f"{k} {lo:g}..{hi:g} {u}".strip() for k, (lo, hi, u) in f["inputs"].items()) + ".")
    print(f"Family: {f.get('family', 'shared')}")
    if "called" in f:
        print("Called: " + ", ".join(f["called"]))
    if "type" in f:
        print("Type: " + f["type"])
    for i, words in f.get("codes", {}).items():
        print(f"Codes {i}: " + ", ".join(f"{k} {w}" for k, w in enumerate(words)))
    if "notes" in f:
        print(f["notes"])
    if "usual" in f:
        print("\nUsual: " + "; ".join(f"{k} {v:g}" for k, v in f["usual"].items()) + ".")


def main(args):
    bad = []
    if args and args[0].startswith(("add", "change")):      # one writer at a time
        lock = open(DATA / ".lock", "w")
        fcntl.flock(lock, fcntl.LOCK_EX)
    if args[:1] == ["add-items"]:
        bad = add_items(int(args[1]), args[2])
    elif args[:1] == ["change-items"]:
        bad = change_items(args[1])
    elif args[:1] == ["todo"]:
        todo(args[1:])
    elif args[:1] == ["add-formulas"]:
        bad = add_formulas(int(args[1]), args[2])
    elif args[:1] == ["add-language"]:
        bad = add_language(args[1])
    elif args[:1] == ["unique-ends"]:
        bad = choose_ends()
    elif args[:1] == ["show"]:
        show(args[1])
    elif args[:1] == ["check"]:
        lods = [int(args[args.index("--lod") + 1])] if "--lod" in args else range(28)
        langs = [LANGUAGES / f"{args[args.index('--language') + 1]}.json"] if "--language" in args else language_files()
        if "--language" not in args:
            check_formulas(bad)
            counts = {n: check_level(n, bad) for n in lods}
            print("items:", " ".join(f"L{n}={c}" for n, c in counts.items()), "sum", sum(counts.values()))
        if "--lod" not in args:
            for p in langs:
                check_language(read(p), bad)
            print(f"languages: {len(langs)}")
        print("all checks passed" if not bad else "")
    else:
        print(__doc__)
    if bad:
        print(f"{len(bad)} errors:\n" + "\n".join(bad[:60]))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
