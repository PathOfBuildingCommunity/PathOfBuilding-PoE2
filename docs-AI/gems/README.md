# Gems

[← Back to index](../README.md) · Code: [Skills & Gems (code)](../project/skills-code.md)

Source: [`src/Data/Gems.lua`](../../src/Data/Gems.lua) — **1,248** gem entries. Each gem points (via `grantedEffectId`) to a skill definition in `src/Data/Skills/*.lua`.

## Pages

| Page | gemType | Count |
|---|---|---|
| [Attack gems](attack.md) | Attack | 243 |
| [Spell gems](spell.md) | Spell | 135 |
| [Buff / persistent gems](buff.md) | Buff | 126 |
| [Minion gems](minion.md) | Minion | 41 |
| [Other active gems](other-active.md) | Warcry 9, Blocking 9, Totem 6, Mark 5, Banner 4, Trigger 2, Command 2, Trap 1, Shapeshift 1, Meta 1, Link 1, Channelling 1 | 42 |
| [Support gems](support.md) | Support | 661 |

## Gem entry

```lua
["Metadata/Items/Gems/SkillGemLeapSlam"] = {
    name = "Leap Slam",
    grantedEffectId = "LeapSlamPlayer",          -- → Data/Skills/act_str.lua
    tags = { strength = true, attack = true, melee = true, slam = true, area = true, travel = true, … },
    gemType = "Attack",
    tagString = "Melee, Slam, AoE, Travel, Payoff",
    weaponRequirements = "One Hand Mace, Two Hand Mace",
    reqStr = 100, reqDex = 0, reqInt = 0,          -- attribute colour
    Tier = 7,                                      -- gem-cutting tier
    naturalMaxLevel = 20,
}
```

Supports add `gemFamily` (only one gem per family can support a skill — e.g. *Compressed Duration I/II/III*). Some actives have `additionalStatSet1/2` pointing at extra stat sets.

## Skill files

| File | Skills | Content |
|---|---|---|
| `act_str.lua` | 185 | Strength actives |
| `act_dex.lua` | 69 | Dexterity actives |
| `act_int.lua` | 219 | Intelligence actives |
| `sup_str.lua` | 254 | Strength supports |
| `sup_dex.lua` | 207 | Dexterity supports |
| `sup_int.lua` | 257 | Intelligence supports |
| `minion.lua` | 56 | Skills used by player minions |
| `spectre.lua` | 260 | Monster skills for spectres |
| `other.lua` | 331 | Skills granted by items, passives, ascendancies |

## Weapon requirements

Values found in `weaponRequirements`: Bow, Crossbow, Dagger, Dual Daggers, Dagger & Parrying Shield, Dual Swords, One Hand Mace, Two Hand Mace, One Hand Sword, Two Hand Sword, Quarterstaff, Spear, Talisman, Unarmed, Any Shield, Armoured Shield, Any Martial Weapon, Any Melee Martial Weapon, Any Melee Martial Weapon or Unarmed, Any non-Talisman Martial Weapon, Any non-Talisman Melee Martial Weapon, The Unborn Lich.

Each weapon page under [Equipment](../equipment/README.md) lists the gems that name that weapon specifically.
