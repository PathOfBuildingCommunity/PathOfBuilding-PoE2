-- Path of Building
--
-- Module: Data
-- Contains static data used by other modules.
--

LoadModule("Data/Global")

local m_min = math.min
local m_max = math.max
local m_floor = math.floor
local t_insert = table.insert
local t_concat = table.concat

local skillTypes = {
	"act_str",
	"act_dex",
	"act_int",
	"other",
	"minion",
	"spectre",
	"sup_str",
	"sup_dex",
	"sup_int",
}
local itemTypes = {
	"axe",
	"bow",
	"claw",
	"coin",
	"crossbow",
	"dagger",
	"fishing",
	"flail",
	"focus",
	"mace",
	"spear",
	"staff",
	"sceptre",
	"sword",
	"talisman",
	"wand",
	"body",
	"gloves",
	"helmet",
	"boots",
	"shield",
	"quiver",
	"amulet",
	"ring",
	"belt",
	"jewel",
	"flask",
	"incursionlimb",
	"traptool",
}

local function makeSkillMod(modName, modType, modVal, flags, keywordFlags, ...)
	return {
		name = modName,
		type = modType,
		value = modVal,
		flags = flags or 0,
		keywordFlags = keywordFlags or 0,
		...
	}
end
local function makeFlagMod(modName, ...)
	return makeSkillMod(modName, "FLAG", true, 0, 0, ...)
end
local function makeSkillDataMod(dataKey, dataValue, ...)
	return makeSkillMod("SkillData", "LIST", { key = dataKey, value = dataValue }, 0, 0, ...)
end
local function processMod(grantedEffect, mod, statName)
	mod.source = grantedEffect.modSource
	if type(mod.value) == "table" and mod.value.mod then
		mod.value.mod.source = "Skill:"..grantedEffect.id
	end

	for _, tag in ipairs(mod) do
		if tag.type == "GlobalEffect" then
			grantedEffect.hasGlobalEffect = true
			break
		end
	end

	local notMinionStat = false
	for _, statStet in ipairs(grantedEffect.statSets) do
		if statStet.notMinionStat and statName and (grantedEffect.support or grantedEffect.skillTypes and grantedEffect.skillTypes[SkillType.Buff]) then
			for _, notMinionStatName in ipairs(statStet.notMinionStat) do
				if notMinionStatName == statName then
					notMinionStat = true
				end
			end
		end
	end
	if notMinionStat then
		t_insert(mod, { type = "ActorCondition", actor = "parent", neg = true })
	end
end

-----------------
-- Common Data --
-----------------

-- These are semi-structured
----------------------------------------
-- Everything not in a later category
-- Item mods & jewel data
-- Boss data, skills and minions
-- Remaining Item Data and uniques
----------------------------------------

data = { }

-- Misc data tables
local miscData = LoadModule("Data/Misc")
for k, v in pairs(miscData) do
	data[k] = v
end

---@class PowerStat
---@field stat? string stat ID
---@field label string A short description of the stat
---@field transform? fun(in: number|string): number|string A function to e.g. invert the value, if the stat represents something where lower is better
---@field combinedOffDef? boolean
---@field ignoreForNodes? boolean
---@field ignoreForItems? boolean
---@field reverseSort? boolean
---@field itemField string?
---@field requiresEHP? boolean Whether this stat requires effective health and maximum hit estimations
---@field description? string Human-readable explanation of what the stat represents
---@field isMinion? boolean True on generated Minion variants

