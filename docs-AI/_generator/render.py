"""Generate data-driven markdown pages under docs-AI from data.json."""
import json, os, sys, collections, re

d = json.load(open(sys.argv[1], encoding="utf-8"))
OUT = sys.argv[2]
B, G, M, U = d["bases"], d["gems"], d["mods"], d["uniques"]

def esc(s):
    return str(s).replace("|", "\\|").replace("\n", " ")

def write(rel, text):
    p = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8", newline="\n") as f:
        f.write(text.rstrip() + "\n")

def table(headers, rows):
    if not rows:
        return "_None._\n"
    out = ["| " + " | ".join(headers) + " |", "|" + "|".join("---" for _ in headers) + "|"]
    out += ["| " + " | ".join(esc(c) for c in r) + " |" for r in rows]
    return "\n".join(out) + "\n"

def lvl(b): return b.get("req", {}).get("level", 1) or 1
def reqs(b):
    r = b.get("req", {})
    s = "/".join(f"{r[k]} {k.capitalize()}" for k in ("str", "dex", "int") if r.get(k))
    return s or "—"
def num(v):
    if v is None or v == "": return "—"
    if isinstance(v, float):
        return f"{v:g}"
    return str(v)

def nav(depth, extra=""):
    up = "../" * depth
    return f"[← Back to index]({up}README.md){extra}\n\n"

# ----------------------------------------------------------------- category metadata
WEAPONS = {
    "sword":    ("Swords", ["One Hand Sword", "Two Hand Sword", "Dual Swords"]),
    "dagger":   ("Daggers", ["Dagger", "Dual Daggers", "Dagger & Parrying Shield"]),
    "axe":      ("Axes", []),
    "mace":     ("Maces", ["One Hand Mace", "Two Hand Mace"]),
    "claw":     ("Claws", []),
    "flail":    ("Flails", []),
    "spear":    ("Spears", ["Spear"]),
    "staff":    ("Staves & Quarterstaves", ["Quarterstaff"]),
    "bow":      ("Bows", ["Bow"]),
    "crossbow": ("Crossbows", ["Crossbow"]),
    "wand":     ("Wands", []),
    "sceptre":  ("Sceptres", []),
    "talisman": ("Talismans", ["Talisman"]),
    "traptool": ("Trap Tools", []),
    "fishing":  ("Fishing Rods", []),
}
ARMOUR = {
    "body": ("Body Armours", []), "helmet": ("Helmets", []), "gloves": ("Gloves", []),
    "boots": ("Boots", []), "shield": ("Shields", ["Any Shield", "Armoured Shield", "Dagger & Parrying Shield"]),
    "focus": ("Foci", []), "quiver": ("Quivers", []),
}
JEWELLERY = {"amulet": ("Amulets", []), "ring": ("Rings", []), "belt": ("Belts", [])}
OTHER = {"flask": ("Flasks & Charms", []), "jewel": ("Jewels", []),
         "incursionlimb": ("Transcendent Limbs", []), "coin": ("Prospero's Coin", [])}

GROUP_DIR = {}
for k in WEAPONS: GROUP_DIR[k] = "equipment/weapons"
for k in ARMOUR: GROUP_DIR[k] = "equipment/armour"
for k in JEWELLERY: GROUP_DIR[k] = "equipment/jewellery"
for k in OTHER: GROUP_DIR[k] = "equipment/other"
TITLE = {**{k: v[0] for k, v in WEAPONS.items()}, **{k: v[0] for k, v in ARMOUR.items()},
         **{k: v[0] for k, v in JEWELLERY.items()}, **{k: v[0] for k, v in OTHER.items()}}
GEMREQ = {**{k: v[1] for k, v in WEAPONS.items()}, **{k: v[1] for k, v in ARMOUR.items()}}

