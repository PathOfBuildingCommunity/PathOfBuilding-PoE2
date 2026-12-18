Skills in Path of Building are generated from what is called a template file.  These template files are used when exporting data from the ggpk and can be found [here](../src/Export/Skills).  While this tutorial will focus on the [combined data files](../src/Data/Skills) know that any changes will be overwritten unless added to the template files.  The script that combines these template files with the game data can be found [here](../src/Export/Scripts/skills.lua)

## Template files

A template file is a list of skills. Each skill starts with `#skill`, has one `#set` block per stat set, and ends with `#skillEnd`:

```
#skill FireballPlayer
#set FireballPlayer
#flags auto
#mods
#set FireballExplosionPlayer
#flags auto
#mods
#set FireballSecondaryProjectilePlayer
#flags auto
#mods
#skillEnd
```

Directives start with `#`. Any other line is copied into the output with indentation based on the current skill or stat-set block. Lua such as a `statMap` table or a `preDamageFunc` can be written straight into the template. Where the line goes decides what it belongs to: after `#skill` it is part of the skill, and after `#set` it is part of that stat set. Top-level Lua, comments, and blank lines retain their template indentation.

`SkillGemsExport.txt` contains a generated stub for every granted effect of every playable gem, with the right `#skill` and `#set` ids. It is not read by the export. Copy a stub from it when adding a skill. `SkillGems.txt` lists which gem each granted effect belongs to.

### #skill grantedEffectId [displayName]
Starts a skill and writes its header. `grantedEffectId` is the `Id` in the `GrantedEffects` table. The export stops with an error if it does not exist. `displayName` is optional and overrides the name from the game data. Skills without a socketable gem are exported with `hidden = true`.

### #set statSetId
Starts a stat set of the current skill. `statSetId` is `Id` in the `GrantedEffectStatSets` table. The skill's first stat set is its base set. Each later set is merged with the base set: it inherits the base set's stats, constant stats and effectiveness values, then applies its own and removes the base stats listed in its `RemoveStats`. It can also remove stats by subtracting from them, but this is rare. Each stat set is exported as an entry in the skill's `statSets` and needs its own `#flags` and `#mods`.

### #skillEnd
Ends the current skill. It also clears `#from` and `#minionList`.

### #flags [auto] [flag | -flag | flag=false ...]
Sets the base flags of the current `#set` stat set. They are exported as `baseFlags` and copied into the skill's `skillFlags` at runtime.

* `#flags auto` uses the flags that `inferBaseFlags` in `skills.lua` infers from the stat set's stats and the skill's SkillTypes. This is the default for new skills.
* Each inferred flag is exported with a comment naming the rules that set it, for example `area = true, -- is_area_damage stat`. A flag without a comment comes from a manual token. A manual token that changes an inferred value drops the comment.
* `#flags auto duration -melee` starts from the inferred flags, then adds `duration` and removes `melee`. `auto` is applied first wherever it appears. Only add exceptions you have checked against the game or the calculated numbers.
* `-flag` only removes the exported flag. `flag=false` exports `false`, which stops the runtime from deriving it. Only `hit` currently uses this.
* `#flags spell area` without `auto` is a fully manual list.
* No `#flags` directive means zero base flags.

Several flags are also added or removed outside the export. Check these before adding an exception:
* `CalcActiveSkill` adds `hit` when the skill has the `Attack`, `Damage` or `Projectile` SkillType (`SkillType.Hit` is the same value as `Damage`), unless the part exports `hit = false`. Inference exports `hit = false` for crossbow ammo skills and for parts that deal only their own damage over time, such as ground effects.
* When the equipped weapon resolves, `melee` is dropped for a ranged weapon and `projectile` is dropped for a melee weapon. This lets a generic attack carry both flags.
* A stat-map entry with `skillFlag = "..."` sets a flag when its stat is nonzero. For example, `display_statset_no_hit_damage` sets `fakeHit` and `skill_can_fire_arrows` sets `arrow`.
* `parts` entries can set flags to `true` or `false`, and supports can add flags through `addFlags`, for example `totem`.

Flags interact with SkillTypes. Most KeywordFlags (Aura, Curse, Warcry, element, Attack, Spell, ...) come from SkillTypes, not from these flags.

