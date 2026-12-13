# Other Active Gems (Warcry, Mark, Totem, Banner, …)

[← Back to index](../README.md)


42 gems with `gemType` in `Warcry`, `Blocking`, `Totem`, `Mark`, `Banner`, `Trigger`, `Command`, `Trap`, `Shapeshift`, `Meta`, `Link`, `Channelling`. Source: [`src/Data/Gems.lua`](../../src/Data/Gems.lua); the skill behaviour for each gem is in `src/Data/Skills/*.lua` under its `grantedEffectId`.

_Tier_ is the gem's tier in the game's gem-cutting progression. _Weapon requirement_ is shown only when the gem restricts it.

| Gem | Type | Attribute | Tier | Weapon requirement | Tags |
|---|---|---|---|---|---|
| Defiance Banner | Banner | Str/Dex | 8 | — | Buff, Persistent, AoE, Aura, Duration, Conditional |
| Dread Banner | Banner | Str/Dex | 14 | — | Buff, Persistent, AoE, Aura, Duration, Conditional |
| Liberator's Chariot | Banner | — | 0 | — | Attack, Melee, AoE, Physical, Duration, Channelling, Travel, Conditional |
| War Banner | Banner | Str/Dex | 4 | — | Buff, Persistent, AoE, Aura, Duration, Conditional |
| Parry | Blocking | — | 0 | — | Attack, Melee, AoE, Physical, Duration, Channelling |
| Parry | Blocking | — | 0 | One Hand Sword, Two Hand Sword | Attack, Sword, Melee, AoE, Physical, Duration, Channelling |
| Parry | Blocking | — | 0 | Dagger | Attack, Melee, AoE, Physical, Duration, Channelling |
| Parry | Blocking | — | 0 | One Hand Sword, Two Hand Sword | Attack, Sword, Melee, AoE, Physical, Duration, Channelling |
| Raise Shield | Blocking | — | 0 | Armoured Shield | Attack, Melee, AoE, Physical, Channelling |
| Redirection | Blocking | — | 0 | Quarterstaff | Attack, Melee, AoE, Physical, Duration, Channelling |
| Resonating Shield | Blocking | Str | 5 | Armoured Shield | Attack, Melee, AoE, Sustained, Physical, Channelling |
| Runic Reprieve | Blocking | — | 0 | — | Spell, Channelling |
| Shield Charge | Blocking | Str | 3 | Armoured Shield | Attack, Melee, AoE, Physical, Channelling, Travel |
| Runic Tempering | Channelling | — | 0 | — |  |
| Bolstered Bulwark | Command | — | 0 | — | AoE |
| Rapid Reposition | Command | — | 0 | — | AoE, Travel |
| Holyflame Link | Link | — | 0 | — | Spell, Buff, Fire, Duration |
| Assassin's Mark | Mark | — | 0 | — | Duration |
| Bloodhound's Mark | Mark | Dex | 9 | — | Attack, Trigger, AoE, Physical, Duration, Payoff |
| Freezing Mark | Mark | Dex/Int | 7 | — | Buff, Cold, Duration |
| Sniper's Mark | Mark | Dex | 7 | — | Duration |
| Voltaic Mark | Mark | Dex | 7 | — | Buff, Lightning, Duration |
| Animus Splinters | Meta | — | 0 | — |  |
| Demon Form | Shapeshift | — | 0 | — | Buff |
| Ancestral Warrior Totem | Totem | Str | 13 | One Hand Mace, Two Hand Mace | Attack, Melee, AoE, Duration, Conditional, Meta |
| Burning Effigy | Totem | Int | 0 | — | Spell, Projectile, AoE, Fire, Duration |
| Dark Effigy | Totem | Int | 9 | — | Spell, Projectile, AoE, Chaos, Duration |
| Izaro's Prototype | Totem | — | 0 | — | AoE, Duration, Nova |
| Mortar Cannon | Totem | Str/Dex | 11 | Crossbow | Grenade, Duration, Meta |
| Spell Totem | Totem | Str/Int | 7 | — | Spell, Duration, Conditional, Meta |
| Detonate | Trap | Dex/Int | 9 | — | Detonator |
| Blood Pool | Trigger | — | 0 | — | AoE, Physical, Duration |
| Suspend in Time | Trigger | — | 0 | — | AoE, Duration |
| Ancestral Cry | Warcry | Str | 13 | Any Melee Martial Weapon or Unarmed | Attack, Buff, Trigger, Melee, Slam, Projectile, AoE, Fire, Duration, Nova, Conditional |
| Arctic Howl | Warcry | Str/Int | 5 | Talisman | Shapeshift, Buff, Werewolf, AoE, Cold, Duration, Nova |
| Ferocious Roar | Warcry | Str/Int | 7 | Talisman | Shapeshift, Bear, AoE, Nova, Meta |
| Fervent Cry | Warcry | — | 0 | — | Command, AoE |
| Fortifying Cry | Warcry | Str | 9 | Armoured Shield | Attack, Trigger, Melee, AoE, Physical, Duration, Nova |
| Intimidate | Warcry | Str/Dex | 3 | — | Attack, Trigger, Melee, AoE, Nova |
| Lunar Blessing | Warcry | Str/Int | 13 | Talisman | Attack, Shapeshift, Buff, Werewolf, Trigger, AoE, Cold, Duration |
| Seismic Cry | Warcry | Str | 11 | — | AoE, Physical, Nova |
| Whispers of the Damned | Warcry | Dex/Int | 5 | — | AoE, Chaos, Duration, Nova |