WEAPON_TYPE_INFO = {  # mirrors data.weaponTypeInfo in src/Modules/Data.lua
    "Bow": ("No", "No", "Bow"), "Crossbow": ("No", "No", "Crossbow"), "Claw": ("Yes", "Yes", "Claw"),
    "Dagger": ("Yes", "Yes", "Dagger"), "Spear": ("Yes", "Yes", "Spear"), "Flail": ("Yes", "Yes", "Flail"),
    "Trap": ("No", "No", "Trap"), "Staff": ("No", "Yes", "Staff (displayed as \"Quarterstaff\")"),
    "Wand": ("Yes", "No", "Wand"), "One Hand Axe": ("Yes", "Yes", "Axe"), "One Hand Mace": ("Yes", "Yes", "Mace"),
    "One Hand Sword": ("Yes", "Yes", "Sword"), "Fishing Rod": ("No", "Yes", "Fishing"),
    "Two Hand Axe": ("No", "Yes", "Axe"), "Two Hand Mace": ("No", "Yes", "Mace"),
    "Two Hand Sword": ("No", "Yes", "Sword"), "Talisman": ("No", "Yes", "Talisman"),
}

NOTES = {
    "sword": "One- and two-handed swords share the `Sword` ModFlag, so \"increased Damage with Swords\" applies to both. `weaponTypeInfo` also has a `Thrusting One Hand Sword` entry (labelled One Hand Sword) that no current base uses. Most one-hand swords grant **Parry**.",
    "dagger": "Daggers are one-handed melee weapons with high base crit. Several skill gems require `Dual Daggers` or `Dagger & Parrying Shield`.",
    "axe": "One- and two-hand axes share the `Axe` ModFlag. No skill gem in `Gems.lua` lists axes as a specific weapon requirement — axe skills use the generic \"Any Martial Weapon\" style requirements.",
    "mace": "Maces have the largest set of weapon-restricted skill gems (Slams, Strikes). One and two-handed maces share the `Mace` ModFlag.",
    "claw": "Claws are one-handed melee weapons. No skill gem lists Claw as its specific requirement.",
    "flail": "Flails are one-handed melee weapons with their own `Flail` ModFlag.",
    "spear": "Spears are one-handed and count as melee, but many spear skills are thrown projectiles. Every spear base grants the **Spear Throw** skill.",
    "staff": "The `Staff` item type holds two sub-families: plain **Staves** (caster weapons with no `weapon` stats, most grant a spell) and **Quarterstaves** (`subType = \"Warstaff\"`, melee attack weapons). Because `Item:BuildModListForSlotNum` sets `weaponData.type = base.type`, quarterstaves are calculated as type `Staff` with the `Staff` ModFlag (shown with the label *Quarterstaff*); ModParser maps \"with Quarterstaves\" to `ModFlag.Staff`. The separate `Warstaff` entry in `weaponTypeInfo` and `ModFlag.Warstaff` are not reached by any base.",
    "bow": "Bows are two-handed ranged weapons (`melee = false`). They pair with quivers in the off-hand.",
    "crossbow": "Crossbows are two-handed ranged weapons. Crossbow skills use ammunition/bolts that the skill data models through stat sets.",
    "wand": "Wands are one-handed and **not** melee. Most wands grant a spell via their implicit (`Grants Skill: ...`).",
    "sceptre": "Sceptres are one-handed caster items with no attack stats, so they never create `weaponData` and are absent from `weaponTypeInfo`. Each grants a persistent skill via its implicit (an aura such as Discipline, Malice, a Purity, or a Skeletal Warrior minion). `CalcSetup.lua` has special handling that links the **Lord of the Wilds** keystone, Talismans and non-unique Sceptres.",
    "talisman": "Talismans are two-handed melee weapons tied to the Druid shapeshifting kit. Their `Talisman` ModFlag is excluded by \"non-Talisman\" weapon requirements.",
    "traptool": "Trap tools have type `Trap` and the `Trap` ModFlag; they are two-handed and not melee. Every trap tool grants **Shrapnel Trap**.",
    "fishing": "One fishing rod base exists. It is two-handed with the `Fishing` ModFlag.",
    "body": "Body armours are split by `subType` (Armour, Evasion, Energy Shield and hybrids). Bases with a `MovementPenalty` slow the character.",
    "helmet": "Helmets follow the same armour/evasion/ES sub-type split as other armour pieces.",
    "gloves": "Gloves follow the armour/evasion/ES sub-type split.",
    "boots": "Boots follow the armour/evasion/ES sub-type split. Movement speed affixes live on boots.",
    "shield": "Shields have `BlockChance` in their `armour` table. Armour-type shields grant **Raise Shield**, evasion bucklers grant **Parry**. Some gems require `Any Shield`, `Armoured Shield` or `Dagger & Parrying Shield`.",
    "focus": "Foci are off-hand items for casters. They only provide Energy Shield.",
    "quiver": "Quivers are off-hand items for bow users. They have implicits but no defences.",
    "amulet": "Amulets have implicits only (no defences).",
    "ring": "Rings have implicits only. The build file supports a third ring slot (`Ring 3`) for special cases.",
    "belt": "Belts have implicits and a `charmLimit` (base charm slots, 0 on all bases; charm slots come from mods). PoB tracks it as `Item.charmLimit`.",
    "flask": "This file holds both **Flasks** (Life / Mana, with recovery amounts) and **Charms** (utility, triggered by a condition, grant a buff). Flasks use `ModFlask.lua`, charms use `ModCharm.lua`.",
    "jewel": "Jewels go in passive tree jewel sockets. Radius jewels (Time-Lost) are handled in `CalcSetup.lua` (`runRadiusJewelFunc`).",
    "incursionlimb": "Transcendent Limbs (arm and leg) come from Incursion content. They use `ModIncursionLimb.lua` (currently empty).",
    "coin": "Prospero's Coin is a special trinket-slot item with its own affix pool in `ModAssassinCoin.lua`.",
}