**Flags that change which modifiers apply (ModFlags/KeywordFlags)**

| Flag | What it does in practice |
| --- | --- |
| `hit` | Adds ModFlag.Hit and KeywordFlag.Hit. Hit damage, crits, bleed and poison chance, elemental ailment chance and poise buildup (Freeze, Electrocute, Heavy Stun, Pin) are only calculated with it. It also sets the HitRecently conditions and lets the skill act as a trigger source. |
| `attack` | Adds ModFlag.Attack. It also makes the skill use the equipped weapons: weapon damage, weapon ModFlags (Sword, Bow, ...), main hand and off hand passes, and the weapon requirement check that can disable the skill. Attacks can miss (accuracy) and set AttackedRecently. |
| `nonWeaponAttack` | Adds ModFlag.Attack, so attack modifiers apply, without using weapon damage or weapon ModFlags. It cannot miss. Use it for attacks with their own base damage. |
| `spell` | Adds ModFlag.Spell, which is how "spell damage" modifiers apply. Only used when the part is neither `attack`/`nonWeaponAttack` nor `thorns`, which also add ModFlag.Cast. Sets CastSpellRecently and HitSpellRecently and shows the spell-only Calcs rows. |
| `thorns` | Uses ModFlag.Thorns instead of Cast/Spell, so thorns modifiers apply and cast/spell modifiers do not. |
| `melee` | Adds ModFlag.Melee and calculates melee weapon range. It takes precedence over `projectile` for ModFlags. |
| `projectile` | Adds ModFlag.Projectile unless `melee` is also set. Calculates projectile count, speed, pierce, fork and split. Applies the enemy's "projectile damage taken" modifiers. Also enables `chaining` when the part is not `melee`. |
| `area` | Adds ModFlag.Area, so "area damage" modifiers apply, and calculates the area of effect and radius. A skill radius alone also shows the radius (and sets `area` in CalcOffence), but only after the ModFlags were built. A radius therefore does not make area damage modifiers apply. Only give `area` to parts whose damage really is area damage (`is_area_damage`), or to non-damaging area effects. |
| `totem` | Adds KeywordFlag.Totem; the skill is used by a totem instead of the player. See the totem section below. |
| `arrow` | Adds KeywordFlag.Arrow. Normally set through the `skill_can_fire_arrows` stat. |
| `unarmed` | The weapon ModFlags become Unarmed, and damage uses the class's unarmed base damage instead of the equipped weapon. |
| `shieldAttack` | Requires a shield in the off hand, otherwise the skill is disabled, and attacks with the shield as the off hand weapon. |

**Flags that only change calculations or what is shown**

| Flag | What it does in practice |
| --- | --- |
| `fakeHit` | Calculates hit damage only to feed damaging ailments, such as Ignite from a burning ground. These skills don't hit, but inflict ailments as though hitting. |
| `duration` | **Does not change the duration value.** Skill durations are always calculated from the skill's duration stats. The flag only shows the Duration Mod and Skill, Secondary and Tertiary Duration rows in the Calcs tab, plus Totem Duration together with `totem`. On a minion skill it marks the minions as temporary. Using the skill sets UsedMinionSkillRecently, and "Temporary Minion Skills" modifiers apply through `{ type = "BaseFlag", baseFlag = "duration" }`, which reads the skill's first stat set. Permanent minion skills must not have it. Give it to parts where the timer matters to that part, not every part that inherits a duration stat. |
| `chaining` | Calculates the maximum chain count and shows the chain rows. Beams (chaining without `projectile`) also use BeamChainCountMax. It does not change which damage modifiers apply. |
| `channelRelease` | For channels that hit on release. Shows Channel Time, which is the minimum channel time to hit. If the skill sets `hitTimeMultiplier`, the hit time is at least the minimum channel time and the cooldown is not added to it. |
| `warcry` | Uses the warcry use time (scaled by Warcry Speed) as the skill's speed and enables warcry buff handling. |
| `minion` | Calculates the minion limit, minions summoned per cast and summon speed. It sets UsedMinionSkillRecently only for temporary minions, which also have `duration`. A skill with a `#minionList` should have it. |
| `summonBeast` | The minion is a companion picked in the build instead of a fixed monster, and gets companion resistances. Used with an empty `#minionList`. |
| `spectre` | The minion is a spectre picked in the build. Used with an empty `#minionList`. |
| `triggered` | Only hides Calcs rows that do not apply to triggered skills. Exporting it does not make a skill triggered. |
| `buff` | Marks the stat set as a buff, so ModParser recognises "<skill> grants ..." modifier lines. Only needed when the skill lacks the `Buff` SkillType. |
| `forceMainHand` | Only the main hand weapon is used. |
| `mine`, `brand` | PoE1 behaviour that the calculations still support: laying speed, cooldown, no on-hit gains and attachment range. No current skill exports them. |
| `aura`, `curse`, `hex` | Not read by the calculations. Aura and Curse KeywordFlags come from SkillTypes. |

