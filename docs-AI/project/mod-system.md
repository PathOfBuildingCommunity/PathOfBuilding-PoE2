# Modifier System

[← Back to index](../README.md)

Everything that changes a stat — passives, item lines, gem stats, config options, buffs — becomes a **mod**. The whole engine is queries over collections of mods.

## A mod

Created by `modLib.createMod(name, type, value, source?, flags?, keywordFlags?, tags…)` in [`ModTools.lua`](../../src/Modules/ModTools.lua):

```lua
{ name = "Damage", type = "INC", value = 20,
  flags = ModFlag.Attack, keywordFlags = KeywordFlag.Fire,
  source = "Tree:12345",
  { type = "Condition", var = "UsingSword" } }   -- tags
```

| Type | Meaning |
|---|---|
| `BASE` | Flat addition |
| `INC` | Increased/reduced (additive) |
| `MORE` | More/less (multiplicative) |
| `OVERRIDE` | Replaces the result |
| `FLAG` | Boolean |
| `LIST` | Arbitrary payload (e.g. `MinionModifier`, `ExtraSkill`) |

**ModFlag** (`Data/Global.lua`) — what the *damage/source* is: `Attack`, `Spell`, `Hit`, `Dot`, `Melee`, `Area`, `Projectile`, `Ailment`, weapon types (`Axe`, `Bow`, `Claw`, `Dagger`, `Mace`, `Staff`, `Sword`, `Wand`, `Unarmed`, `Fishing`, `Crossbow`, `Flail`, `Spear`, `Warstaff`, `Talisman`, `Trap`), and `Weapon1H/2H`, `WeaponMelee/Ranged`. All flags on a mod must match.

**KeywordFlag** — what the *skill* is: `Aura`, `Curse`, `Warcry`, `Minion`, `Totem`, `Trap`, element types, `Poison`, `Bleed`, `Ignite`, … Any one must match (unless `KeywordFlagAnd`).

**Tags** — conditions and scaling: `Condition`, `ActorCondition`, `Multiplier`, `PerStat`, `StatThreshold`, `SkillType`, `SkillName`, `SlotNumber`, `GlobalEffect`, … Full reference: [`docs/modSyntax.md`](../../docs/modSyntax.md).

## Parsing text → mods (ModParser.lua)

`modLib.parseMod(line)` converts a line such as `"40% increased Physical Damage with Swords"` into mods. The parser ([`ModParser.lua`](../../src/Modules/ModParser.lua), ~7.5k lines) works by pattern tables applied in order:

| Table | Role |
|---|---|
| `formList` | The *form* of the number: `(%d+)% increased` → INC, `more`/`less` → MORE, `adds X to Y` → BASE min/max, etc. |
| `modNameList` | Stat name text → internal mod name(s) (e.g. `"physical damage"` → `PhysicalDamage`) |
| `modFlagList` | Suffix qualifiers → flags/tags (`"with swords"` → `ModFlag.Sword`) |
| `preFlagList` | Prefix qualifiers (`"minions have"`, `"while on full life"`) |
| `modTagList` | Trailing conditions (`"per 10 strength"`, `"if you've crit recently"`) |
| `specialModList` | ~4,000 lines of one-off lines that don't fit the grammar |
| `jewelFuncList` | Radius jewel functions |

Lines that can't be parsed are shown **red** ("unsupported") in item tooltips.

**ModCache**: parsing is slow, so results are cached in [`Data/ModCache.lua`](../../src/Data/ModCache.lua). In dev mode `Main.lua` rebuilds and rewrites it (`main:SaveModCache()`).

**Skills** don't go through text parsing: [`Data/SkillStatMap.lua`](../../src/Data/SkillStatMap.lua) maps game stat IDs (e.g. `active_skill_base_area_of_effect_radius`) directly to mods.

## Storing and querying

| Class | Purpose |
|---|---|
| `ModStore` | Base: query API, conditions, multipliers, `EvalMod` (applies tags) |
| `ModDB` | Mods indexed by name — fast lookups; used for actors |
| `ModList` | Flat array — used for skills and item slots |

Common queries (all take a `cfg` with `flags`, `keywordFlags`, `source`, `skillName`, `slotName`, …):

```lua
modDB:Sum("BASE", cfg, "Life")
modDB:Sum("INC",  cfg, "Damage", "PhysicalDamage")
modDB:More(cfg, "Damage")          -- product of (1 + v/100)
modDB:Flag(cfg, "CannotBeStunned")
modDB:List(cfg, "ExtraSkill")
modDB:Override(cfg, "FireResist")
modDB:Tabulate("INC", cfg, "Damage") -- per-source rows for breakdowns
```

Conditions/multipliers live in `modDB.conditions` and `modDB.multipliers` and are read by `GetCondition` / `GetMultiplier` when evaluating tags.

## Adding support for a new mod

See [`docs/addingMods.md`](../../docs/addingMods.md). Typically: add a pattern to `modNameList`/`specialModList`, then make sure the calc code reads the mod name; add a busted test in `spec/System/`.