# ----------------------------------------------------------------- spawnable affixes
def spawn_weight(mod, tags):
    for k, v in zip(mod["wk"], mod["wv"]):
        if k in tags:
            return v
    return 0

def affix_groups(cat, pool):
    basesv = [b for b in B[cat] if not b["hidden"]]
    tagsets = [set(b["tags"]) for b in basesv]
    groups = collections.defaultdict(list)
    for key, mod in pool.items():
        if mod.get("type") not in ("Prefix", "Suffix"):
            continue
        if any(spawn_weight(mod, t) > 0 for t in tagsets):
            groups[(mod["type"], mod.get("group", key))].append(mod)
    rows = []
    for (typ, grp), lst in sorted(groups.items(), key=lambda x: (x[0][0], x[0][1])):
        lst.sort(key=lambda m: m["level"])
        top = lst[-1]
        rows.append([typ, grp, len(lst), f"{lst[0]['level']}–{top['level']}", " / ".join(top["text"]) or "—"])
    return rows

def gem_rows(names):
    rows = []
    for g in G:
        wr = [w for w in g.get("weaponRequirements", "").split(", ") if w]
        if any(w in names for w in wr):
            rows.append([g["name"], g.get("gemType", ""), g.get("weaponRequirements", ""), g.get("tagString", "")])
    rows.sort(key=lambda r: r[0])
    return rows

def granted_skills(cat):
    c = collections.Counter()
    for b in B[cat]:
        for m in re.findall(r"Grants Skill: ([^/]+?)(?: /|$)", b.get("implicit", "")):
            c[m.strip()] += 1
    return c

def uniques_table(cat):
    rows = [[u["name"], u["base"], u["source"] or "—", u["league"] or "—"] for u in U.get(cat, [])]
    return table(["Unique", "Base", "Source", "League"], sorted(rows))