**Totem flag details:** the skill uses the totem's level, base stats and life. Its use rate comes from totem placement speed, and totem action speed scales its speed. It also calculates the active totem limit, and damaging ailments stack per totem. The totem gets no life or mana on hit or kill. Life leech goes to the player through DamageLifeLeechToPlayer. The player's own buffs do not apply unless the buff allows totems, and the player's "used recently" conditions are not set; HaveTotem and the totem conditions are set instead.

### #mods [noBaseFlags] [noBaseMods] [noStats] [noLevels]
Ends the current stat set and writes it: `baseFlags`, `baseMods`, `constantStats`, `stats`, `notMinionStat` and `levels`. Every `#set` needs one. The options leave out the named parts. The export also prints any stat that is missing from the skill's stat description file.

### #baseMod modDefinition
Adds a modifier to the stat set's `baseMods`. Use it for effects that no stat provides, for example `#baseMod skill("radius", 60)`. You can also use e.g. `flag("NeverCrit")`.

### #noGem
Goes before `#skill`. Exports the skill as hidden, without gem data, even if a gem grants it in the game data. Example: `MeleeUnarmedPlayer` in `other.txt`.

### #from tree | item
Goes before `#skill`. Exports `fromTree = true` or `fromItem = true`, which keeps the skill out of the gem selection lists. Use it for skills granted by passives or items.

### #minionList [minion ...]
Goes before `#skill`. Lists the minions the skill summons, by the names given in `src/Export/Minions/Minions.txt`. An empty `#minionList` means the minion is picked in the build instead, as with spectres and companions. `#flags auto` then adds `spectre` or `summonBeast`.

### #addSkillTypes type ...
Goes before `#skill`. Adds SkillTypes that the game data lacks, for example `#addSkillTypes Melee MeleeSingleTarget Area` on some minion attacks. Flag inference also sees these types.

### #hideFromSideBar
Goes after `#skill` and before the first `#set`. The skill is loaded but not offered as a main skill in the sidebar.

## statMap
Each stat is turned into modifiers through `src/Data/SkillStatMap.lua`. For a stat specific to one skill, write a `statMap` table after that skill's `#set`:

```lua
#set ExampleSkillPlayer
#flags auto
statMap = {
	["example_skill_damage_+%_final_per_stage"] = {
		mod("Damage", "MORE", nil, 0, 0, { type = "Multiplier", var = "ExampleStage" }),
	},
},
#mods
```

A `statMap` belongs to the stat set it is written in, and the global `SkillStatMap.lua` is the fallback when a stat set has no entry for a stat. A modifier written with `nil` as its value takes the stat's value from the stat set's `levels`.

A stat set can also have `infoMessage = "..."`, which shows a note at the top of the sidebar stats while that set is the main skill's set. Use it to explain a modelling assumption that is not clear, for example `infoMessage = "Assumes 1 disk hitting constantly",` on Cyclone's Sand-Enhanced set. Keep it short.

## Combined data
Each skill in `src/Data/Skills` has skill-wide data, such as `skillTypes`, `castTime` and the per-gem-level `levels` (`critChance`, `levelRequirement`, `cost`, `cooldown`), and a `statSets` list. Each stat set has its own `stats`, `constantStats` and `levels`. For example, Fireball's first stat set shortened:

