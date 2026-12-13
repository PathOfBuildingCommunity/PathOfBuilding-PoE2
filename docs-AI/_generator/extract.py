"""Parse PoB-PoE2 data files and emit JSON for doc generation."""
import json, re, sys, os, glob

ROOT = sys.argv[1]
OUT = sys.argv[2]
D = os.path.join(ROOT, "src", "Data")

def read(p):
    with open(p, encoding="utf-8", errors="replace") as f:
        return f.read()

def kv_table(s):
    """Parse 'A = 1, B = 2.5, C = "x"' into dict (flat only)."""
    out = {}
    for k, v in re.findall(r'(\w+)\s*=\s*("[^"]*"|[-\d.]+|true|false)', s):
        if v.startswith('"'):
            out[k] = v[1:-1]
        elif v in ("true", "false"):
            out[k] = v == "true"
        else:
            out[k] = float(v) if "." in v else int(v)
    return out

def grab(block, key):
    m = re.search(r'\n\t' + key + r' = \{(.*?)\},\n', block, re.S)
    return m.group(1) if m else None

def unlua(s):
    return s.encode().decode("unicode_escape") if "\\" in s else s

# ---------- bases ----------
bases = {}
for p in sorted(glob.glob(os.path.join(D, "Bases", "*.lua"))):
    cat = os.path.splitext(os.path.basename(p))[0]
    txt = read(p)
    items = []
    for m in re.finditer(r'itemBases\["([^"]+)"\] = \{(.*?)\n\}', txt, re.S):
        bid, body = m.group(1), "\n" + m.group(2) + "\n"
        it = {"id": bid}
        for k in ("name", "type", "subType"):
            mm = re.search(r'\n\t' + k + r' = "([^"]*)"', body)
            if mm: it[k] = mm.group(1)
        mm = re.search(r'\n\timplicit = "((?:[^"\\]|\\.)*)"', body)
        if mm: it["implicit"] = mm.group(1).replace("\\n", " / ").replace('\\"', '"')
        for k in ("quality", "socketLimit"):
            mm = re.search(r'\n\t' + k + r' = (\d+)', body)
            if mm: it[k] = int(mm.group(1))
        mm = re.search(r'\n\ttags = \{(.*?)\},', body)
        it["tags"] = re.findall(r'(\w+) = true', mm.group(1)) if mm else []
        for k in ("weapon", "armour", "flask", "charm", "req", "tincture"):
            mm = re.search(r'\n\t' + k + r' = \{(.*?)\},\n', body)
            if mm:
                it[k] = kv_table(mm.group(1))
                bm = re.search(r'buff = \{(.*?)\}', mm.group(1))
                if bm: it[k]["buff"] = re.findall(r'"([^"]*)"', bm.group(1))
        it["hidden"] = bool(re.search(r'\n\thidden = true', body))
        items.append(it)
    bases[cat] = items

# ---------- gems ----------
gtxt = read(os.path.join(D, "Gems.lua"))
gems = []
for m in re.finditer(r'\n\t\["([^"]+)"\] = \{(.*?)\n\t\},', gtxt, re.S):
    body = m.group(2)
    g = {"id": m.group(1)}
    for k in ("name", "gemType", "tagString", "weaponRequirements", "gemFamily", "grantedEffectId"):
        mm = re.search(r'\n\t\t' + k + r' = "([^"]*)"', body)
        if mm: g[k] = mm.group(1)
    for k in ("reqStr", "reqDex", "reqInt", "Tier", "naturalMaxLevel"):
        mm = re.search(r'\n\t\t' + k + r' = (\d+)', body)
        if mm: g[k] = int(mm.group(1))
    tm = re.search(r'tags = \{(.*?)\}', body, re.S)
    g["tags"] = re.findall(r'(\w+) = true', tm.group(1)) if tm else []
    gems.append(g)

# skills per file
skills = {}
for p in sorted(glob.glob(os.path.join(D, "Skills", "*.lua"))):
    n = os.path.splitext(os.path.basename(p))[0]
    t = read(p)
    skills[n] = len(re.findall(r'^skills\["', t, re.M))

# ---------- mods ----------
def parse_mods(path):
    out = {}
    for line in read(path).splitlines():
        m = re.match(r'\t\["([^"]+)"\] = \{ (.*) \},?$', line)
        if not m: continue
        key, body = m.groups()
        d = {}
        for k in ("type", "affix", "group"):
            mm = re.search(r'\b' + k + r' = "([^"]*)"', body)
            if mm: d[k] = mm.group(1)
        mm = re.search(r'\blevel = (\d+)', body)
        d["level"] = int(mm.group(1)) if mm else 0
        # text lines: quoted strings that appear before statOrder, excluding the key=value strings
        head = body.split("statOrder")[0]
        head = re.sub(r'\b\w+ = "[^"]*"', "", head)
        d["text"] = re.findall(r'"((?:[^"\\]|\\.)*)"', head)
        wk = re.search(r'weightKey = \{(.*?)\}', body)
        wv = re.search(r'weightVal = \{(.*?)\}', body)
        d["wk"] = re.findall(r'"([^"]*)"', wk.group(1)) if wk else []
        d["wv"] = [int(x) for x in re.findall(r'-?\d+', wv.group(1))] if wv else []
        mt = re.search(r'modTags = \{(.*?)\}', body)
        d["modTags"] = re.findall(r'"([^"]*)"', mt.group(1)) if mt else []
        out[key] = d
    return out