# ----------------------------------------------------------------- per category page
def page(cat):
    title = TITLE[cat]
    items = B[cat]
    vis = [b for b in items if not b["hidden"]]
    hid = [b for b in items if b["hidden"]]
    types = collections.Counter((b.get("type"), b.get("subType")) for b in items)
    s = [f"# {title}\n", nav(2),
         f"**Data file:** [`src/Data/Bases/{cat}.lua`](../../../src/Data/Bases/{cat}.lua)  ",
         f"**Uniques file:** [`src/Data/Uniques/{cat}.lua`](../../../src/Data/Uniques/{cat}.lua)  " if os.path.exists(os.path.join(sys.argv[3], "src", "Data", "Uniques", cat + ".lua")) else "",
         f"**Export source:** [`src/Export/Bases/{cat}.txt`](../../../src/Export/Bases/{cat}.txt)\n",
         "## Summary\n",
         f"- **{len(items)}** base types ({len(vis)} normal, {len(hid)} hidden/special such as unique-only, Runeforged or Demigod bases).",
         f"- **{len(U.get(cat, []))}** uniques defined.",
         ]
    s.append("- Item types: " + ", ".join(f"`{t}`" + (f" / `{st}`" if st else "") + f" ×{n}" for (t, st), n in types.most_common()))
    origins = collections.Counter(t for b in vis for t in b["tags"] if t.endswith("_basetype"))
    if origins:
        s.append("- Base families (region tags): " + ", ".join(f"{t.replace('_basetype','')} ×{n}" for t, n in origins.most_common()))
    s.append("")
    s.append("## How PoB handles it\n")
    s.append(NOTES.get(cat, "") + "\n")
    wtypes = sorted({b.get("type") for b in items if b.get("type") in WEAPON_TYPE_INFO})
    if wtypes:
        s.append("Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):\n")
        s.append(table(["Type", "One-handed", "Melee", "ModFlag"], [[t, *WEAPON_TYPE_INFO[t]] for t in wtypes]))
    gs = granted_skills(cat)
    if gs:
        s.append("Skills granted by base implicits: " + ", ".join(f"**{k}** ({v})" for k, v in gs.most_common()) + "\n")

    # base table
    s.append("## Base types\n")
    sort = lambda lst: sorted(lst, key=lambda b: (b.get("type", ""), b.get("subType") or "", lvl(b), b["name"]))
    def rows_for(lst):
        rows = []
        for b in sort(lst):
            w, a, f, c = b.get("weapon"), b.get("armour"), b.get("flask"), b.get("charm")
            imp = b.get("implicit", "—")
            if w:
                ele = ", ".join(f"{w[e+'Min']}–{w[e+'Max']} {e}" for e in ("Fire", "Cold", "Lightning", "Chaos") if e + "Min" in w) or "—"
                phys = f"{w.get('PhysicalMin',0)}–{w.get('PhysicalMax',0)}" if w.get("PhysicalMax") else "—"
                dps = ((w.get("PhysicalMin", 0) + w.get("PhysicalMax", 0)) / 2) * w.get("AttackRateBase", 0)
                rows.append([b["name"], b.get("type"), lvl(b), reqs(b), phys, ele, f"{num(w.get('CritChanceBase'))}%",
                             num(w.get("AttackRateBase")), num(w.get("ReloadTimeBase")) if cat == "crossbow" else num(w.get("Range")),
                             f"{dps:.1f}", imp])
            elif a is not None and cat in ARMOUR:
                rows.append([b["name"], b.get("subType") or b.get("type"), lvl(b), reqs(b), num(a.get("Armour")), num(a.get("Evasion")),
                             num(a.get("EnergyShield")), num(a.get("BlockChance")), num(a.get("MovementPenalty")), imp])
            elif f is not None:
                rows.append([b["name"], b.get("subType"), lvl(b), num(f.get("life") or f.get("mana")), num(f.get("duration")) + "s",
                             f"{num(f.get('chargesUsed'))}/{num(f.get('chargesMax'))}", imp])
            elif c is not None:
                rows.append([b["name"], lvl(b), imp, ", ".join(c.get("buff", [])), num(c.get("duration")) + "s",
                             f"{num(c.get('chargesUsed'))}/{num(c.get('chargesMax'))}"])
            else:
                rows.append([b["name"], b.get("subType") or b.get("type"), lvl(b), reqs(b), imp])
        return rows

    def emit(lst):
        if cat == "flask":
            fl = [b for b in lst if b.get("flask") is not None]
            ch = [b for b in lst if b.get("charm") is not None]
            out = "### Flasks\n\n" + table(["Name", "Kind", "Level", "Recovery", "Duration", "Charges used/max", "Implicit"], rows_for(fl))
            out += "\n### Charms\n\n" + table(["Name", "Level", "Trigger", "Buff", "Duration", "Charges used/max"], rows_for(ch))
            return out
        if any(b.get("weapon") for b in lst):
            w = [b for b in lst if b.get("weapon")]
            nw = [b for b in lst if not b.get("weapon")]
            col = "Reload" if cat == "crossbow" else "Range"
            out = table(["Name", "Type", "Level", "Requires", "Physical", "Elemental/Chaos", "Crit", "APS", col, "Base pDPS", "Implicit"], rows_for(w))
            if nw:
                out += "\n**Caster bases (no attack stats):**\n\n" + table(["Name", "Type", "Level", "Requires", "Implicit"], rows_for(nw))
            return out
        if cat in ARMOUR:
            return table(["Name", "Sub-type", "Level", "Requires", "Armour", "Evasion", "ES", "Block %", "Move pen.", "Implicit"], rows_for(lst))
        return table(["Name", "Type", "Level", "Requires", "Implicit"], rows_for(lst))

    s.append(emit(vis))
    if cat in WEAPONS:
        s.append("_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._\n")
    if hid:
        s.append("<details><summary>Hidden / special bases (" + str(len(hid)) + ")</summary>\n")
        s.append(emit(hid))
        s.append("</details>\n")

    # gems
    if GEMREQ.get(cat):
        rows = gem_rows(GEMREQ[cat])
        s.append(f"## Skill gems that require this weapon ({len(rows)})\n")
        s.append("Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements (\"Any Martial Weapon\" etc.) are not listed. See [Gems](../../gems/README.md).\n")
        s.append(table(["Gem", "Type", "Weapon requirement", "Tags"], rows))

    # affixes
    pool = M["Charm"] if False else None
    if cat == "flask":
        s.append("## Affix pools\n")
        for nm, key in (("Flask", "Flask"), ("Charm", "Charm")):
            rows = []
            grp = collections.defaultdict(list)
            for k, m in M[key].items():
                if m.get("type") in ("Prefix", "Suffix"):
                    grp[(m["type"], m.get("group", k))].append(m)
            for (t, g), lst in sorted(grp.items()):
                lst.sort(key=lambda m: m["level"])
                rows.append([t, g, len(lst), f"{lst[0]['level']}–{lst[-1]['level']}", " / ".join(lst[-1]["text"])])
            s.append(f"### {nm} affixes (`Mod{key}.lua`)\n\n" + table(["Type", "Group", "Tiers", "Level", "Highest tier text"], rows))
    elif cat == "coin":
        rows = []
        grp = collections.defaultdict(list)
        for k, m in M["AssassinCoin"].items():
            if m.get("type") in ("Prefix", "Suffix"):
                grp[(m["type"], m.get("group", k))].append(m)
        for (t, g), lst in sorted(grp.items()):
            lst.sort(key=lambda m: m["level"])
            rows.append([t, g, len(lst), " / ".join(lst[-1]["text"])])
        s.append(f"## Affix pool (`ModAssassinCoin.lua`, {len(rows)} groups)\n\n" + table(["Type", "Group", "Tiers", "Highest tier text"], rows))
    elif cat == "jewel":
        rows = affix_groups(cat, M["Jewel"])
        s.append(f"## Affix pool (`ModJewel.lua`, {len(rows)} groups)\n\n" + table(["Type", "Group", "Tiers", "Level", "Highest tier text"], rows))
    elif cat != "incursionlimb":
        rows = affix_groups(cat, M["Item"])
        s.append(f"## Craftable affixes ({len(rows)} groups)\n")
        s.append("Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.\n")
        s.append(table(["Type", "Group", "Tiers", "Level", "Highest tier text"], rows))

    s.append(f"## Uniques ({len(U.get(cat, []))})\n")
    if not U.get(cat):
        s.append("_No uniques are currently defined in this category's uniques file._\n")
    else:
        s.append(uniques_table(cat))
    return "\n".join(x for x in s if x is not None)