---@type PowerStat[]
data.powerStatList = {
	{ stat=nil, label="Offence/Defence", combinedOffDef=true, ignoreForItems=true },
	{ stat=nil, label="Name", itemField="Name", ignoreForNodes=true, reverseSort=true, transform=function(value) return value:gsub("^The ","") end},
	{ stat="FullDPS", label="Full DPS", description="Total damage per second across your character and minions, including direct hits, damage over time, and triggered damage as PoB computes it." },
	{ stat="CombinedDPS", label="Combined DPS", description="Combined hit and damage-over-time DPS for your character, including ailments and other damage sources counted in the combined total." },
	{ stat="TotalDPS", label="Hit DPS", description="Direct hit damage per second from your skills before damage-over-time effects are added." },
	{ stat="WithImpaleDPS", label="Impale + Hit DPS", description="Hit damage per second including the additional damage contributed by Impale." },
	{ stat="AverageDamage", label="Average Hit", description="Average damage of a single hit before attack or cast speed is applied." },
	{ stat="Speed", label="Attack/Cast Speed", description="Attacks per second for attack skills, or casts per second for spell skills." },
	{ stat="TotalDot", label="DoT DPS", description="Damage per second from damage-over-time effects such as Bleed, Ignite, and Poison." },
	{ stat="BleedDPS", label="Bleed DPS", description="Damage per second from Bleed." },
	{ stat="IgniteDPS", label="Ignite DPS", description="Damage per second from Ignite." },
	{ stat="PoisonDPS", label="Poison DPS", description="Damage per second from Poison." },
	{ stat="Life", label="Life", description="Maximum Life pool available to absorb damage." },
	{ stat="LifeRegen", label="Life regen", description="Life recovered per second through regeneration." },
	{ stat="LifeLeechRateTotal", label="Life leech", description="Life recovered per second through leech, subject to leech rate caps." },
	{ stat="Armour", label="Armour", description="Armour defence value used to mitigate physical damage hits." },
	{ stat="Evasion", label="Evasion", description="Evasion rating used to avoid enemy attacks." },
	{ stat="EnergyShield", label="Energy Shield", description="Maximum Energy Shield pool that absorbs damage before Life." },
	{ stat="EnergyShieldRecoveryCap", label="Recoverable ES", description="Maximum Energy Shield that can be recovered by recharge or other recovery effects." },
	{ stat="EnergyShieldRegen", label="Energy Shield regen", description="Energy Shield recovered per second through regeneration." },
	{ stat="EnergyShieldLeechRateTotal", label="Energy Shield leech", description="Energy Shield recovered per second through leech, subject to leech rate caps." },
	{ stat="Mana", label="Mana", description="Maximum Mana pool used to pay skill costs and support reservations." },
	{ stat="ManaRegen", label="Mana regen", description="Mana recovered per second through regeneration." },
	{ stat="ManaLeechRateTotal", label="Mana leech", description="Mana recovered per second through leech, subject to leech rate caps." },
	{ stat="Ward", label="Runic Ward", description="Runic Ward value, which absorbs damage before Life and Energy Shield." },
	{ stat="Spirit", label="Spirit", description="Spirit resource used for persistent buffs, minions, and other reservations." },
	{ stat="Str", label="Strength", description="Strength attribute, which grants Life and supports Strength-based requirements." },
	{ stat="Dex", label="Dexterity", description="Dexterity attribute, which grants Evasion and supports Dexterity-based requirements." },
	{ stat="Int", label="Intelligence", description="Intelligence attribute, which grants Mana and supports Intelligence-based requirements." },
	{ stat="TotalAttr", label="Total Attributes", description="Sum of Strength, Dexterity, and Intelligence." },
	{ stat="MeleeAvoidChance", label="Melee avoid chance", description="Chance to avoid incoming melee attacks." },
	{ stat="SpellAvoidChance", label="Spell avoid chance", description="Chance to avoid incoming spells." },
	{ stat="ProjectileAvoidChance", label="Projectile avoid chance", description="Chance to avoid incoming projectile attacks." },
	{ stat="TotalEHP", label="Effective Hit Pool", requiresEHP=true, description="Effective Hit Pool: an estimate of total damage your defences can absorb across hit types, based on mitigated damage and maximum hit calculations." },
	{ stat="SecondMinimalMaximumHitTaken", label="Eff. Maximum Hit Taken", requiresEHP=true, description="Lowest maximum-hit-taken threshold across damage types, estimating the largest hit your character can survive." },
	{ stat="PhysicalMaximumHitTaken", label="Physical Max Hit", requiresEHP=true, description="Largest physical hit your defences can survive." },
	{ stat="LightningMaximumHitTaken", label="Lightning Max Hit", requiresEHP=true, description="Largest lightning hit your defences can survive." },
	{ stat="ColdMaximumHitTaken", label="Cold Max Hit", requiresEHP=true, description="Largest cold hit your defences can survive." },
	{ stat="FireMaximumHitTaken", label="Fire Max Hit", requiresEHP=true, description="Largest fire hit your defences can survive." },
	{ stat="ChaosMaximumHitTaken", label="Chaos Max Hit", requiresEHP=true, description="Largest chaos hit your defences can survive." },
	{ stat="PhysicalTakenHit", label="Taken Phys dmg", transform=function(value) return -value end, requiresEHP=true, description="Estimated physical damage taken from a representative hit." },
	{ stat="LightningTakenHit", label="Taken Lightning dmg", transform=function(value) return -value end, requiresEHP=true, description="Estimated lightning damage taken from a representative hit." },
	{ stat="ColdTakenHit", label="Taken Cold dmg", transform=function(value) return -value end, requiresEHP=true, description="Estimated cold damage taken from a representative hit." },
	{ stat="FireTakenHit", label="Taken Fire dmg", transform=function(value) return -value end, requiresEHP=true, description="Estimated fire damage taken from a representative hit." },
	{ stat="ChaosTakenHit", label="Taken Chaos dmg", transform=function(value) return -value end, requiresEHP=true, description="Estimated chaos damage taken from a representative hit." },
	{ stat="CritChance", label="Crit Chance", description="Chance for hits to be critical strikes." },
	{ stat="CritMultiplier", label="Crit Multiplier", description="Damage multiplier applied to critical strikes." },
	{ stat="BleedChance", label="Bleed Chance", description="Chance for hits to inflict Bleed." },
	{ stat="FreezeChance", label="Freeze Chance", description="Chance for hits to Freeze enemies." },
	{ stat="IgniteChance", label="Ignite Chance", description="Chance for hits to Ignite enemies." },
	{ stat="ShockChance", label="Shock Chance", description="Chance for hits to Shock enemies." },
	{ stat="EffectiveMovementSpeedMod", label="Move speed", description="Effective movement speed modifier, combining base movement speed and movement speed bonuses." },
	{ stat="LightRadiusMod", label="Light Radius", description="Light radius modifier that determines how far your character illuminates the area." },
	{ stat="BlockChance", label="Block Chance", description="Chance to block incoming attacks." },
	{ stat="SpellBlockChance", label="Spell Block Chance", description="Chance to block incoming spells." },
	{ stat="SpellSuppressionChance", label="Spell Suppression Chance", description="Chance to suppress incoming spell damage, reducing it when suppressed." },
	{ stat="EffectiveLootRarityMod", label="Rarity of Items found", description="Effective rarity of items found modifier, which affects the chance of finding rarer items." },
}

---@param output any Calc output
---@param statTable PowerStat Table with stats as in data.powerStatList
---@param skipTransform? boolean Whether the stat transform should be skipped. This is useful if you want to e.g. divide two less is better stats
---@return number
function data.powerStatList.GetFromOutput(output, statTable, skipTransform)
	local function getEntry()
		if statTable.stat == "FullDPS" then
			if output[statTable.stat] ~= nil then
				return output[statTable.stat] or 0
			end
			-- if the user doesn't have full dps, we default to adding the player and minion dps together
			return (output.CombinedDPS or 0) + (output.Minion and output.Minion.CombinedDPS or 0)
		end
		-- minion-only stats
		local minionStat = statTable.stat:match("^Minion(.+)")
		if minionStat then
			return output.Minion and output.Minion[minionStat] or 0
		end
		-- damage stats use a combination of player and minion dps
		local isDamageStat = statTable.stat == "AverageDamage" or statTable.stat == "TotalDot" or
			statTable.stat:match("DPS")
		if isDamageStat then
			return (output[statTable.stat] or 0) + (output.Minion and output.Minion[statTable.stat] or 0)
		end
		return output[statTable.stat] or 0
	end
	if statTable.transform and not skipTransform then
		return statTable.transform(getEntry())
	end
	return getEntry()
end
-- these stats don't exist on minions or generally don't exist on both player and minion
local minionNonApplicableStats = {
	AverageDamage = true,
	TotalDot = true,
	Str = true,
	Dex = true,
	Int = true,
	Spirit = true,
	EffectiveLootRarityMod = true,
	LightRadiusMod = true,
}
for i = 1, #data.powerStatList do
	local statEntry = data.powerStatList[i]
	if (not statEntry.stat) or statEntry.stat:match("DPS") or minionNonApplicableStats[statEntry.stat] then
		goto statContinue
	end
	local minionStat = copyTable(statEntry)
	minionStat.stat = "Minion" .. minionStat.stat
	minionStat.label = "Minion " .. minionStat.label
	minionStat.isMinion = true
	t_insert(data.powerStatList, minionStat)
	::statContinue::