mods = {name: parse_mods(os.path.join(D, f"Mod{name}.lua")) for name in
        ("Item", "Corrupted", "Jewel", "Flask", "Charm", "Veiled", "AssassinCoin", "ItemExclusive")}
mod_counts = {k: len(v) for k, v in mods.items()}

# runes / soul cores
rtxt = read(os.path.join(D, "ModRunes.lua"))
runes = []
for m in re.finditer(r'\n\t\["([^"]+)"\] = \{(.*?)\n\t\},', rtxt, re.S):
    name, body = m.groups()
    slots = []
    for sm in re.finditer(r'\n\t\t\["([^"]+)"\] = \{(.*?)\n\t\t\},', body, re.S):
        slot, sb = sm.groups()
        typ = re.search(r'type = "([^"]*)"', sb)
        lvl = re.search(r'levelReq = (\d+)', sb)
        sb2 = re.sub(r'\b\w+ = "[^"]*"', "", sb.split("statOrder")[0])
        slots.append({"slot": slot, "type": typ.group(1) if typ else "",
                      "level": int(lvl.group(1)) if lvl else None,
                      "text": re.findall(r'"((?:[^"\\]|\\.)*)"', sb2)})
    runes.append({"name": name, "slots": slots})

# ---------- uniques ----------
uniques = {}
for p in sorted(glob.glob(os.path.join(D, "Uniques", "*.lua"))):
    cat = os.path.splitext(os.path.basename(p))[0]
    t = read(p)
    lst = []
    for b in re.findall(r'\[\[(.*?)\]\]', t, re.S):
        lines = [l.strip() for l in b.strip().splitlines() if l.strip()]
        if len(lines) >= 2:
            src = next((l[8:] for l in lines if l.startswith("Source: ")), "")
            src = re.sub(r'\w+\{([^}]*)\}', r'\1', src)
            lg = next((l[8:] for l in lines if l.startswith("League: ")), "")
            lst.append({"name": lines[0], "base": lines[1], "source": src, "league": lg})
    uniques[cat] = lst

# ---------- tree ----------
tree = {}
tp = os.path.join(ROOT, "src", "TreeData", "1_0", "tree.lua")
tt = read(tp)
cm = re.search(r'\n\tclasses=\{(.*?)\n\t\},', tt, re.S)
classes = []
if cm:
    for c in re.finditer(r'\n\t\t\[\d+\]=\{(.*?)\n\t\t\}', cm.group(1), re.S):
        cb = c.group(1)
        asc = re.findall(r'\n\t\t\t\t\tid="([^"]*)",\n\t\t\t\t\tinternalId="([^"]*)",\n\t\t\t\t\tname="([^"]*)"', cb)
        nm = re.findall(r'\n\t\t\tname="([^"]*)"', cb)
        attrs = {k: int(v) for k, v in re.findall(r'\n\t\t\tbase_(str|dex|int)=(\d+)', cb)}
        classes.append({"name": nm[0] if nm else "?", "ascendancies": [a[2] for a in asc], "attrs": attrs})
tree["classes"] = classes
tree["keystones"] = len(re.findall(r'isKeystone=true', tt))
tree["notables"] = len(re.findall(r'isNotable=true', tt))
tree["jewelSockets"] = len(re.findall(r'isJewelSocket=true', tt))
tree["nodes"] = len(re.findall(r'\n\t\t\[\d+\]=\{\n\t\t\tconnections=', tt)) or len(re.findall(r'\bskill=\d+', tt))
tree["keystoneNames"] = sorted(set(re.findall(r'isKeystone=true,[^{}]*?name="([^"]*)"', tt, re.S)))

json.dump({"bases": bases, "gems": gems, "skills": skills, "mods": mods, "modCounts": mod_counts,
           "runes": runes, "uniques": uniques, "tree": tree}, open(OUT, "w", encoding="utf-8"))
print("bases", {k: len(v) for k, v in bases.items()})
print("gems", len(gems), "skills", skills)
print("mods", mod_counts, "runes", len(runes))
print("uniques", sum(len(v) for v in uniques.values()))
print("tree", {k: v for k, v in tree.items() if k != "keystoneNames"}, len(tree["keystoneNames"]))
wr = sorted({w for g in gems for w in g.get("weaponRequirements", "").split(", ") if w})
print("weaponReqs", wr)
print("types", sorted({b.get("type") for v in bases.values() for b in v}))