for cat in TITLE:
    write(f"{GROUP_DIR[cat]}/{cat}.md", page(cat))

# ----------------------------------------------------------------- gems
supports = [g for g in G if g.get("gemType") == "Support"]
def attr(g):
    a = [n for n, k in (("Str", "reqStr"), ("Dex", "reqDex"), ("Int", "reqInt")) if g.get(k)]
    return "/".join(a) or "—"
GEM_PAGES = [
    ("attack", "Attack Gems", ["Attack"]),
    ("spell", "Spell Gems", ["Spell"]),
    ("buff", "Buff / Persistent Gems", ["Buff"]),
    ("minion", "Minion Gems", ["Minion"]),
    ("other-active", "Other Active Gems (Warcry, Mark, Totem, Banner, …)",
     ["Warcry", "Blocking", "Totem", "Mark", "Banner", "Trigger", "Command", "Trap", "Shapeshift", "Meta", "Link", "Channelling"]),
]
for slug, title, types in GEM_PAGES:
    lst = sorted([g for g in G if g.get("gemType") in types], key=lambda g: (g.get("gemType"), g["name"]))
    rows = [[g["name"], g.get("gemType"), attr(g), g.get("Tier", "—"), g.get("weaponRequirements", "—"), g.get("tagString", "")] for g in lst]
    s = [f"# {title}\n", nav(1),
         f"{len(lst)} gems with `gemType` in {', '.join('`'+t+'`' for t in types)}. Source: [`src/Data/Gems.lua`](../../src/Data/Gems.lua); the skill behaviour for each gem is in `src/Data/Skills/*.lua` under its `grantedEffectId`.\n",
         "_Tier_ is the gem's tier in the game's gem-cutting progression. _Weapon requirement_ is shown only when the gem restricts it.\n",
         table(["Gem", "Type", "Attribute", "Tier", "Weapon requirement", "Tags"], rows)]
    write(f"gems/{slug}.md", "\n".join(s))

