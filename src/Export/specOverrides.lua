-- PoB column names that differ from dat-schema, keyed by dat-schema column name (or 1-based index if unnamed)
-- Possible TODO: these could be changed to be equal to the dat-schema names
return {
	activeskills = {
		ActiveSkillTypes = "SkillTypes",
		DisplayedName = "DisplayName",
		Icon_DDSFile = "Icon",
		MinionActiveSkillTypes = "MinionSkillTypes",
		SkillTotemId = "SkillTotem",
		WeaponRequirements = "WeaponRestrictions",
	},
	activeskillweaponrequirement = {
		WieldableClasses = "WeaponClass",
	},
	alternatepassiveadditions = {
		AlternateTreeVersion = "AlternateTreeVersionsKey",
		Stats = "StatsKeys",
	},
	alternatepassiveskills = {
		Stats = "StatsKeys",
	},
	armourtypes = {
		IncreasedMovementSpeed = "MovementPenalty",
	},
	ascendancy = {
		BaseAscendancy = "Replace",
		Character = "Class",
		Disabled = "isDisabled",
		TreeRegionVector = "distanceTree",
	},
	ascendancypassiveskilloverrides = {
		Override = "SwitchedNode",
		SkillToOverride = "OriginalNode",
	},
	attributerequirements = {
		BaseItemType = "BaseType",
	},
	baseitemtypes = {
		Implicit_Mods = "ImplicitMods",
		InheritsFrom = "BaseType",
		ItemVisualIdentity = "ItemVisualIdentityKey",
	},
	blightcraftingitems = {
		BaseItemType = "Oil",
	},
	blightcraftingrecipes = {
		BlightCraftingItems = "Recipe",
		BlightCraftingResult = "BlightCraftingResultsKey",
	},
	blightcraftingresults = {
		PassiveSkill = "PassiveSkillsKey",
	},
	charactermeleeskills = {
		MainHand = "MainHandItem",
		OffHand = "OffHandItem",
		SkillGems = "SkillGem",
	},
	classpassiveskilloverrides = {
		CharacterToOverrideFor = "Character",
		Override = "SwitchedNode",
		SkillToOverride = "OriginalNode",
	},
	componentcharges = {
		BaseItemTypesKey = "BaseItemType",
		MaxCharges = "Max",
		PerCharge = "PerUse",
	},
	costtypes = {
		FormatText = "ResourceString",
		Id = "Resource",
	},
	defaultmonsterstats = {
		AllyLife = "MinionLife",
	},
	effectivenesscostconstants = {
		Multiplier = "Value",
	},
	endgamemaps = {
		MonsterPacks = "NativePacks",
		WorldArea = "Id",
	},
	essencemods = {
		DisplayMod = "Mod2",
		Mod = "Mod1",
	},
	flasks = {
		UtilityBuff = "UtilityBuffs",
	},
	flatphysicaldamagevalues = {
		GemLevel = "Level",
	},
	gemeffects = {
		[13] = "GrantedEffectDisplayOrder",
		GemTags = "Tags",
		SupportName = "SecondarySupportName",
		SupportText = "Description",
	},
	grantedeffectlabels = {
		Text = "Label",
	},
	grantedeffectqualitystats = {
		AltApplyToStatSets = "AltStatSetIndex",
		AltStatValuesPermille = "AltStatValues",
		ApplyToStatSets = "StatSetIndex",
		Stats = "GrantedStats",
		StatsValuesPermille = "StatValues",
	},
	grantedeffects = {
		AddedActiveSkillTypes = "AddTypes",
		AllowedActiveSkillTypes = "SupportTypes",
		CostTypes = "CostType",
		ExcludedActiveSkillTypes = "ExcludeTypes",
		StatSet = "GrantedEffectStatSets",
		SupportWeaponRestrictions = "WeaponRestrictions",
		SupportsGemsOnly = "SupportGemsOnly",
	},
	grantedeffectsperlevel = {
		Reservation = "SpiritReservation",
	},
	grantedeffectstatsets = {
		[10] = "UseSetAttackMulti",
		IgnoredStats = "RemoveStats",
		Label = "LabelType",
	},
	grantedeffectstatsetsperlevel = {
		AdditionalFlags = "AdditionalBooleanStats",
		AttackCritChance = "OffhandCritChance",
		GrantedEffects = "GrantedEffect",
		SpellCritChance = "AttackCritChance",
		StatSet = "GrantedEffectStatSets",
	},
	itemclasscategories = {
		Text = "Name",
	},
	itemexperienceperlevel = {
		Level = "PlayerLevel",
	},
	iteminherentskills = {
		SkillsGranted = "Skill",
	},
	itemspirit = {
		SpiritGranted = "Value",
	},
	modgrantedskills = {
		Skill = "SkillGem",
	},
	mods = {
		Families = "Family",
		GenerationWeight_Tags = "GenerationWeightTags",
		GenerationWeight_Values = "GenerationWeightValues",
		ModType = "Type",
		RadiusJewelType = "NodeType",
		SpawnWeight_Tags = "SpawnTags",
		SpawnWeight_Values = "SpawnWeight",
	},
	modtype = {
		Name = "Id",
	},
	monstercategories = {
		Icon = "HudImage",
		Name = "Type",
	},
	monstermapbossdifficulty = {
		MapLevel = "AreaLevel",
	},
	monstermapdifficulty = {
		MapLevel = "AreaLevel",
	},
	monsterresistances = {
		Chaos1 = "NormalChaos",
		Chaos3 = "RareChaos",
		Cold1 = "NormalCold",
		Cold3 = "RareCold",
		Fire1 = "NormalFire",
		Fire3 = "RareFire",
		Lightning1 = "NormalLightning",
		Lightning3 = "RareLightning",
	},
	monstertypes = {
		[9] = "BaseDamageIgnoresAttackSpeed",
		EnergyShieldFromLife = "EnergyShield",
		IsSummoned = "IsPlayerMinion",
		MonsterResistances = "Resistances",
	},
	monstervarieties = {
		[75] = "NotSpectre",
		AISFile = "AIScript",
		AttackSpeed = "AttackDuration",
		BaseMonsterTypeIndex = "ObjectType",
		MainHand_ItemClass = "MainHandItemClass",
		MaximumAttackDistance = "MaximumAttackRange",
		Mods2 = "ModsKeys2",
		MonsterType = "Type",
		OffHand_ItemClass = "OffHandItemClass",
		Special_Mods = "SpecialMods",
	},
	pantheonpanellayout = {
		[23] = "IsDisabled",
		Effect1_Stats = "Effect1StatsKey",
		Effect1_Values = "Effect1Values",
		Effect2_Stats = "Effect2StatsKey",
		Effect2_Values = "Effect2Values",
		Effect3_Stats = "Effect3StatsKey",
		Effect3_Values = "Effect3Values",
		Effect4_Stats = "Effect4StatsKey",
		Effect4_Values = "Effect4Values",
	},
	passivejewelart = {
		BaseItemTypesKey = "Item",
		SocketedImage = "JewelArt",
	},
	passivejewelslots = {
		Slot = "Passive",
	},
	passivejeweluniqueart = {
		Name = "WordsKey",
	},
	passiveskills = {
		[51] = "ApplyToArmour?",
		Characters = "ClassStart",
		Icon_DDSFile = "Icon",
		IsAnointmentOnly = "AnointOnly",
		IsAscendancyStartingNode = "AscendancyStart",
		IsAttribute = "Attribute",
		IsFree = "FreeAllocate",
		IsJewelSocket = "JewelSocket",
		IsJustIcon = "IsOnlyImage",
		IsKeystone = "Keystone",
		IsMultipleChoice = "MultipleChoice",
		IsMultipleChoiceOption = "MultipleChoiceOption",
		IsNotable = "Notable",
		NodeFrameArt = "FrameArt",
		PassiveSkillGraphId = "PassiveSkillNodeId",
		SkillPointsGranted = "PassivePointsGranted",
		SkillType = "Type",
		UnlockedBy = "ConstraintNode",
		VisibleForAscendancy = "AscendancyUnlock",
	},
	passiveskilltreeconnectionart = {
		Active = "IntermediateActive",
	},
	playerminionintrinsicstats = {
		Stat = "Id",
	},
	skillgems = {
		CraftingLevel = "Tier",
		Tier = "SupportTier",
		DexterityRequirementPercent = "Dex",
		IntelligenceRequirementPercent = "Int",
		IsVaalVariant = "IsVaalGem",
		ItemExperienceType = "GemLevelProgression",
		StrengthRequirementPercent = "Str",
		UI_Image = "HoverImage",
	},
	skillgemsupports = {
		SkillGem = "ActiveGem",
	},
	skilltotemvariations = {
		MonsterVarietiesKey = "MonsterVariety",
		SkillTotemsKey = "SkillTotem",
	},
	soulcores = {
		BaseItemType = "BaseItemTypes",
		CanSocketInMartialArtistSlots = "CanSocketInChakraSlots",
		RequiredLevel = "LevelReq",
	},
	soulcorestats = {
		BondedStatsValues = "BondedValues",
		SoulCore = "Id",
		StatCategory = "Category",
		StatsValues = "StatValue",
	},
	stats = {
		[14] = "CannotGrantToMinion",
		HASH32 = "Hash",
		IsLocal = "Local",
		IsWeaponLocal = "WeaponLocal",
	},
	supportgemfamily = {
		Text = "Name",
	},
	supportgems = {
		IsLineage = "Lineage",
	},
	uniquestashlayout = {
		ItemVisualIdentityKey = "ItemVisualIdentity",
	},
	utilityflaskbuffs = {
		BuffDefinition = "BuffDefinitionsKey",
	},
	weapontypes = {
		RangeMax = "Range",
	},
	worldareas = {
		[67] = "Description",
		Bosses_MonsterVarietiesKeys = "Bosses",
	},
}