```lua
statSets = {
	[1] = {
		label = "Projectile",
		baseEffectiveness = 2.8599998950958,
		incrementalEffectiveness = 0.12999999523163,
		damageIncrementalEffectiveness = 0.0082000000402331,
		statDescriptionScope = "fireball",
		baseFlags = {
			projectile = true, -- base_is_projectile stat on a hit/projectile skill
			spell = true, -- Spell type
		},
		constantStats = {
			{ "projectile_maximum_range_override", 120 },
		},
		stats = {
			"spell_minimum_base_fire_damage",
			"spell_maximum_base_fire_damage",
			"base_is_projectile",
			"projectile_uses_contact_position",
		},
		levels = {
			[1] = { 9, 13, statInterpolation = { 1, 1, }, actorLevel = 1, },
			[2] = { 12, 18, statInterpolation = { 1, 1, }, actorLevel = 3.4519999027252, },
```

The numbers at the start of a `levels` row line up with the first entries of `stats`. Here `spell_minimum_base_fire_damage` is 9 and `spell_maximum_base_fire_damage` is 13 at gem level 1. Stats without a number have a value of 1, which is how boolean stats such as `base_is_projectile` are stored. `constantStats` have the same value at every level.

Each number is interpolated according to the matching entry in `statInterpolation`:
* 1 uses the number as is. This is the most common interpolation.
* 2 interpolates linearly between gem levels by level requirement. No current skill uses it.
* 3 multiplies the number by the stat set's damage effectiveness at the row's `actorLevel`. The formula and code for this is in `calcLib.buildSkillInstanceStats`.

## Stat sets and skill parts
Skills with several components, such as a projectile and its explosion, use one stat set per component. The user picks the stat set in the Calcs tab ("Stat Set"), and each stat set has its own flags, stats and `statMap`. Use stat sets for all new skills.

The older `parts` table (`{ name = "Part name" }` entries selected through `{ type = "SkillPart", skillPart = 2 }` mod tags) is still supported by the calculations but no current skill uses it.

## Pre functions (preFuncs)
Some skills need character information before their damage can be calculated. A preFunc is a function in the skill, written after `#skill` in the template, that the calculations call with `activeSkill` and `output`. CalcOffence calls four of them:
* initialFunc runs before anything else in CalcOffence so special modifiers can be added.
* preSkillTypeFunc runs before the flag-specific calculations, for example to change how the chain count is calculated.
* preDamageFunc runs before the final damage passes. For example Bonestorm and Flameblast in `act_int.txt`.
* preDotFunc runs before damage over time is calculated.

## Adding skills
1. Copy the skill's stub from `SkillGemsExport.txt` into the matching template file (`act_str/dex/int`, `sup_str/dex/int`, `other`, `minion` or `spectre`). The stub already has one `#set` with `#flags auto` and `#mods` per stat set.
2. [Export the skills](../CONTRIBUTING.md#exporting-ggpk-data-from-path-of-exile) and check the inferred `baseFlags` in the exported data. Each inferred flag's comment says which rule set it. Add `#flags auto` exceptions only where the game or the calculated numbers disagree.
3. Map any stats that `SkillStatMap.lua` does not handle with a `statMap` in the stat set.
4. Add other directives or preFuncs if needed.
5. Export again.

## Adding minions
* Minions are defined in `src/Export/Minions/Minions.txt`, and spectres in `Spectres.txt`. Both are exported by `Scripts/minions.lua` into `src/Data`.
* `#monster monsterVariety [name] [extraSkill ...]` starts a minion. `monsterVariety` is the `Id` from `MonsterVarieties`, and `name` is the name used by `#minionList`. `#spectre monsterVariety [name]` does the same in `Spectres.txt`.
* `#limit modName` names the modifier that limits how many of the minion can be summoned, for example `ActiveZombieLimit`. `#mod`, `#skill` and `#flags` add modifiers, skills and flags to the minion.
* `#emit` writes the minion, like `#mods` does for a stat set.
* The summoning skill needs `#minionList` with the minion names before its `#skill`.
* Minion skills are added like any other skill, in `minion.txt`, or `spectre.txt` for spectres.