by_attr = collections.defaultdict(list)
for g in supports:
    by_attr[attr(g)].append(g)
s = [f"# Support Gems\n", nav(1),
     f"{len(supports)} support gems. Many come in numbered ranks (e.g. *Compressed Duration I/II/III*) that share a `gemFamily`; only one gem of a family can support a skill. Skill data lives in `src/Data/Skills/sup_str.lua`, `sup_dex.lua`, `sup_int.lua`.\n"]
for a in sorted(by_attr):
    lst = sorted(by_attr[a], key=lambda g: g["name"])
    s.append(f"## {a} supports ({len(lst)})\n")
    s.append(table(["Gem", "Family", "Tier", "Max level", "Tags"], [[g["name"], g.get("gemFamily", "—"), g.get("Tier", "—"), g.get("naturalMaxLevel", "—"), g.get("tagString", "")] for g in lst]))
write("gems/support.md", "\n".join(s))

# gem stats for README (written by hand file, emit a json snippet)
gemstats = collections.Counter(g.get("gemType") for g in G)

# ----------------------------------------------------------------- mods pages
def pool_page(key, title, fname, intro):
    grp = collections.defaultdict(list)
    other = []
    for k, m in M[key].items():
        if m.get("type") in ("Prefix", "Suffix"):
            grp[(m["type"], m.get("group", k))].append(m)
        else:
            other.append((k, m))
    rows = []
    for (t, g), lst in sorted(grp.items()):
        lst.sort(key=lambda m: m["level"])
        rows.append([t, g, len(lst), f"{lst[0]['level']}–{lst[-1]['level']}", " / ".join(lst[-1]["text"])])
    s = [f"# {title}\n", nav(1), f"Source: [`src/Data/{fname}`](../../src/Data/{fname}) — {len(M[key])} mod entries.\n", intro + "\n"]
    if rows:
        s.append(table(["Type", "Group", "Tiers", "Level", "Highest tier text"], rows))
    if other:
        s.append(f"\n## Non prefix/suffix entries ({len(other)})\n")
        s.append(table(["Key", "Type", "Text"], [[k, m.get("type", "—"), " / ".join(m["text"])] for k, m in sorted(other)[:400]]))
        if len(other) > 400:
            s.append(f"\n_…{len(other) - 400} more entries omitted._\n")
    write(f"mods/{title.lower().replace(' ', '-').replace('/', '-')}.md", "\n".join(s))
    return f"mods/{title.lower().replace(' ', '-').replace('/', '-')}.md"

