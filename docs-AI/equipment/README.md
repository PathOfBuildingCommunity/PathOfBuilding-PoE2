# Equipment

[← Back to index](../README.md) · Code: [Items (code)](../project/items.md)

All equipment data comes from `src/Data/Bases/<category>.lua` (generated) and `src/Data/Uniques/<category>.lua` (hand-maintained). Each page below lists every base with its stats, the skill gems tied to it, the affixes that can roll on it, and its uniques.

## Weapons

| Category | Bases | Uniques | Hand | Melee |
|---|---|---|---|---|
| [Sword](weapons/sword.md) | 64 | 0 | 1H & 2H | Yes |
| [Dagger](weapons/dagger.md) | 24 | 0 | 1H | Yes |
| [Axe](weapons/axe.md) | 26 | 0 | 1H & 2H | Yes |
| [Mace](weapons/mace.md) | 87 | 24 | 1H & 2H | Yes |
| [Claw](weapons/claw.md) | 13 | 0 | 1H | Yes |
| [Flail](weapons/flail.md) | 13 | 0 | 1H | Yes |
| [Spear](weapons/spear.md) | 37 | 10 | 1H | Yes |
| [Staff / Quarterstaff](weapons/staff.md) | 57 | 17 | 2H | Quarterstaff only |
| [Bow](weapons/bow.md) | 37 | 11 | 2H | No |
| [Crossbow](weapons/crossbow.md) | 38 | 5 | 2H | No |
| [Wand](weapons/wand.md) | 19 | 8 | 1H | No |
| [Sceptre](weapons/sceptre.md) | 16 | 9 | 1H | No |
| [Talisman](weapons/talisman.md) | 31 | 6 | 2H | Yes |
| [Trap Tool](weapons/traptool.md) | 22 | 0 | 2H | No |
| [Fishing Rod](weapons/fishing.md) | 1 | 0 | 2H | Yes |

## Armour & off-hands

| Category | Bases | Uniques |
|---|---|---|
| [Body Armour](armour/body.md) | 371 | 72 |
| [Helmet](armour/helmet.md) | 262 | 53 |
| [Gloves](armour/gloves.md) | 204 | 37 |
| [Boots](armour/boots.md) | 193 | 25 |
| [Shield](armour/shield.md) | 202 | 30 |
| [Focus](armour/focus.md) | 51 | 8 |
| [Quiver](armour/quiver.md) | 11 | 8 |

Armour bases have a `subType`: `Armour` (Str), `Evasion` (Dex), `Energy Shield` (Int), or a hybrid (`Armour/Evasion`, `Armour/Energy Shield`, `Evasion/Energy Shield`, `Armour/Evasion/Energy Shield`). The matching affix tags are `str_armour`, `dex_armour`, `int_armour`, `str_dex_armour`, etc.

## Jewellery

| Category | Bases | Uniques |
|---|---|---|
| [Amulet](jewellery/amulet.md) | 26 | 26 |
| [Ring](jewellery/ring.md) | 29 | 38 |
| [Belt](jewellery/belt.md) | 21 | 21 |

## Other

| Category | Bases | Uniques |
|---|---|---|
| [Flasks & Charms](other/flask.md) | 32 (19 flasks, 13 charms) | 18 |
| [Jewels](other/jewel.md) | 9 | 9 |
| [Transcendent Limbs](other/incursionlimb.md) | 12 | 0 |
| [Prospero's Coin](other/coin.md) | 2 | 0 |

## How a base is defined

```lua
itemBases["Metadata/Items/Weapons/OneHandWeapons/OneHandSwords/FourOneHandSword2"] = {
    name = "Broadsword",
    type = "One Hand Sword",
    quality = 20,
    socketLimit = 3,
    tags = { default = true, ezomyte_basetype = true, one_hand_weapon = true, onehand = true, sword = true, weapon = true, },
    implicit = "Grants Skill: Parry",
    implicitModTypes = { },
    weapon = { PhysicalMin = 9, PhysicalMax = 12, CritChanceBase = 5, AttackRateBase = 1.5, Range = 13, },
    req = { level = 5, str = 8, dex = 9, },
}
```

| Field | Meaning |
|---|---|
| key | GGG base type ID (unique) |
| `name`, `type`, `subType` | Display name, item class, sub-class (armour type, flask kind, Warstaff) |
| `tags` | Drive affix spawn weights (see [Item affixes](../mods/item-affixes.md)). Region tags (`ezomyte_basetype`, `maraketh_basetype`, `vaal_basetype`, `karui_basetype`, `oriath_basetype`, `thebeast_basetype`) mark the base family |
| `implicit` | Implicit mod text (lines separated by `\n`) |
| `socketLimit` | Max rune sockets |
| `weapon` | `PhysicalMin/Max`, element `Min/Max`, `CritChanceBase`, `AttackRateBase`, `Range`, `ReloadTimeBase` (crossbows) |
| `armour` | `Armour`, `Evasion`, `EnergyShield`, `BlockChance`, `MovementPenalty` |
| `flask` / `charm` | Recovery, duration, charges, buffs |
| `req` | Level and attribute requirements |
| `hidden` | Not shown in normal base lists (unique-only, Runeforged, test bases) |
