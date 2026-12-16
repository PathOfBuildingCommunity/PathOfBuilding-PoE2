Skills in Path of Building are generated from what is called a template file.  These template files are used when exporting data from the ggpk and can be found [here](../src/Export/Skills).  While this tutorial will focus on the [combined data files](../src/Data/Skills) know that any changes will be overwritten unless added to the template files.  The script that combines these template files with the game data can be found [here](../src/Export/Scripts/skills.lua)

## Template files

A template file for a new skill can consist of the following directives, which tell the export script what to put in the final file.  Other fields that end up in 

### #skill grantedEffectId [displayName]
This directive initializes all the data for the skill and emits the skill header.  `grantedEffectId` matches up with the name defined in the ggpk, in the `GrantedEffects` table.  `displayName` is optional, but can override the display name from the game data if needed

### #flags
Sets the base flags for an active skill, like projectile, attack, or minion, for example.  These flags are then used, along with the SkillTypes gotten from the ggpk, to add different KeywordFlags and ModFlags to the skill.  The available flags include the following, and add a KeywordFlag or ModFlag of the same name unless otherwise stated:
  * melee
  * attack
  * spell
  * projectile
  * area
  * hit
  * brand
  * totem
  * trap
  * mine
  * chaining
  * warcry
  * duration
  * curse
  * hex

### #mods
This directive does nothing but ensure the mods that come with the skill are included after exporting.  This will almost always be included

### #baseMod
This directive is used when there are mods associated with the skill that don't come in the statMap (see the statMap section below)

### #noGem
This directive is used when a new skill shouldn't have a gem associated with it.  Some skills have a gem internally, but it's not one that can be socketed in gear, so this is used to disable it (e.g. Bone Armour)

## Combined data

Each skill can have several stat sets. Within a stat set, the numbers in each `levels` row match the entries in `stats` by position. For example, find `FireballPlayer` in [act_int.lua](../src/Data/Skills/act_int.lua). In its Projectile stat set, the first two values give the minimum and maximum base fire damage.

Some stats, such as `base_is_projectile`, are flags without a number in the row. For numeric stats, the corresponding entry in `statInterpolation` determines how PoB uses each value.

- `1` uses the value directly. This is also the default when the interpolation entry is missing.
- `2` interpolates between levels using the actor's level.
- `3` multiplies the value by the calculated effectiveness and rounds the result.

See `calcLib.buildSkillInstanceStats` in [CalcTools.lua](../src/Modules/CalcTools.lua) for the formulas. Look up the stat in the stat set's `statMap` first. If it has no local mapping, PoB checks [SkillStatMap.lua](../src/Data/SkillStatMap.lua).

## Skill Parts

Many times a skill will have different components that each do different types of damage, or the skill can be used in more than one way that changes the damage output.  To support these different modes or parts of a skill, add a table called `parts` to the skill that contains multiple entries of the form: `{ name = <Part name>, }`.  Making mods based on the skill part the user chooses simply requires the `SkillPart` tag to be added to a mod: `{ type = "SkillPart", skillPart = 2 }`

## Pre Functions (preFuncs)

Some skills rely on knowing something more about the character before they can calculate damage or some other property.  One example is Righteous Fire, as it has to know the player (or totem's) life and ES totals before running the calculation.  To do this, a calculator will call a function, giving it `activeSkill` and `output` as parameters.  This function will live alongside the skill and is completely custom.  There are 4 preFuncs that can currently be used:
* initialFunc - This is called before anything else is done in CalcOffence, allowing for special mods to be added to the player
* preSkillTypeFunc - This is called before the flag-specific logic is called in CalcOffence.  For example, if you needed to calculate ChainCount differently, you could add the mod here
* preDamageFunc - This is called before the final damage passes are done.  This is the most used of all the preFuncs, so there are plenty of examples to search for.
* preDotFunc - This is run before damage over time is calculated.  The only current example is Burning Arrow, for its 5 stack multiplier.

## Adding skills

1. Add `#skill grantedEffectId` to the appropriate template file for the skill
2. Add `#mods` below that
3. [Export the skills](../CONTRIBUTING.md#exporting-ggpk-data-from-path-of-exile) to combine it with the game data
4. If there are stats in the `stats` table that aren't recognized already in `SkillStatMap.lua`, add a `statMap` table to the template file to map them properly to a mod.
5. Add other directives/options if needed

## Adding minions

* The minion itself has to be added to `Minion.txt`.  This file uses different directives to construct the data, but the most important ones are `#monster monsterVariety monsterName`, `#limit modName`, and `#emit`. `monsterVariety` uses the Id from `MonsterVarieties`, while `monsterName` will be referenced in the skill gem.  `#limit` sets a limit on summoned monsters based on a multiplier calculated elsewhere on the character, and `#emit` works similarly to the `#mods` directive on skills.
* The only extra thing that needs to be added to the base skill is a table called `minionList` that contains the names of all the minions that skill can summon (`monsterName` from the previous step).
* Some minions have skills of their own.  These skills can be added like any other skill to `minion.txt`.