pool_page("Corrupted", "Corruption Implicits", "ModCorrupted.lua", "Mods that can be added by corrupting an item (Vaal Orb outcomes).")
pool_page("Veiled", "Desecrated Mods", "ModVeiled.lua", "Desecrated (formerly 'veiled') mods, revealed by unveiling. Colour code `DESECRATED` in `Global.lua`.")
pool_page("Jewel", "Jewel Mods", "ModJewel.lua", "Affix pool for regular jewels (Ruby, Emerald, Sapphire, Diamond).")

# item affix overview grouped by modTags
grp = collections.defaultdict(list)
for k, m in M["Item"].items():
    if m.get("type") in ("Prefix", "Suffix"):
        grp[(m["type"], m.get("group", k))].append(m)
rows = []
for (t, g), lst in sorted(grp.items()):
    lst.sort(key=lambda m: m["level"])
    keys = sorted({k for m in lst for k, v in zip(m["wk"], m["wv"]) if v > 0})
    rows.append([t, g, len(lst), f"{lst[0]['level']}–{lst[-1]['level']}", ", ".join(keys) or "(essence/special only)", " / ".join(lst[-1]["text"])])
typc = collections.Counter(m.get("type") for m in M["Item"].values())
s = ["# Item Affixes (ModItem.lua)\n", nav(1),
     f"Source: [`src/Data/ModItem.lua`](../../src/Data/ModItem.lua) — {len(M['Item'])} mod entries in {len(grp)} prefix/suffix groups. Entry types: " + ", ".join(f"{k} ×{v}" for k, v in typc.most_common()) + ".\n",
     "Each entry has: `type` (Prefix/Suffix), `affix` name, one or more stat lines, `statOrder`, `level` (minimum item level), `group` (only one mod per group per item), `weightKey`/`weightVal` (spawn weights by base tag — the first key matching the base's tags wins), `modTags` and `tradeHashes`.\n",
     "Per-category affix lists are on each equipment page. This page lists every group once.\n",
     table(["Type", "Group", "Tiers", "Level", "Spawns on tags", "Highest tier text"], rows)]
write("mods/item-affixes.md", "\n".join(s))

# runes / soul cores / idols
rows = []
for r in sorted(d["runes"], key=lambda r: r["name"]):
    for sl in r["slots"]:
        rows.append([r["name"], sl["type"], sl["slot"], sl["level"] if sl["level"] is not None else "—", " / ".join(sl["text"])])