end
data.misc = { -- magic numbers
	ServerTickTime = 0.033,
	ServerTickRate = 1 / 0.033,
	AccuracyPerDexBase = 6,
	LowPoolThreshold = 0.35,
	TemporalChainsEffectCap = 75,
	BuffExpirationSlowCap = 0.25,
	DamageReductionCap = data.characterConstants["maximum_physical_damage_reduction_%"],
	EnemyPhysicalDamageReductionCap = data.monsterConstants["maximum_physical_damage_reduction_%"],
	ResistFloor = -200,
	MaxResistCap = 90,
	EvadeChanceCap = data.gameConstants["DefaultMaxEvadeChancePercent"],
	DeflectionChanceCap = 95, -- maybe a gameConstant?
	DodgeChanceCap = 75,
	BlockChanceCap = 90,
	SuppressionChanceCap = 100,
	SuppressionEffect = 50,
	DeflectEffect = data.gameConstants["BasePercentDamageDeflected"],
	AvoidChanceCap = 75,
	AccuracyFalloffStart = 20,
	AccuracyFalloffEnd = 90,
	MaxAccuracyRangePenalty = -data.characterConstants["accuracy_rating_+%_final_at_max_distance_scaled"],
	ArmourRatio = 10,
	NegArmourDmgBonusCap = 100,
	ManaRegenBase = data.characterConstants["character_inherent_mana_regeneration_rate_per_minute_%"] / 60 / 100,
	EnergyShieldRechargeBase = data.characterConstants["energy_shield_recharge_rate_per_minute_%"] / 60 / 100,
	EnergyShieldRechargeDelay = 4,
	Transfiguration = 0.3,
	EnemyMaxResist = data.monsterConstants["base_maximum_all_resistances_%"],
	LeechBaseDuration = 1, -- in seconds
	LeechDmgCap = data.gameConstants["EffectiveMaxDamageForLeech"],
	DotDpsCap = 35791394, -- (2 ^ 31 - 1) / 60 (int max / 60 seconds)
	BleedPercentBase = data.gameConstants["BleedingHitDamagePercentPerMinute"] / 60 / 100,
	BleedDurationBase = data.gameConstants["BaseBleedingDuration"],
	PoisonPercentBase = data.gameConstants["PoisonHitDamagePercentPerMinute"] / 60 / 100,
	PoisonDurationBase = data.gameConstants["BasePoisonDuration"],
	IgnitePercentBase = data.gameConstants["IgniteHitDamagePercentPerMinute"] / 60 / 100,
	IgniteDurationBase = data.gameConstants["BaseIgniteDuration"],
	ImpaleStoredDamageBase = 0.1,
	TrapTriggerRadiusBase = 10,
	MineDetonationRadiusBase = 60,
	MineAuraRadiusBase = 35,
	SurroundedRadiusBase = 30,
	MinionRevivalTimeBase = data.characterConstants["global_resummon_time_ms"] / 1000,
	CompanionRevivalTimeBase = data.characterConstants["global_companion_resummon_time_ms"] / 1000,
	BrandAttachmentRangeBase = 30,
	ProjectileDistanceCap = 150,
	MinStunChanceNeeded = 20,
	StunBaseMult = 200,
	StunBaseDuration = data.characterConstants["stun_base_duration_override_ms"] / 1000,
	MinionBaseStunDuration = (data.monsterConstants["stun_base_duration_override_ms"] + data.playerMinionIntrinsicStats["stun_base_duration_override_ms"]) / 1000,
	MeleeStunMult = data.monsterConstants["melee_hit_damage_stun_multiplier_+%_final_from_ot"] / 100,
	PhysicalStunMult = data.monsterConstants["physical_hit_damage_stun_multiplier_+%_final_from_ot"] / 100,
	PlayerMovementSpeed = data.characterConstants["base_speed"],
	MaxEnemyLevel = 85,
	maxExperiencePenaltyFreeAreaLevel = 70,
	experiencePenaltyMultiplier = 0.06,
	-- Expected values to calculate EHP
	normalEnemyDPSMult = 1 / 4.40,
	stdBossDPSMult = 4 / 4.40,
	pinnacleBossDPSMult = 8 / 4.40,
	pinnacleBossPen = 15 / 5,
	uberBossDPSMult = 10 / 4.25,
	uberBossPen = 40 / 5,
	-- ehp helper function magic numbers
	ehpCalcSpeedUp = 8,
	-- max damage can be increased for more accuracy
	ehpCalcMaxDamage = 100000000,
	-- max iterations can be increased for more accuracy this should be perfectly accurate unless it runs out of iterations and so high eHP values will be underestimated.
	ehpCalcMaxIterationsToCalc = 50,
	-- more iterations would reduce the cases where max hit would result in overkill damage or leave some life.
	maxHitSmoothingPasses = 8,
	-- maximum increase for stat weights, only used in trader for now.
	maxStatIncrease = 2, -- 100% increased
	-- PvP scaling used for hogm
	PvpElemental1 = 0.55,
	PvpElemental2 = 150,
	PvpNonElemental1 = 0.57,
	PvpNonElemental2 = 90,
	SpectreBeastDamageFixup = 1.25 -- 25% more damage server side mod added in 0.3
}

data.skillColorMap = { colorCodes.STRENGTH, colorCodes.DEXTERITY, colorCodes.INTELLIGENCE, colorCodes.NORMAL }

do
	---@param areaLevel number
	---@return number
	local function effectiveMonsterLevel(areaLevel)
		--- Areas with area level above a certain penalty-free level are considered to have
		--- a scaling lower effective monster level for experience penalty calculations.
		if areaLevel <= data.misc.maxExperiencePenaltyFreeAreaLevel then
			return areaLevel
		end
		return areaLevel - triangular(areaLevel - data.misc.maxExperiencePenaltyFreeAreaLevel) * data.misc.experiencePenaltyMultiplier
	end

	---@type table<number, number>
	data.monsterExperienceLevelMap = {}
	-- to max enemy level + 2 to keep functionality the same
	for i = 1, (data.misc.MaxEnemyLevel + 2) do
		data.monsterExperienceLevelMap[i] = effectiveMonsterLevel(i)
	end
end

data.cursePriority = {
	["Temporal Chains"] = 1, -- Despair and Elemental Weakness override Temporal Chains.
	["Enfeeble"] = 2, -- Elemental Weakness and Vulnerability override Enfeeble.
	["Vulnerability"] = 3, -- Despair and Elemental Weakness override Vulnerability. Vulnerability was reworked in 3.1.0.
	["Elemental Weakness"] = 4, -- Despair and Flammability override Elemental Weakness.
	["Flammability"] = 5, -- Frostbite overrides Flammability.
	["Frostbite"] = 6, -- Conductivity overrides Frostbite.
	["Conductivity"] = 7,
	["Despair"] = 8, -- Despair was created in 3.1.0.
	["Punishment"] = 9, -- Punishment was reworked in 3.12.0.
	["Warlord's Mark"] = 10,
	["Assassin's Mark"] = 11,
	["Sniper's Mark"] = 12,
	["Poacher's Mark"] = 13,
	["SocketPriorityBase"] = 100,
	["Weapon 1"] = 1000,
	["Amulet"] = 2000,
	["Helmet"] = 3000,
	["Weapon 2"] = 4000,
	["Body Armour"] = 5000,
	["Gloves"] = 6000,
	["Boots"] = 7000,
	["Ring 1"] = 8000,
	["Ring 2"] = 9000,
	["Ring 3"] = 10000,
	["CurseFromEquipment"] = 11000,
	["CurseFromAura"] = 20000,
}

---@type string[] @List of all keystones not exclusive to timeless jewels.
data.keystones = {
	"Acrobatics",
	"Ancestral Bond",
	"Avatar of Fire",
	"Blackflame Covenant",
	"Blood Magic",
	"Bulwark",
	"Chaos Inoculation",
	"Conduit",
	"Crimson Assault",
	"Dance with Death",
	"Eldritch Battery",
	"Elemental Equilibrium",
	"Eternal Youth",
	"Giant's Blood",
	"Glancing Blows",
	"Heartstopper",
	"Hollow Palm Technique",
	"Iron Reflexes",
	"Lord of the Wilds",
	"Mind Over Matter",
	"Necromantic Talisman",
	"Oasis",
	"Pain Attunement",
	"Primal Hunger",
	"Resolute Technique",
	"Resonance",
	"Ritual Cadence",
	"Scarred Faith",
	"Trarthan Ingenuity",
	"Trusted Kinship",
	"Unwavering Stance",
	"Vaal Pact",
	"Walker of the Wilds",
	"Whispers of Doom",
	"Wildsurge Incantation",
	"Zealot's Oath",
}

data.ailmentTypeList = { "Bleed", "Poison", "Ignite", "Chill", "Freeze", "Shock" }
data.elementalAilmentTypeList = { "Ignite", "Chill", "Freeze", "Shock" }
data.nonDamagingAilmentTypeList = { "Chill", "Freeze", "Shock" }
data.nonElementalAilmentTypeList = { "Bleed", "Poison" }

data.nonDamagingAilment = {
	["Chill"] = { associatedType = "Cold", alt = false, default = 30, min = 30, max = data.gameConstants["ChillMaxEffect"], precision = 0, duration = data.gameConstants["BaseChillDuration"] },
	["Freeze"] = { associatedType = "Cold", alt = false, default = nil, min = 0.3, max = 3, precision = 2, duration = data.gameConstants["FreezeDuration"] },
	["Shock"] = { associatedType = "Lightning", alt = false, default = data.gameConstants["BaseShockMagnitude"], min = data.gameConstants["BaseShockMagnitude"], max = 100, precision = 0, duration = data.gameConstants["BaseShockDuration"] },
}

data.buildupTypes = {
		["Electrocute"] = {
			["ScalesFrom"] = {
			}
		},
		["Freeze"] = {
			["ScalesFrom"] = {
				["Cold"] = true,
			}
		},
		["HeavyStun"] = {
			["ScalesFrom"] = {
				["Physical"] = true,
				["Fire"] = true,
				["Cold"] = true,
				["Lightning"] = true,
				["Chaos"] = true,
			}
		},
		["Pin"] = {
			["ScalesFrom"] = {
			}
		},
}

data.defaultAilmentDamageTypes = {
		-- damaging
		["Bleed"] = {
			["ScalesFrom"] = {
				["Physical"] = true,
			},
			["DamageType"] = "Physical",
		},
		["Poison"] = {
			["ScalesFrom"] = {
				["Physical"] = true,
				["Chaos"] = true,
			},
			["DamageType"] = "Chaos",
		},
		["Ignite"] = {
			["ScalesFrom"] = {
				["Fire"] = true,
			},
			["DamageType"] = "Fire",
		},
		-- non-damaging
		["Shock"] = {
			["ScalesFrom"] = {
				["Lightning"] = true,
			}
		},
		["Chill"] = {
			["ScalesFrom"] = {
				["Cold"] = true,
			}
		},
	}