tc = collections.Counter(r[1] for r in rows)
s = ["# Runes, Soul Cores, Idols & Abyssal Eyes\n", nav(1),
     "Source: [`src/Data/ModRunes.lua`](../../src/Data/ModRunes.lua). These are socketables: each entry maps a socketable name to the effect it gives per **slot category** (`weapon`, `caster`, `armour`, `helmet`, `gloves`, `boots`, …). `Item:UpdateRunes()` in [Item.lua](../../src/Classes/Item.lua) applies them to an item's sockets.\n",
     f"{len(d['runes'])} socketables, {len(rows)} slot-effects: " + ", ".join(f"{k} ×{v}" for k, v in tc.most_common()) + ".\n"]
for t in [k for k, _ in tc.most_common()]:
    s.append(f"## {t}\n")
    s.append(table(["Name", "Slot", "Level req", "Effect"], [[r[0], r[2], r[3], r[4]] for r in rows if r[1] == t]))
write("mods/runes-and-soul-cores.md", "\n".join(s))

# ----------------------------------------------------------------- uniques index
s = ["# Uniques\n", nav(1),
     "Uniques are stored as raw item text blocks (`[[ ... ]]`) in `src/Data/Uniques/<category>.lua`, exactly as they appear when copied in-game, plus PoB directives (`Variant:`, `{variant:1,2}`, `Source:`, `League:`, `Implicits:`). `Item:ParseRaw()` turns them into item objects at startup.\n",
     "Special files in `src/Data/Uniques/Special/`: `Generated.lua` (uniques built in code because they have too many variants, e.g. Time-Lost jewels), `New.lua` (placeholder for announced uniques), `race.lua` (race rewards).\n",
     "## Count by category\n"]
rows = []
for cat, lst in sorted(U.items(), key=lambda x: -len(x[1])):
    link = f"[{TITLE[cat]}](../{GROUP_DIR[cat]}/{cat}.md)" if cat in TITLE else cat
    rows.append([link, len(lst)])
s.append("| Category | Uniques |\n|---|---|\n" + "\n".join(f"| {a} | {b} |" for a, b in rows) + "\n")
s.append(f"**Total: {sum(len(v) for v in U.values())}.** Swords, daggers, axes, claws and flails currently have **no** uniques in the data.\n")
s.append("## All uniques\n")
s.append(table(["Unique", "Base", "Category", "Source"], sorted([[u["name"], u["base"], c, u["source"] or "—"] for c, l in U.items() for u in l])))
write("uniques/README.md", "\n".join(s))

# ----------------------------------------------------------------- classes
t = d["tree"]
s = ["# Classes & Ascendancies\n", nav(1),
     "From the 1.0 passive tree ([`src/TreeData/1_0/tree.lua`](../../src/TreeData/1_0/tree.lua)). Tree versions supported: 0_1, 0_2, 0_3, 0_4, 0_5, 1_0 (see [`src/GameVersions.lua`](../../src/GameVersions.lua)).\n",
     table(["Class", "Ascendancies"], [[c["name"], ", ".join(c["ascendancies"])] for c in t["classes"]]),
     f"\n## Tree size (1_0)\n\n- Nodes: ~{t['nodes']}\n- Notables: {t['notables']}\n- Keystones: {len(t['keystoneNames'])}\n- Jewel sockets: {t['jewelSockets']}\n",
     "## Keystones\n", ", ".join(t["keystoneNames"]) + "\n",
     "See [Passive tree](../project/passive-tree.md) for how the tree is loaded and calculated."]
write("classes/README.md", "\n".join(s))

# stats for hand-written pages
json.dump({"gemTypes": gemstats, "baseCounts": {k: len(v) for k, v in B.items()},
           "uniqueCounts": {k: len(v) for k, v in U.items()}, "skills": d["skills"], "modCounts": d["modCounts"]},
          open(os.path.join(os.path.dirname(sys.argv[1]), "stats.json"), "w"), indent=1)
print("done")