-- Used in ModStoreClass:ScaleAddMod(...) to identify high precision modifiers
data.defaultHighPrecision = 1
data.modScalability = LoadModule("Data/ModScalability")
data.highPrecisionMods = {
	["CritChance"] = {
		["BASE"] = 2,
	},
	["SelfCritChance"] = {
		["BASE"] = 2,
	},
	["LifeRegenPercent"] = {
		["BASE"] = 2,
	},
	["ManaRegenPercent"] = {
		["BASE"] = 2,
	},
	["EnergyShieldRegenPercent"] = {
		["BASE"] = 2,
	},
	["WardRegenPercent"] = {
		["BASE"] = 2,
	},
	["LifeRegen"] = {
		["BASE"] = 1,
	},
	["ManaRegen"] = {
		["BASE"] = 1,
	},
	["EnergyShieldRegen"] = {
		["BASE"] = 1,
	},
	["WardRegen"] = {
		["BASE"] = 1,
	},
	["RageRegen"] = {
		["BASE"] = 1,
	},
	["LifeDegenPercent"] = {
		["BASE"] = 2,
	},
	["ManaDegenPercent"] = {
		["BASE"] = 2,
	},
	["EnergyShieldDegenPercent"] = {
		["BASE"] = 2,
	},
	["LifeDegen"] = {
		["BASE"] = 1,
	},
	["ManaDegen"] = {
		["BASE"] = 1,
	},
	["EnergyShieldDegen"] = {
		["BASE"] = 1,
	},
	["DamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["PhysicalDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["ElementalDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["FireDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["ColdDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["LightningDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["ChaosDamageLifeLeech"] = {
		["BASE"] = 2,
	},
	["DamageManaLeech"] = {
		["BASE"] = 2,
	},
	["PhysicalDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["ElementalDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["FireDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["ColdDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["LightningDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["ChaosDamageManaLeech"] = {
		["BASE"] = 2,
	},
	["DamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["PhysicalDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["ElementalDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["FireDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["ColdDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["LightningDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["ChaosDamageEnergyShieldLeech"] = {
		["BASE"] = 2,
	},
	["SupportManaMultiplier"] = {
		["MORE"] = 4,
	},
	["ReservationMultiplier"] = {
		["MORE"] = 4,
	},
}

data.weaponTypeInfo = {
	["None"] = { oneHand = true, melee = true, flag = "Unarmed" },
	["Bow"] = { oneHand = false, melee = false, flag = "Bow" },
	["Crossbow"] = { oneHand = false, melee = false, flag = "Crossbow" },
	["Claw"] = { oneHand = true, melee = true, flag = "Claw" },
	["Dagger"] = { oneHand = true, melee = true, flag = "Dagger" },
	["Spear"] = { oneHand = true, melee = true, flag = "Spear" },
	["Flail"] = { oneHand = true, melee = true, flag = "Flail" },
	["Trap"] = { oneHand = false, melee = false, flag = "Trap" },
	["Staff"] = { oneHand = false, melee = true, flag = "Staff", label = "Quarterstaff" },
	["Warstaff"] = { oneHand = false, melee = true, flag = "Warstaff" },
	["Wand"] = { oneHand = true, melee = false, flag = "Wand" },
	["One Hand Axe"] = { oneHand = true, melee = true, flag = "Axe" },
	["One Hand Mace"] = { oneHand = true, melee = true, flag = "Mace" },
	["One Hand Sword"] = { oneHand = true, melee = true, flag = "Sword" },
	["Thrusting One Hand Sword"] = { oneHand = true, melee = true, flag = "Sword", label = "One Hand Sword" },
	["Fishing Rod"] = { oneHand = false, melee = true, flag = "Fishing" },
	["Two Hand Axe"] = { oneHand = false, melee = true, flag = "Axe" },
	["Two Hand Mace"] = { oneHand = false, melee = true, flag = "Mace" },
	["Two Hand Sword"] = { oneHand = false, melee = true, flag = "Sword" },
	["Talisman"] = { oneHand = false, melee = true, flag = "Talisman" },
}
data.unarmedWeaponData = {
	[0] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 6 }, -- Scion
	[1] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Witch
	[2] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Ranger
	[3] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 6 }, -- Duelist
	[4] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Shadow
	[6] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 8 }, -- Warrior
	[7] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Sorceress
	[8] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Huntress
	[9] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 6 }, -- Mercenary
	[10] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 5 }, -- Monk
	[11] = { type = "None", AttackRate = 1.65, CritChance = data.characterConstants["unarmed_base_critical_strike_chance"] / 100, PhysicalMin = 2, PhysicalMax = 6 }, -- Druid
}

data.setJewelRadiiGlobally = function(treeVersion)
	local tMajor, tMinor = treeVersion:match("(%d+)_(%d+)")
	tMajor, tMinor = tonumber(tMajor), tonumber(tMinor)

	local sMajor, sMinor = nil, nil

	for version, _ in pairs(data.jewelRadii) do
		local jMajor, jMinor = version:match("(%d+)_(%d+)")
		jMajor, jMinor = tonumber(jMajor), tonumber(jMinor)

		if (jMajor < tMajor) or (jMajor == tMajor and jMinor <= tMinor) then
			if not sMajor or (jMajor > sMajor) or (jMajor == sMajor and jMinor > sMinor) then
				sMajor, sMinor = jMajor, jMinor
			end
		end
	end
	data.jewelRadius = data.jewelRadii[sMajor.."_"..sMinor]

	local maxJewelRadius = 0
	for _, radiusInfo in ipairs(data.jewelRadius) do
		radiusInfo.outerSquared = radiusInfo.outer * radiusInfo.outer * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * data.gameConstants["PassiveTreeJewelDistanceMultiplier"]
		radiusInfo.innerSquared = radiusInfo.inner * radiusInfo.inner * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * data.gameConstants["PassiveTreeJewelDistanceMultiplier"]

		if radiusInfo.outer > maxJewelRadius then
			maxJewelRadius = radiusInfo.outer * data.gameConstants["PassiveTreeJewelDistanceMultiplier"]
		end
	end
	data.maxJewelRadius = maxJewelRadius
end

data.jewelRadii = {
	["0_1"] = {
		{ inner = 0, outer = 1000, col = "^xBB6600", label = "Small" },
		{ inner = 0, outer = 1150, col = "^x66FFCC", label = "Medium" },
		{ inner = 0, outer = 1300, col = "^x2222CC", label = "Large" },
		{ inner = 0, outer = 1500, col = "^xC100FF", label = "Very Large" },

		{ inner = 650, outer = 950, col = "^xD35400", label = "Variable" },
		{ inner = 800, outer = 1100, col = "^x66FFCC", label = "Variable" },
		{ inner = 950, outer = 1250, col = "^x2222CC", label = "Variable" },
		{ inner = 1100, outer = 1400, col = "^xC100FF", label = "Variable" },
		{ inner = 1250, outer = 1550, col = "^x0B9300", label = "Variable" },
		{ inner = 1400, outer = 1700, col = "^xFFCC00", label = "Variable" },
		{ inner = 1650, outer = 1950, col = "^xFF6600", label = "Variable" },
		{ inner = 1800, outer = 2100, col = "^x0099FF", label = "Variable" },

		-- Baryanic Leylines (Disciple of Varashta): non-unique Time-Lost radius +40%
		-- `increased` keeps these out of the radius previews unless the jewel is upgraded
		{ inner = 0, outer = 1400, col = "^xBB6600", label = "Increased Small", increased = true },
		{ inner = 0, outer = 1610, col = "^x66FFCC", label = "Increased Medium", increased = true },
		{ inner = 0, outer = 1820, col = "^x2222CC", label = "Increased Large", increased = true },
		{ inner = 0, outer = 2100, col = "^xC100FF", label = "Increased Very Large", increased = true },
	}
}

-- Maps a base Time-Lost Jewel radius index to the upgraded index granted by
-- "Non-Unique Time-Lost Jewels have X% increased radius" effects. Keyed by
-- percentage so additional tiers can be added later.
data.nonUniqueTimeLostJewelRadiusUpgrades = {
	[40] = { [1] = 13, [2] = 14, [3] = 15, [4] = 16 },
}

-- Returns the radius index that should be used for a non-unique Time-Lost Jewel
-- given the base index and the total "% increased radius" value in effect.
-- Picks the largest supported tier at or below upgradePct; returns baseIndex
-- unchanged when no tier applies.
function data.resolveTimeLostRadiusIndex(baseIndex, upgradePct)
	if not baseIndex or not upgradePct or upgradePct <= 0 then
		return baseIndex
	end
	local bestPct
	for pct, map in pairs(data.nonUniqueTimeLostJewelRadiusUpgrades) do
		if pct <= upgradePct and map[baseIndex] and (not bestPct or pct > bestPct) then
			bestPct = pct
		end
	end
	if bestPct then
		return data.nonUniqueTimeLostJewelRadiusUpgrades[bestPct][baseIndex]
	end
	return baseIndex
end

data.jewelRadius = data.setJewelRadiiGlobally(latestTreeVersion)

-- Stat descriptions
data.describeStats = LoadModule("Modules/StatDescriber")

-- Load item modifiers
data.itemMods = {
	Item = LoadModule("Data/ModItem"),
	Flask = LoadModule("Data/ModFlask"),
	Charm = LoadModule("Data/ModCharm"),
	["Prospero's Coin"] = LoadModule("Data/ModAssassinCoin"),
	IncursionLimb = LoadModule("Data/ModIncursionLimb"),
	Jewel = LoadModule("Data/ModJewel"),
	Corruption = LoadModule("Data/ModCorrupted"),
	Runes = LoadModule("Data/ModRunes"),
	Exclusive = LoadModule("Data/ModItemExclusive"),
	Desecrated = LoadModule("Data/ModVeiled")
}

-- update JewelRadius affixes for Time-Lost jewels
do
	for _, key in ipairs({ "Jewel", "Desecrated" }) do
		for index, value in pairs(data.itemMods[key]) do
			if (index:find("JewelRadius") or index:find("AbyssModRadiusJewel")) and value.nodeType and value[1] then
				if value.nodeType == 1 then
					value[1] = "Small Passive Skills in Radius also grant " .. value[1]
				elseif value.nodeType == 2 then
					value[1] = "Notable Passive Skills in Radius also grant " .. value[1]
				end
			end
		end
	end
end

data.essences = LoadModule("Data/Essence")
data.emotions = LoadModule("Data/LiquidEmotions")
data.costs = LoadModule("Data/Costs")
data.buildFileInventorySlotMap = LoadModule("Data/InventorySlots")
do
	local map = { }
	for i, value in ipairs(data.costs) do
		map[value.Resource] = i
	end
	setmetatable(data.costs, { __index = function(t, k) return t[map[k]] end })
end
data.mapMods = LoadModule("Data/ModMap")

-- Manually seeded modifier tag against item slot table for Mastery Item Condition based modifiers
-- Data is informed by getTagBasedModifiers() located in Item.lua
data.itemTagSpecial = {
	["life"] = {
		["body armour"] = {
			-- Keystone
			"Blood Magic",
			"Eternal Youth",
			"Ghost Reaver",
			"Mind Over Matter",
			"The Agnostic",
			"Vaal Pact",
			"Zealot's Oath",
			-- Special Cases
			"^Cannot Leech$",
		},
	},
	["evasion"] = {
		["ring"] = {
			-- Delve
			"chance to Evade",
			-- Unique
			"Cannot Evade",
		},
	},
}
data.itemTagSpecialExclusionPattern = {
	["life"] = {
		["amulet"] = {
			"lower Life on Hit", -- The Eternal Struggle
			"your Spectres' Life", -- The Jinxed Juju
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["body armour"] = {
			"Life as Physical Damage",
			"Life as Extra Maximum Energy Shield",
			"maximum Life as Fire Damage",
			"when on Full Life",
			"when on Low Life",
			"Gain Maximum Life instead of Maximum Energy Shield",
			"^Socketed Gems are Supported by Level",
			"^Allocates",
		},
		["boots"] = {
			"Enemy's Life", -- Legacy of Fury
			"^Enemies Cannot Leech Life", -- Sin Trek
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["belt"] = {
			"Life as Extra Maximum Energy Shield", -- Soul Tether
			"Life Recovery from Flasks", -- The Druggery
			"Life Flasks gain", -- The Druggery
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["gloves"] = {
			"maximum Life as Physical Damage", -- Haemophilia
			"Traps Cost Life", -- Slavedriver's Hand
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["helmet"] = {
			"Recouped as Life", -- Flame Exarch
			"Life when you Suppress", -- Elevore
			"Leech when on Low Life", -- Deidbell
			"while no Life is Reserved", -- Malachai's Awakening
			"^Socketed Gems are Supported by Level", -- Shako
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["ring 1"] = {
			"Energy Shield instead of Life", -- Valyrium
			"increased Damage while Leeching Life", -- Synthesis Implicit
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["ring 2"] = {
			"Energy Shield instead of Life", -- Valyrium
			"increased Damage while Leeching Life", -- Synthesis Implicit
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		},
		["weapon 1"] = {
			"^Socketed Gems are Supported by Level", -- Hiltless, etc
			"maximum Life as Chaos Damage", -- Obliteration
			"total Maximum Life and Energy Shield as Fire Damage", -- Oni-Goroshi
			"Life as Physical Damage", -- Crucible/Synthesis
			"maximum Life as Fire Damage", -- Crucible
			"when on Full Life",
			"when on Low Life",
			"^Allocates",

		},
		["weapon 2"] = {
			"maximum Life as Chaos Damage", -- Obliteration
			"^Socketed Gems Cost and Reserve Life", -- Prism Guardian
			"increased Damage while Leeching Life", -- Synthesis Implicit ~ Quivers
			"Life as Physical Damage", -- Crucible/Synthesis
			"maximum Life as Fire Damage", -- Crucible
			"when on Full Life",
			"when on Low Life",
			"^Allocates",
		}
	},
	["evasion"] = {
		["ring"] = {
		},
	},
}

-- Load bosses
do
	---@class BossData
	data.bosses = LoadModule("Data/Bosses")

	local count, uberCount = 0, 0
	local armourTotal, evasionTotal = 0, 0
	local uberArmourTotal, uberEvasionTotal = 0, 0

	for _, boss in pairs(data.bosses) do
		if boss.isUber then
			uberCount = uberCount + 1
			uberArmourTotal = uberArmourTotal + boss.armourMult
			uberEvasionTotal = uberEvasionTotal + boss.evasionMult
		end
		count = count + 1
		armourTotal = armourTotal + boss.armourMult
		evasionTotal = evasionTotal + boss.evasionMult
	end

	data.bossStats = {
		PinnacleArmourMean = 100 + armourTotal / count,
		PinnacleEvasionMean = 100 + evasionTotal / count,
		UberArmourMean = 100 + uberArmourTotal / uberCount,
		UberEvasionMean = 100 + uberEvasionTotal / uberCount
	}

	local bossSkillData     = LoadModule("Data/BossSkills")
	data.bossSkills         = bossSkillData.bossSkills
	data.bossSkillsList     = bossSkillData.bossSkillsList
	data.enemyIsBossTooltip = [[Bosses' damage is monster damage scaled to an average damage of their attacks
This is divided by 4.40 to represent 4 damage types + some (40% as much) ^xD02090chaos
^7Fill in the exact damage numbers if more precision is needed

Bosses' armour and evasion multiplier are calculated using the average of the boss type

Standard Boss adds the following modifiers:
	+30% to enemy Elemental Resistances
	^7]]..tostring(m_floor(data.misc.stdBossDPSMult * 100))..[[% of monster Damage of each type
	]]..tostring(m_floor(data.misc.stdBossDPSMult * 4.4 * 100))..[[% of monster Damage total

Guardian / Pinnacle Boss adds the following modifiers:
	+50% to enemy Elemental Resistances
	^7]]..tostring(m_floor(data.bossStats.PinnacleArmourMean))..[[% of monster Armour
	]]..tostring(m_floor(data.bossStats.PinnacleEvasionMean))..[[% of monster ^x33FF77Evasion
	^7]]..tostring(m_floor(data.misc.pinnacleBossDPSMult * 100))..[[% of monster Damage of each type
	]]..tostring(m_floor(data.misc.pinnacleBossDPSMult * 4.4 * 100))..[[% of monster Damage total
	]]..tostring(data.misc.pinnacleBossPen)..[[% penetration

Uber Pinnacle Boss adds the following modifiers:
	+50% to enemy Elemental Resistances
	^7]]..tostring(m_floor(data.bossStats.UberArmourMean))..[[% of monster Armour
	]]..tostring(m_floor(data.bossStats.UberEvasionMean))..[[% of monster ^x33FF77Evasion
	^770% less to enemy Damage taken
	]]..tostring(m_floor(data.misc.uberBossDPSMult * 100))..[[% of monster Damage of each type
	]]..tostring(m_floor(data.misc.uberBossDPSMult * 4.25 * 100))..[[% of monster Damage total
	]]..tostring(data.misc.uberBossPen)..[[% penetration]]
end

-- Load skills
data.skills = { }
data.skillStatMap = LoadModule("Data/SkillStatMap")(makeSkillMod, makeFlagMod, makeSkillDataMod)
data.skillStatMapMeta = {
	__index = function(t, key)
		local map = data.skillStatMap[key]
		if map then
			map = copyTable(map)
			t[key] = map
			for _, mod in ipairs(map) do
				processMod(t._grantedEffect, mod, key)
			end
			return map
		end
	end
}
for _, type in pairs(skillTypes) do
	LoadModule("Data/Skills/" .. type)(data.skills, makeSkillMod, makeFlagMod, makeSkillDataMod)
end
for skillId, grantedEffect in pairs(data.skills) do
	-- Supports granting both an Attack and a Spell version of a skill, e.g. "Mana Flare (<<support_context_spell>>)"
	local name, context = grantedEffect.name:match("^(.-)%s*%(<<support_context_(%a+)>>%)$")
	if name then
		grantedEffect.name = name
		grantedEffect.supportContext = context
	end
	grantedEffect.name = sanitiseText(grantedEffect.name)
	grantedEffect.id = skillId
	grantedEffect.modSource = "Skill:"..skillId
	grantedEffect.statSets = grantedEffect.statSets or {}
	-- Add sources for skill mods, and check for global effects
	for _, skillPart in pairs(tableConcat({grantedEffect}, grantedEffect.statSets)) do
		for _, list in pairs({skillPart.baseMods, skillPart.qualityMods, skillPart.levelMods}) do
			for _, mod in pairs(list) do
				if mod.name then
					processMod(grantedEffect, mod)
				else
					for _, mod in ipairs(mod) do
						processMod(grantedEffect, mod)
					end
				end
			end
		end
	end
	-- Install stat map metatable
	for _, statSet in pairs(tableConcat({grantedEffect}, grantedEffect.statSets)) do
		statSet.statMap = statSet.statMap or { }
		setmetatable(statSet.statMap, data.skillStatMapMeta)
		statSet.statMap._grantedEffect = grantedEffect
		for name, map in pairs(statSet.statMap) do
			-- Some mods need different scalars for different stats, but the same value.  Putting them in a group allows this
			for _, modOrGroup in ipairs(map) do
				if modOrGroup.name then
					processMod(grantedEffect, modOrGroup, name)
				else
					for _, mod in ipairs(modOrGroup) do
						processMod(grantedEffect, mod, name)
					end
				end
			end
		end
	end
end

-- Load gems
data.gems = LoadModule("Data/Gems")
data.characterMeleeSkills = LoadModule("Data/CharacterMeleeSkills")
data.assets = LoadModule("Data/Assets")
data.skillAssets = LoadModule("Data/Skills/SkillAssets")
data.gemForSkill = { }
data.gemForBaseName = { }
data.gemsByGameId = { }
data.gemNameForModSource = { }
-- Lookup table - [Gem.grantedEffectId] = VaalGemId
data.gemGrantedEffectIdForVaalGemId = { }
data.gemVaalGemIdForBaseGemId = { }
local function setupGem(gem, gemId)
	gem.id = gemId
	gem.grantedEffect = data.skills[gem.grantedEffectId]
	data.gemForSkill[gem.grantedEffect] = gemId
	data.gemsByGameId[gem.gameId] = data.gemsByGameId[gem.gameId] or {}
	data.gemsByGameId[gem.gameId][gem.variantId] = gem
	data.gemNameForModSource[gem.grantedEffect.modSource] = gem.name
	-- Unique items' own triggered versions of skill gems share the gem's name
	gem.uniqueTriggered = gem.grantedEffect.fromItem and gem.grantedEffect.skillTypes[SkillType.InbuiltTrigger] or nil
	local baseName = gem.name
	if gem.grantedEffect.support and gem.grantedEffectId ~= "SupportBarrage" then
		baseName = baseName .. " Support"
	end
	if not gem.uniqueTriggered then
		data.gemForBaseName[baseName:lower()] = gemId
		-- Hybrid gems (e.g. Vaal gems) use the display name of the active skill e.g. Vaal Summon Skeletons of Sorcery
		if gem.baseTypeName and gem.baseTypeName ~= baseName then
			data.gemForBaseName[gem.baseTypeName:lower()] = gemId
		end
	end
	gem.additionalGrantedEffects = {}
	gem.grantedEffectList = {
		gem.grantedEffect,
	}
	local i = 1
	while gem["additionalGrantedEffectId"..i] do
		local abilityId = gem["additionalGrantedEffectId"..i]
		local skill = data.skills[abilityId]

		-- temporary fix. should actually have the command ability name, but it
		-- is difficult to match currently
		if skill and skill.name == "Command: {0} " then
			skill.name = "Command"
		end

		table.insert(gem.grantedEffectList, skill)
		table.insert(gem.additionalGrantedEffects, skill)
		i = i + 1
	end
	--handle Barbs
	if gem.name:sub(1, 7) == "Barbs I" then -- also covers Barbs II and Barbs III
		local additionalGrantedEffectId = "TriggeredBarbsPlayer"
		if gem.name == "Barbs II" then
			additionalGrantedEffectId = additionalGrantedEffectId .. "Two"
		else
			if gem.name == "Barbs III" then
				additionalGrantedEffectId = additionalGrantedEffectId .. "Three"
			end
		end
		gem["additionalGrantedEffectId"..i] = additionalGrantedEffectId
		table.insert(gem.grantedEffectList, data.skills[gem["additionalGrantedEffectId"..i]])
		table.insert(gem.additionalGrantedEffects, data.skills[gem["additionalGrantedEffectId"..i]])
		i = i + 1
	end
	if gem.grantedEffectDisplayOrder then
		local tempTable = {}
		local used = {}
		for i, order in ipairs(gem.grantedEffectDisplayOrder) do
			local index = order + 1
			if gem.grantedEffectList[index] and not used[index] then
				tempTable[i] = gem.grantedEffectList[index]
				used[index] = true
			else
				tempTable[i] = gem.grantedEffectList[i]
				used[i] = true
			end
		end
		for i, effect in ipairs(gem.grantedEffectList) do
			if not used[i] then
				table.insert(tempTable, effect)
			end
		end
		gem.grantedEffectList = tempTable
	end
	gem.naturalMaxLevel = gem.naturalMaxLevel or (#gem.grantedEffect.levels > 20 and #gem.grantedEffect.levels - 20) or (gem.grantedEffect.levels[3][1] and 3) or 1
end

local toAddGems = { }
for gemId, gem in pairs(data.gems) do
  gem.name = sanitiseText(gem.name)
  setupGem(gem, gemId)
	if gem.vaalGem then
		data.gemGrantedEffectIdForVaalGemId[gem.secondaryGrantedEffectId] = gemId
		for otherGemId, otherGem in pairs(data.gems) do
			if otherGem.grantedEffectId == gem.secondaryGrantedEffectId then
				data.gemVaalGemIdForBaseGemId[gemId] = otherGemId
				break
			end
		end
	end
end
for id, gem in pairs(toAddGems) do
    data.gems[id] = gem
end

-- Resolve exported default-attack gem IDs once. Keep missing entries as false so
-- later entries are still processed when a skill is not implemented yet.
local function gemByGameId(gameId)
	local variants = data.gemsByGameId[gameId]
	return variants and variants[next(variants)] or false
end
local weaponPairSkills = { }
for _, offHandSkills in pairs(data.characterMeleeSkills) do
	for _, gems in pairs(offHandSkills) do
		for index, gameId in ipairs(gems) do
			weaponPairSkills[gameId] = true
			gems[index] = gemByGameId(gameId)
		end
	end
end

data.characterSkillDisplayMods = { }
for itemType, skills in pairs(LoadModule("Data/CharacterSkillDisplayMods")) do
	data.characterSkillDisplayMods[itemType] = { }
	for line, display in pairs(skills) do
		data.characterSkillDisplayMods[itemType][line:lower()] = display
		display.gem = gemByGameId(display.gameId)
		display.fromWeaponPair = weaponPairSkills[display.gameId]
	end
end

-- Load minions
data.minions = LoadModule("Data/Minions")(makeSkillMod, makeFlagMod)
data.spectres = LoadModule("Data/Spectres")(makeSkillMod, makeFlagMod)
for name, spectre in pairs(data.spectres) do
	spectre.limit = "ActiveSpectreLimit"
	data.minions[name] = spectre
end
for _, minion in pairs(data.minions) do
	for _, mod in ipairs(minion.modList) do
		mod.source = "Minion:"..minion.name
	end
end
data.printMissingMinionSkills = function()
	local missing = { }
	for _, minion in pairs(data.minions) do
		for _, skillId in ipairs(minion.skillList) do
			if not data.skills[skillId] and not missing[skillId] then
				--ConPrintf("'%s' missing skill '%s'", minion.name, skillId)
				missing[skillId] = true
			end
		end
	end
end

data.runeforgingCrafts = require("Data.VerisiumCrafts")
-- Item bases, keyed by GGG base type Id
---@type table<string, table>
data.itemBases = { }
for _, type in pairs(itemTypes) do
	LoadModule("Data/Bases/" .. type)(data.itemBases)
end
-- Bases sharing a display name, best default first
---@type table<string, table[]>
data.itemBasesByName = { }
for id, base in pairs(data.itemBases) do
	base.id = id
	base.implicitLines = { }
	for line in (base.implicit or ""):gmatch("[^\n]+") do
		table.insert(base.implicitLines, line)
	end
	data.itemBasesByName[base.name] = data.itemBasesByName[base.name] or { }
	table.insert(data.itemBasesByName[base.name], base)
end
for _, list in pairs(data.itemBasesByName) do
	table.sort(list, function(a, b)
		if not a.hidden ~= not b.hidden then
			return not a.hidden
		end
		if (a.req.level or 1) ~= (b.req.level or 1) then
			return (a.req.level or 1) < (b.req.level or 1)
		end
		return a.id < b.id
	end)
end

-- Returns the default (first) base for a display name
function data.getItemBase(name)
	local list = name and (data.itemBasesByName[name] or data.itemBasesByName[name:gsub(" %(.+%)$", "")])
	return list and list[1]
end

-- Map from old base names from before 1.0 to new base names
---@type table<string, string>
data.renamedBases = LoadModule("Data/RenamedBases_1_0")

-- Returns a suffix that tells apart bases sharing a name: an implicit or level no other base has, or the base index
function data.getItemBaseDistinction(base, others)
	for index, line in ipairs(base.implicitLines) do
		local unique = true
		for _, other in ipairs(others) do
			if other ~= base and other.implicitLines[index] == line then
				unique = false
				break
			end
		end
		if unique then
			return (line:gsub("^Grants Skill: Level %(%d+%-%d+%) ", ""))
		end
	end
	local uniqueLevel = true
	for _, other in ipairs(others) do
		if other ~= base and other.req.level == base.req.level then
			uniqueLevel = false
			break
		end
	end
	if uniqueLevel then
		return "Level " .. (base.req.level or 1)
	end
	for index, other in ipairs(data.itemBasesByName[base.name]) do
		if other == base then
			return "#" .. index
		end
	end
end

-- Build lists of item bases, separated by type
data.itemBaseLists = { }
for name, list in pairs(data.itemBasesByName) do
	local visible = { }
	for _, base in ipairs(list) do
		if not base.hidden then
			table.insert(visible, base)
		end
	end
	for _, base in ipairs(visible) do
		local type = base.type
		if base.subType then
			type = type .. ": " .. base.subType
		end
		local label = #visible > 1 and name .. " (" .. data.getItemBaseDistinction(base, visible) .. ")" or name
		data.itemBaseLists[type] = data.itemBaseLists[type] or { }
		table.insert(data.itemBaseLists[type], { label = label, name = name, id = base.id, base = base })
	end
end
data.itemBaseTypeList = { }
for type, list in pairs(data.itemBaseLists) do
	table.insert(data.itemBaseTypeList, type)
	table.sort(list, function(a, b)
		if a.base.req and b.base.req then
			if a.base.req.level == b.base.req.level then
				return a.label < b.label
			else
				return (a.base.req.level or 1) > (b.base.req.level or 1)
			end
		elseif a.base.req and not b.base.req then
			return true
		elseif b.base.req and not a.base.req then
			return false
		else
			return a.label < b.label
		end
	end)
end
table.sort(data.itemBaseTypeList)
-- Old names resolve to the renamed base, but stay out of the base lists
for oldName, newName in pairs(data.renamedBases) do
	data.itemBasesByName[oldName] = data.itemBasesByName[newName]
end

-- Rare templates
data.rares = LoadModule("Data/Rares")

-- Uniques (loaded after version-specific data because reasons)
data.uniques = { }
for _, type in pairs(itemTypes) do
	data.uniques[type] = LoadModule("Data/Uniques/"..type)
end
data.uniques['race'] = LoadModule("Data/Uniques/Special/race")
LoadModule("Data/Uniques/Special/Generated")
LoadModule("Data/Uniques/Special/New")

data.questRewards = LoadModule("Data/QuestRewards")

data.flavourText = LoadModule("Data/FlavourText")
data.worldAreas = {}
LoadModule("Data/WorldAreas")(data.worldAreas)

-- Maps socketed augment types to the spawn tags granted by their influence runes.
data.runeInfluences = {
	boots = { "chronomancy" },
	gloves = { "marksman", "decay" },
	helmet = { "berserking" },
	weapon = { "destruction" },
	caster = { "destruction" },
	["body armour"] = { "soul" },
}
