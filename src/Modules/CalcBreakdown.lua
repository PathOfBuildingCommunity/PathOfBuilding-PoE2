-- Path of Building
--
-- Module: Calc Breakdown
-- Calculation breakdown generators
--

local unpack = unpack
local ipairs = ipairs
local t_insert = table.insert
local m_floor = math.floor
local m_sqrt = math.sqrt
local m_min = math.min
local m_max = math.max
local m_abs = math.abs
local s_format = string.format

return function(modDB, output, actor)
	---@class Breakdown
	local breakdown = {}

	function breakdown.multiChain(out, chain)
		local base = (chain.base and chain.base[2]) or nil
		local multiplier = 1
		local lines = 0 -- lines is the total number of non 1 multipliers.
		if chain.label then
			t_insert(out, chain.label)
		end
		if base ~= nil then
			t_insert(out, s_format(unpack(chain.base)))
		end
		if base ~= 0 then
			for _, mult in ipairs(chain) do
				if mult[2] and mult[2] ~= 1 then
					multiplier = multiplier * mult[2]
					t_insert(out, "x "..s_format(unpack(mult)))
					lines = lines + 1
				end
			end
		end
		if chain.total then
			t_insert(out, chain.total)
		elseif not chain.noTotal and (lines > 0 and base ~= nil) or (lines > 1 and base == nil) then
			t_insert(out, s_format("= %.2f", multiplier * (base or 1)))
		end
		return lines
	end

	function breakdown.simple(extraBase, cfg, total, ...)
		extraBase = extraBase or 0
		local base = modDB:Sum("BASE", cfg, (...))
		if (base + extraBase) ~= 0 then
			local inc = modDB:Sum("INC", cfg, ...)
			local more = modDB:More(cfg, ...)
			if inc ~= 0 or more ~= 1 or (base ~= 0 and extraBase ~= 0) then
				local out = { }
				if base ~= 0 and extraBase ~= 0 then
					out[1] = s_format("(%g + %g) ^8(base)", extraBase, base)
				else
					out[1] = s_format("%g ^8(base)", base + extraBase)
				end
				if inc ~= 0 then
					t_insert(out, s_format("x %.2f ^8(increased/reduced)", 1 + inc/100))
				end
				if more ~= 1 then
					t_insert(out, s_format("x %.2f ^8(more/less)", more))
				end
				t_insert(out, s_format("= %g", total))
				return out
			end
		end
	end

	function breakdown.mod(modList, cfg, ...)
		local inc = modList:Sum("INC", cfg, ...)
		local more = modList:More(cfg, ...)
		if inc ~= 0 and more ~= 1 then
			return {
				s_format("%.2f ^8(increased/reduced)", 1 + inc/100),
				s_format("x %.2f ^8(more/less)", more),
				s_format("= %.2f", (1 + inc/100) * more),
			}
		end
	end

	function breakdown.slot(source, sourceName, cfg, base, total, ...)
		local inc = modDB:Sum("INC", cfg, ...)
		local more = modDB:More(cfg, ...)
		t_insert(breakdown[...].slots, {
			base = base,
			inc = (inc ~= 0) and s_format(" x %.2f", 1 + inc/100),
			more = (more ~= 1) and s_format(" x %.2f", more),
			total = s_format("%.2f", total or (base * (1 + inc / 100) * more)),
			source = source,
			sourceName = sourceName,
			item = not sourceName and actor.itemList[source],
		})
	end

	function breakdown.area(base, areaMod, total, incBreakpoint, moreBreakpoint, redBreakpoint, lessBreakpoint, label, radiusMod)
		local out = {}
		t_insert(out, label)
		if base ~= total then
			t_insert(out, s_format("%.1fm ^8(base radius)", base / 10))
			t_insert(out, s_format("x %.2f ^8(square root of area of effect modifier)", m_floor(100 * m_sqrt(areaMod)) / 100))
			if radiusMod and radiusMod ~= 1 then
				t_insert(out, s_format("x %.2f ^8(final radius modifier)", radiusMod))
			end
			t_insert(out, s_format("= %.1fm", total / 10))
		end
		if incBreakpoint and moreBreakpoint and redBreakpoint and lessBreakpoint then
			t_insert(out, s_format("^8Next 0.1m breakpoint: %d%% increased AoE / a %d%% more AoE multiplier", incBreakpoint, moreBreakpoint))
			t_insert(out, s_format("^8Previous 0.1m breakpoint: %d%% reduced AoE / a %d%% less AoE multiplier", redBreakpoint, lessBreakpoint))
		end
		out.radius = total
		return out
	end

	function breakdown.effMult(damageType, resist, pen, taken, mult, takenMore, sourceRes, useRes, invertChance, minPen, effectiveResist, normalHitResist, invertedHitResist)
		local out = { }
		local resistForm = (damageType == "Physical") and "physical damage reduction" or "resistance"
		local resistLabel = resistForm
		minPen = minPen or 0
		local calcPenResist = function(resist)
			return resist > minPen and m_max(resist - pen, minPen) or resist
		end
		effectiveResist = effectiveResist or calcPenResist(resist)

		if sourceRes and sourceRes ~= damageType then
			t_insert(out, s_format("Enemy %s: %d%% ^8(%s)", resistLabel, resist, sourceRes))
		elseif resist ~= 0 then
			t_insert(out, s_format("Enemy %s: %d%%", resistLabel, resist))
		end
		if invertChance and invertChance ~= 0 and useRes then
			normalHitResist = normalHitResist or calcPenResist(resist)
			invertedHitResist = invertedHitResist or calcPenResist(-resist)
			t_insert(out, "Effective resistance:")
			t_insert(out, s_format("%g%% ^8(non-inverted hit after penetration)", normalHitResist))
			t_insert(out, s_format("%g%% ^8(inverted hit after penetration)", invertedHitResist))
			t_insert(out, s_format("= %g%% ^8(weighted average from %.0f%% inversion chance)", effectiveResist, invertChance * 100))
		elseif pen ~= 0 or not useRes then
			t_insert(out, "Effective resistance:")
			t_insert(out, s_format("%d%% ^8(resistance)", resist))
			if pen < 0 then
				t_insert(out, s_format("+ %d%% ^8(penetration)", -pen))
			elseif pen > 0 then
				t_insert(out, s_format("- %d%% ^8(penetration)", pen))
			end
			if not useRes then
				t_insert(out, s_format("x %d%% ^8(resistance ignored)", 0))
				t_insert(out, s_format("= %d%%", (0)))
			elseif resist <= minPen then
				t_insert(out, s_format("= %d%% ^8(negative resistance unaffected by penetration)", resist))
			elseif (resist - pen) < minPen then
				t_insert(out, s_format("= %d%% ^8(penetration cannot bring resistances below %d%%)", m_max(resist - pen, minPen), minPen))
			else
				t_insert(out, s_format("= %d%%", (resist - pen)))
			end
		end
		if useRes then
			breakdown.multiChain(out, {
				label = "Effective DPS modifier:",
				{ "%.2f ^8(%s)", 1 - effectiveResist / 100, resistForm },
				{ "%.2f ^8(increased/reduced damage taken)", 1 + taken / 100 },
				{ "%.2f ^8(more/less damage taken)", takenMore },
				total = s_format("= %.3f", mult),
			})
		else
			t_insert(out, "Effective DPS modifier:")
			t_insert(out, s_format("= %.3f ^8(increased/reduced damage taken)", mult))
		end
		return out
	end

	function breakdown.dot(out, baseVal, inc, more, mult, rate, aura, effMult, total)
		breakdown.multiChain(out, {
			base = { "%.1f ^8(base damage per second)", baseVal },
			{ "%.2f ^8(increased/reduced)", 1 + inc/100 },
			{ "%.2f ^8(more/less)", more },
			{ "%.2f ^8(multiplier)", 1 + (mult or 0)/100 },
			{ "%.2f ^8(rate modifier)", rate },
			{ "%.3f ^8(aura effect modifier)", aura },
			{ "%.3f ^8(effective DPS modifier)", effMult },
			total = s_format("= %.1f ^8per second", total),
		})
	end

	function breakdown.critDot(dotMulti, critMulti, dotChance, critChance)
		local combined = (dotMulti * dotChance) + (critMulti * critChance)
		local out = { }
		if dotChance > 0 then
			t_insert(out, s_format("Contribution from Non-crits:"))
			t_insert(out, s_format("%.2f ^8(dot multiplier for non-crits)", dotMulti))
			t_insert(out, s_format("x %.4f ^8(portion of instances created by non-crits)", dotChance))
			t_insert(out, s_format("= %.2f", dotMulti * dotChance))
		end
		if critChance > 0 then
			t_insert(out, s_format("Contribution from Crits:"))
			t_insert(out, s_format("%.2f ^8(dot multiplier for crits)", critMulti))
			t_insert(out, s_format("x %.4f ^8(portion of instances created by crits)", critChance))
			t_insert(out, s_format("= %.2f", critMulti * critChance))
		end
		if (dotChance > 0 and critChance > 0) and (dotMulti ~= critMulti)then
			t_insert(out, s_format("Effective DoT Multiplier:"))
			t_insert(out, s_format("%.2f + %.2f", dotMulti * dotChance, critMulti * critChance))
			t_insert(out, s_format("= %.2f", combined))
		end
		return out
	end

	-- Leech breakdowns

	--- Formats a min..max integer range, collapsing equal rounded endpoints to a single number.
	---@param minVal number
	---@param maxVal number
	---@return string
	local function formatLeechRange(minVal, maxVal)
		local rMin = m_floor(minVal + 0.5)
		local rMax = m_floor(maxVal + 0.5)
		return rMin ~= rMax and s_format("%d - %d", rMin, rMax) or s_format("%d", rMax)
	end

	--- Builds the per-damage-type leech table (`colList`, `rowList`) for a Hit or Crit pass.
	---@param handOutput table output table (globalOutput, output.MainHand, or output.OffHand)
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param dmgTypeList string[] ordered list of damage type names
	---@param passData table|nil per-pass leechable damage & share table from CalcOffence Part 2
	---@param passTag "Hit" | "Crit"
	---@param dmgLabel string column label ("Hit Dmg" or "Crit Dmg")
	---@return table colList
	---@return table rowList
	local function buildLeechDamageTypeTable(handOutput, res, dmgTypeList, passData, passTag, dmgLabel)
		local colList = {
			{ label = "Damage Type", key = "type" },
			{ label = dmgLabel, key = "hitDmg" },
			{ label = "Hit Share", key = "share" },
			{ label = "Leechable Dmg", key = "dmg" },
			{ label = "Leech %", key = "pct" },
			{ label = "Base Leech", key = "baseLeech" },
		}
		local rowList = { }
		local minMaxTag = passTag == "Crit" and "Crit" or ""
		local passTable = passData and passData[passTag]
		for _, dmgType in ipairs(dmgTypeList) do
			local preMin = handOutput[dmgType .. minMaxTag .. "Min"] or 0
			local preMax = handOutput[dmgType .. minMaxTag .. "Max"] or 0
			if preMax > 0 then
				local entry = passTable and passTable[dmgType]
				local leechPct = (entry and entry.leechPct and entry.leechPct[res]) or handOutput[res .. "LeechFrom" .. dmgType] or 0
				local leechDmgMin = entry and entry.leechableMin or 0
				local leechDmgMax = entry and entry.leechableMax or 0
				local shareMin = (entry and entry.shareMin or 0) * 100
				local shareMax = (entry and entry.shareMax or 0) * 100
				local shareStr = m_abs(shareMax - shareMin) > 0.05 and s_format("%.1f%% - %.1f%%", shareMin, shareMax) or s_format("%.1f%%", shareMax)
				local dmgColor = colorCodes[dmgType:upper()] or colorCodes.NORMAL
				t_insert(rowList, {
					type = dmgColor .. dmgType .. "^7",
					hitDmg = formatLeechRange(preMin, preMax),
					share = shareStr,
					dmg = leechPct > 0 and formatLeechRange(leechDmgMin, leechDmgMax) or "0",
					pct = leechPct > 0 and s_format("%.2f%%", leechPct) or "0%",
					baseLeech = leechPct > 0 and formatLeechRange(leechDmgMin * leechPct / 100, leechDmgMax * leechPct / 100) or "0",
				})
			end
		end
		return colList, rowList
	end

	--- Appends expected uniform-max roll breakdown lines for one leech roll branch.
	---@param out table breakdown output array
	---@param header string section header
	---@param countLine string|nil optional instance count explanation line
	---@param rollMin number minimum base leech roll
	---@param rollMax number maximum base leech roll
	---@param instances number effective roll count
	---@param rollFactor number precomputed roll position in [0, 1] from CalcOffence
	---@param effectiveAmt number resulting effective leech amount
	---@param singleLabel string label for the `<= 1` fallback case
	local function appendLeechRollLines(out, header, countLine, rollMin, rollMax, instances, rollFactor, effectiveAmt, singleLabel)
		t_insert(out, "")
		t_insert(out, header)
		if countLine then
			t_insert(out, countLine)
		end
		local rMin, rMax = m_floor(rollMin + 0.5), m_floor(rollMax + 0.5)
		if rMin ~= rMax then
			local rollPct = (rollFactor or 0.5) * 100
			if instances > 1 then
				t_insert(out, s_format("%.2f / (%.2f + 1) = %.1f%% ^8(expected roll)", instances, instances, rollPct))
			else
				t_insert(out, s_format("50.0%% ^8(expected roll; <= 1 %s)", singleLabel))
			end
			t_insert(out, s_format("%d + (%d - %d) x %.1f%% ^8(min + (max - min) x expected roll)", rMin, rMax, rMin, rollPct))
		end
		t_insert(out, s_format("= %d", m_floor(effectiveAmt + 0.5)))
	end

	--- Appends over-time leech result lines (active/inactive competition status and optional non-instant split).
	---@param out table breakdown output array
	---@param scaledAmt number scaled pre-instant over-time amount
	---@param overTimeAmt number final over-time amount after non-instant proportion
	---@param overTimeRate number resulting over-time recovery rate per second
	---@param isActive boolean whether this source wins single-instance over-time competition
	---@param hasBothOverTime boolean whether both hit-based and per-use over-time sources exist
	---@param hasInstant boolean whether an instant leech proportion applies
	---@param hasMult boolean whether amount/resistance multipliers were printed above
	---@param instantProp number instant leech proportion (0..1)
	---@param rateOrderMatchesAmount boolean whether higher amount also corresponds to higher rate
	local function appendLeechOverTimeResult(out, scaledAmt, overTimeAmt, overTimeRate, isActive, hasBothOverTime, hasInstant, hasMult, instantProp, rateOrderMatchesAmount)
		if hasBothOverTime then
			local statusPrefix = isActive and "active instance" or "inactive instance"
			local cmpWord = isActive and "higher" or "lower"
			local status = rateOrderMatchesAmount and (statusPrefix .. "; " .. cmpWord) or s_format("%s; %s rate: %.1f/s", statusPrefix, cmpWord, overTimeRate or 0)
			t_insert(out, s_format("= %.1f ^8(%s)", scaledAmt, status))
			if isActive and hasInstant then
				t_insert(out, s_format("x %.2f ^8(non-instant portion)", 1 - instantProp))
				t_insert(out, s_format("= %.1f ^8(over-time)", overTimeAmt))
			end
		else
			if hasInstant then
				if hasMult then
					t_insert(out, s_format("= %.1f", scaledAmt))
				end
				t_insert(out, s_format("x %.2f ^8(non-instant portion)", 1 - instantProp))
			end
			t_insert(out, s_format("= %.1f", overTimeAmt))
		end
	end

	--- Creates breakdown for Stage 1: per-hand / skill base leech (damage types, 40k cap, base leech before amount/res mods).
	--- Returns an optional second breakdown table for Critical Hits when crit and non-crit leech differ.
	---@param handOutput table output table (globalOutput, output.MainHand, or output.OffHand)
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param dmgTypeList string[] ordered list of damage type names
	---@param hitRate number effective hits per second for this hand/skill
	---@param passData table|nil per-pass leechable damage & share table from CalcOffence Part 2
	---@param totalCritMax number|nil total maximum crit hit damage from CalcOffence
	---@param rollData table|nil intermediate roll values & factors from `calcHandEffectiveLeech`
	---@return table breakdown main breakdown (non-crit or 100% crit)
	---@return table|nil critBreakdown second table for critical hits when crit differs from non-crit
	function breakdown.leechBase(handOutput, res, dmgTypeList, hitRate, passData, totalCritMax, rollData)
		local out = { }
		local critChance = (handOutput.CritChance or 0) / 100
		local hitAvgTotal = handOutput[res .. "LeechAmountHitAvg"] or 0
		local critAvgTotal = handOutput[res .. "LeechAmountCritAvg"] or 0
		local hitMinTotal = handOutput[res .. "LeechAmountHitMin"] or 0
		local hitMaxTotal = handOutput[res .. "LeechAmountHitMax"] or 0
		local critMinTotal = handOutput[res .. "LeechAmountCritMin"] or 0
		local critMaxTotal = handOutput[res .. "LeechAmountCritMax"] or 0
		local duration = handOutput[res .. "LeechDuration"] or 0
		local activeInstances = handOutput[res .. "LeechActiveInstances"] or 0
		local critActiveChance = handOutput[res .. "LeechCritActiveChance"] or 0
		local critDiffers = critChance > 0 and critChance < 1 and (m_floor(critAvgTotal + 0.5) ~= m_floor(hitAvgTotal + 0.5) or m_floor(critMinTotal + 0.5) ~= m_floor(hitMinTotal + 0.5) or m_floor(critMaxTotal + 0.5) ~= m_floor(hitMaxTotal + 0.5))
		local maxPossibleHit = critChance > 0 and m_max(handOutput.TotalMax or 0, totalCritMax or 0) or (handOutput.TotalMax or 0)
		local isFullyInstant = (handOutput[res .. "LeechInstantProportion"] or 0) >= 1

		if maxPossibleHit > data.misc.LeechDmgCap then
			t_insert(out, s_format("^8Hit damage is capped at %d for leech", data.misc.LeechDmgCap))
			if critChance > 0 and critChance < 1 and not critDiffers then
				t_insert(out, "^8Critical hits have no added effect due to damage cap")
			end
			t_insert(out, "")
		end

		if activeInstances > 0 then
			t_insert(out, activeInstances > 1 and "Overlapping Instances:" or "Active Instances:")
			t_insert(out, s_format("%.2fs ^8(leech duration)", duration))
			t_insert(out, s_format("x %.2f ^8(hits per second)", hitRate or 0))
			t_insert(out, s_format("= %.2f", activeInstances))
			if activeInstances < 1 then
				t_insert(out, s_format("^8(%.1f%% leech uptime; non-overlapping instances use average roll)", activeInstances * 100))
			end
		end

		local baseEff = handOutput[res .. "LeechBaseEffective"] or 0
		if isFullyInstant then
			t_insert(out, "Effective Base Leech (average hit; 100% instant):")
			t_insert(out, s_format("= %d", m_floor(baseEff + 0.5)))
		elseif critDiffers then
			local totalInst = handOutput[res .. "LeechInstances"] or 0
			local nonCritInst = rollData and rollData.nonCritRollInstances or (hitMaxTotal > 0 and activeInstances or 0)
			local critInst = rollData and rollData.critInstances or (critMaxTotal > 0 and (totalInst * critChance) or 0)
			local nonCritEff = rollData and rollData.nonCritEffective or 0
			local critEff = rollData and rollData.critEffective or 0
			appendLeechRollLines(out, "Non-Crit Base Leech:", s_format("%.2f ^8(active instances when no hit crits)", nonCritInst), hitMinTotal, hitMaxTotal, nonCritInst, rollData and rollData.nonCritRollFactor, nonCritEff, "active instance")
			appendLeechRollLines(out, "Crit Base Leech:", s_format("%.2f x %.1f%% = %.2f ^8(crit instances)", totalInst, critChance * 100, critInst), critMinTotal, critMaxTotal, critInst, rollData and rollData.critRollFactor, critEff, "crit instance")
			t_insert(out, "")
			t_insert(out, "Effective Base Leech:")
			t_insert(out, s_format("%d x %.1f%% ^8(non-crit portion)", m_floor(nonCritEff + 0.5), (1 - critActiveChance) * 100))
			t_insert(out, s_format("+ %d x %.1f%% ^8(chance of >= 1 crit in %.2f instances)", m_floor(critEff + 0.5), critActiveChance * 100, m_max(activeInstances, 1)))
			t_insert(out, s_format("= %d", m_floor(baseEff + 0.5)))
		else
			local isCritBranch = critChance >= 1 or (hitMaxTotal <= 0 and critMaxTotal > 0)
			local singleInst = rollData and (isCritBranch and rollData.critInstances or rollData.nonCritRollInstances) or activeInstances
			local singleFactor = rollData and (isCritBranch and rollData.critRollFactor or rollData.nonCritRollFactor) or 0.5
			appendLeechRollLines(out, "Effective Base Leech:", nil, handOutput[res .. "LeechBaseMin"] or 0, handOutput[res .. "LeechBaseMax"] or 0, singleInst, singleFactor, baseEff, "active instance")
		end

		local critOut = nil
		if critDiffers then
			out.label = "Non-Crit Hits"
			out.colList, out.rowList = buildLeechDamageTypeTable(handOutput, res, dmgTypeList, passData, "Hit", "Hit Dmg")

			critOut = { label = "Critical Hits" }
			critOut.colList, critOut.rowList = buildLeechDamageTypeTable(handOutput, res, dmgTypeList, passData, "Crit", "Crit Dmg")
		else
			local passTag = critChance >= 1 and "Crit" or "Hit"
			out.colList, out.rowList = buildLeechDamageTypeTable(handOutput, res, dmgTypeList, passData, passTag, critChance >= 1 and "Crit Dmg" or "Hit Dmg")
		end

		return out, critOut
	end

	--- Creates breakdown for leech duration (base 1s divided by faster/slower leech speed modifier).
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param rawSpeedMod number unclamped leech speed multiplier from calcLib.mod(..., "<Res>LeechRate")
	---@return table breakdown
	function breakdown.leechDuration(res, rawSpeedMod)
		local out = { }
		if (output[res .. "LeechInstantProportion"] or 0) >= 1 then
			t_insert(out, "0.00s ^8(100% of leech is instant)")
			return out
		end
		local duration = output[res .. "LeechDuration"] or 0
		local clampedSpeedMod = m_max(rawSpeedMod or 1, 0.01)
		t_insert(out, s_format("%.2fs ^8(base leech duration)", data.misc.LeechBaseDuration))
		if clampedSpeedMod ~= 1 then
			local clampNote = (rawSpeedMod or 1) < 0.01 and ", clamped at 99% slower" or ""
			t_insert(out, s_format("/ %.2f ^8(leech speed modifier%s)", clampedSpeedMod, clampNote))
		end
		t_insert(out, s_format("= %.2fs", duration))
		return out
	end

	--- Creates breakdown for Stage 2: combining MH/OH sources and applying leech amount & enemy resistance modifiers.
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param leechData table breakdown data table from CalcOffence Part 4
	---@param enemyLeechResistance number enemy leech resistance percentage (0 to 100)
	---@param enemyLevel number enemy level used to look up monster leech resistance
	---@return table breakdown
	function breakdown.leechAmount(res, leechData, enemyLeechResistance, enemyLevel)
		local out = { }
		local instantProp = output[res .. "LeechInstantProportion"] or 0
		local instantAmt = output[res .. "LeechAmountInstant"] or 0
		local totalAmt = output[res .. "LeechAmountTotal"] or 0
		local overTimeAmt = m_max(totalAmt - instantAmt, 0)
		local hasInstant = instantProp > 0 and instantAmt > 0
		local enemyLeechResMod = m_max((100 - enemyLeechResistance) / 100, 0)

		local hasHitOverTime = overTimeAmt > 0 and (leechData.hitOverTimeAmount or 0) > 0
		local hasPerUseOverTime = overTimeAmt > 0 and (leechData.perUseOverTimeAmount or 0) > 0
		local hasBothOverTime = hasHitOverTime and hasPerUseOverTime
		local hitScaled = leechData.hitOverTimeScaled or 0
		local perUseScaled = leechData.perUseOverTimeScaled or 0
		local rateOrderMatchesAmount = (leechData.perUseWins and perUseScaled >= hitScaled) or (not leechData.perUseWins and hitScaled >= perUseScaled)

		if hasHitOverTime then
			local combinedRounded = m_floor(leechData.hitRawAmount + 0.5)
			if leechData.isDualWield then
				if leechData.combinesHits then
					t_insert(out, "Combined Base Leech (both weapons hit as one):")
					t_insert(out, s_format("%d ^8(Main Hand)", m_floor(leechData.mhAmount + 0.5)))
					t_insert(out, s_format("+ %d ^8(Off Hand)", m_floor(leechData.ohAmount + 0.5)))
					if leechData.combinedHitCapped then
						t_insert(out, s_format("^8(combined hit scaled to %d damage cap)", data.misc.LeechDmgCap))
					end
					t_insert(out, s_format("= %d", combinedRounded))
				elseif leechData.alternatingNonOverlap then
					local totalInst = (leechData.mhInstances or 0) + (leechData.ohInstances or 0)
					local mhShare = totalInst > 0 and ((leechData.mhInstances or 0) / totalInst * 100) or 50
					local ohShare = totalInst > 0 and ((leechData.ohInstances or 0) / totalInst * 100) or 50
					t_insert(out, "Combined Base Leech (alternating, non-overlapping):")
					t_insert(out, s_format("%d x %.1f%% ^8(Main Hand)", m_floor(leechData.mhAmount + 0.5), mhShare))
					t_insert(out, s_format("+ %d x %.1f%% ^8(Off Hand)", m_floor(leechData.ohAmount + 0.5), ohShare))
					t_insert(out, s_format("= %d", combinedRounded))
				else
					local dwHeader = leechData.doubleHits and "Combined Base Leech (both weapons hit separately):" or "Combined Base Leech (alternating weapons):"
					local dwNote = leechData.doubleHits and "expected strongest simultaneous hit" or "strongest active instance applies"
					t_insert(out, dwHeader)
					t_insert(out, s_format("%d ^8(Main Hand)", m_floor(leechData.mhAmount + 0.5)))
					t_insert(out, s_format("%d ^8(Off Hand)", m_floor(leechData.ohAmount + 0.5)))
					t_insert(out, s_format("= %d ^8(%s)", combinedRounded, dwNote))
				end
				t_insert(out, "")
			end
			local hitLabel = hasBothOverTime and "Leech Amount (from hits):"
				or (hasInstant and "Over-Time Leech Amount (from hits):")
				or (leechData.isDualWield and "Final Leech Amount:")
				or nil
			local hitLines = breakdown.multiChain(out, {
				label = hitLabel,
				base = { "%d ^8(%s)", combinedRounded, leechData.isDualWield and "combined base leech" or "effective base leech" },
				{ "%.2f ^8(leech amount modifier)", leechData.amountMod },
				{ "%.4f ^8(level %d enemy leech resistance: %.2f%%)", enemyLeechResMod, enemyLevel or 1, enemyLeechResistance },
				noTotal = true,
			})
			appendLeechOverTimeResult(out, hitScaled, leechData.hitOverTimeAmount, leechData.hitOverTimeRate, not leechData.perUseWins, hasBothOverTime, hasInstant, hitLines > 0, instantProp, rateOrderMatchesAmount)
		end

		if hasPerUseOverTime then
			if #out > 0 then
				t_insert(out, "")
			end
			local perUseLines = breakdown.multiChain(out, {
				label = (hasInstant and not hasBothOverTime) and "Over-Time Leech Amount (from skill use):" or "Leech Amount (from skill use):",
				base = { "%.1f ^8(base leech per use; bypasses 40k cap & enemy leech res)", leechData.perUseRawAmount },
				{ "%.2f ^8(leech amount modifier)", leechData.amountMod },
				noTotal = true,
			})
			appendLeechOverTimeResult(out, perUseScaled, leechData.perUseOverTimeAmount, leechData.perUseOverTimeRate, leechData.perUseWins, hasBothOverTime, hasInstant, perUseLines > 0, instantProp, rateOrderMatchesAmount)
		end

		if hasInstant then
			local hasHitInstant = (leechData.hitInstantPerHit or 0) > 0
			local hasPerUseInstant = (leechData.perUseInstant or 0) > 0
			if hasHitInstant then
				if #out > 0 then
					t_insert(out, "")
				end
				t_insert(out, hasPerUseInstant and "Instant Leech Amount (from hits):" or "Instant Leech Amount (average instance):")
				t_insert(out, "^8(uses average instance, not strongest active instance)")
				local hitInstantLines = breakdown.multiChain(out, {
					base = { "%d ^8(average base leech)", m_floor(leechData.avgBasePerHit + 0.5) },
					{ "%.2f ^8(leech amount modifier)", leechData.amountMod },
					{ "%.4f ^8(level %d enemy leech resistance: %.2f%%)", enemyLeechResMod, enemyLevel or 1, enemyLeechResistance },
					noTotal = true,
				})
				if instantProp < 1 then
					if hitInstantLines > 0 then
						t_insert(out, s_format("= %.1f", (leechData.avgBasePerHit or 0) * leechData.amountMod * enemyLeechResMod))
					end
					t_insert(out, s_format("x %.2f ^8(instant portion)", instantProp))
				end
				t_insert(out, s_format("= %.1f", leechData.hitInstantPerHit))
			end
			if hasPerUseInstant then
				if #out > 0 then
					t_insert(out, "")
				end
				local perUseInstantLines = breakdown.multiChain(out, {
					label = hasHitInstant and "Instant Leech Amount (from skill use):" or "Instant Leech Amount (per use):",
					base = { "%.1f ^8(base leech per use)", leechData.perUseRawAmount },
					{ "%.2f ^8(leech amount modifier)", leechData.amountMod },
					noTotal = true,
				})
				if instantProp < 1 then
					if perUseInstantLines > 0 then
						t_insert(out, s_format("= %.1f", perUseScaled))
					end
					t_insert(out, s_format("x %.2f ^8(instant portion)", instantProp))
				end
				t_insert(out, s_format("= %.1f", leechData.perUseInstant))
			end

			if overTimeAmt > 0 or (hasHitInstant and hasPerUseInstant) then
				t_insert(out, "")
				t_insert(out, "Total:")
				local first = true
				local function addPart(val, label)
					t_insert(out, s_format("%s%.1f ^8(%s)", first and "" or "+ ", val, label))
					first = false
				end
				if overTimeAmt > 0 then
					local overTimeLabel = hasBothOverTime
						and (leechData.perUseWins and "over-time, skill use" or "over-time, hits")
						or "over-time"
					addPart(overTimeAmt, overTimeLabel)
				end
				if hasHitInstant then
					addPart(leechData.hitInstantPerHit, hasPerUseInstant and "instant, hits" or "instant")
				end
				if hasPerUseInstant then
					addPart(leechData.perUseInstant, hasHitInstant and "instant, skill use" or "instant")
				end
				t_insert(out, s_format("= %.1f", totalAmt))
			end
		end

		return out
	end

	--- Creates breakdown for Stage 3: leech recovery rate per second (or per hit when showAverage).
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param hitRate number effective hits per second
	---@param useRate number skill uses per second
	---@param leechData table breakdown data table from CalcOffence Part 4
	---@return table breakdown
	function breakdown.leechRate(res, hitRate, useRate, leechData)
		local out = { }
		local instantAmt = output[res .. "LeechAmountInstant"] or 0
		local instantRate = output[res .. "LeechRateInstant"] or 0
		local overTimeRate = output[res .. "LeechRateOverTime"] or 0
		local totalRate = output[res .. "LeechRateTotal"] or 0
		local instantProp = output[res .. "LeechInstantProportion"] or 0
		local duration = output[res .. "LeechDuration"] or 0
		local recoveryRateMod = output[res .. "RecoveryRateMod"] or 1
		local overTimeAmount = leechData.overTimeAmount or 0
		local activeInstances = leechData.overTimeInstances or 0
		local hitInstantPerHit = leechData.hitInstantPerHit or 0
		local perUseInstant = leechData.perUseInstant or 0
		local hitInstantRate = leechData.hitInstantRate or 0
		local perUseInstantRate = leechData.perUseInstantRate or 0

		if actor.mainSkill.skillData.showAverage then
			local perHit = output[res .. "LeechAmountPerHit"] or 0
			local overTimePerHit = m_max(perHit - instantAmt, 0)
			if instantAmt > 0 then
				t_insert(out, "Instant Leech:")
				t_insert(out, s_format("%.1f ^8(%d%% instant)", instantAmt, m_floor(instantProp * 100 + 0.5)))
			end
			if overTimePerHit > 0 then
				if instantAmt > 0 then
					t_insert(out, "")
				end
				breakdown.multiChain(out, {
					label = "Over-Time Leech:",
					base = { "%.1f ^8(over-time leech per hit)", overTimePerHit / (recoveryRateMod > 0 and recoveryRateMod or 1) },
					{ "%.2f ^8(recovery rate modifier)", recoveryRateMod },
					total = s_format("= %.1f", overTimePerHit),
				})
			end
			if instantAmt > 0 and overTimePerHit > 0 then
				t_insert(out, "")
				t_insert(out, "Total Leech per Hit:")
				t_insert(out, s_format("%.1f ^8(instant)", instantAmt))
				t_insert(out, s_format("+ %.1f ^8(over-time)", overTimePerHit))
				t_insert(out, s_format("= %.1f ^8per hit", perHit))
			end
		else
			if instantRate > 0 then
				if hitInstantRate > 0 and perUseInstantRate > 0 then
					t_insert(out, "Instant Leech Rate:")
					t_insert(out, s_format("%.1f x %.2f = %.1f ^8(from hits)", hitInstantPerHit, hitRate, hitInstantRate))
					t_insert(out, s_format("+ %.1f x %.2f = %.1f ^8(from skill use)", perUseInstant, useRate, perUseInstantRate))
					t_insert(out, s_format("= %.1f ^8per second", instantRate))
				elseif perUseInstantRate > 0 then
					breakdown.multiChain(out, {
						label = "Instant Leech Rate:",
						base = { "%.1f ^8(instant leech per use; %d%% instant)", perUseInstant, m_floor(instantProp * 100 + 0.5) },
						{ "%.2f ^8(uses per second)", useRate },
						total = s_format("= %.1f ^8per second", instantRate),
					})
				else
					breakdown.multiChain(out, {
						label = "Instant Leech Rate:",
						base = { "%.1f ^8(instant leech per instance; %d%% instant)", hitInstantPerHit, m_floor(instantProp * 100 + 0.5) },
						{ "%.2f ^8(hits per second)", hitRate },
						total = s_format("= %.1f ^8per second", instantRate),
					})
				end
			end
			if overTimeRate > 0 then
				if instantRate > 0 then
					t_insert(out, "")
				end
				local hasBothOverTime = (leechData.hitOverTimeRate or 0) > 0 and (leechData.perUseOverTimeRate or 0) > 0
				local overTimeHeader = hasBothOverTime
					and (leechData.perUseWins and "Over-Time Leech Rate (from skill use):" or "Over-Time Leech Rate (from hits):")
					or "Over-Time Leech Rate:"
				t_insert(out, overTimeHeader)
				t_insert(out, s_format("%.1f ^8(active instance over-time amount)", overTimeAmount))
				t_insert(out, s_format("/ %.2fs ^8(leech duration)", duration))
				breakdown.multiChain(out, {
					{ "%.2f ^8(recovery rate modifier)", recoveryRateMod },
					{ "%.2f ^8(uptime with %.2f active instances)", m_min(activeInstances, 1), activeInstances },
					total = s_format("= %.1f ^8per second", overTimeRate),
				})
			end
			if instantRate > 0 and overTimeRate > 0 then
				t_insert(out, "")
				t_insert(out, "Total Leech Rate:")
				t_insert(out, s_format("%.1f ^8(instant)", instantRate))
				t_insert(out, s_format("+ %.1f ^8(over-time)", overTimeRate))
				t_insert(out, s_format("= %.1f ^8per second", totalRate))
			end
		end
		return out
	end

	--- Creates combined sidebar breakdown for Leech + Gain on Hit recovery.
	---@param res "Life" | "Mana" | "EnergyShield"
	---@param hitRate number effective hits per second
	---@param leechBreakdown table|nil existing leech breakdown from `breakdown.leechRate`
	---@return table|nil breakdown
	function breakdown.leechGain(res, hitRate, leechBreakdown)
		local out = { }
		if actor.mainSkill.skillData.showAverage then
			local leechPerHit = output[res .. "LeechAmountPerHit"] or 0
			local onHit = output[res .. "OnHit"] or 0
			if onHit <= 0 then
				return leechBreakdown
			end
			if leechPerHit > 0 then
				t_insert(out, "Leech per Hit:")
				t_insert(out, s_format("= %.1f", leechPerHit))
				t_insert(out, "")
			end
			t_insert(out, "Gain on Hit:")
			t_insert(out, s_format("= %.1f", onHit))
			if leechPerHit > 0 then
				t_insert(out, "")
				t_insert(out, "Total Recovery per Hit:")
				t_insert(out, s_format("%.1f ^8(leech)", leechPerHit))
				t_insert(out, s_format("+ %.1f ^8(gain on hit)", onHit))
				t_insert(out, s_format("= %.1f ^8per hit", leechPerHit + onHit))
			end
		else
			local leechRate = output[res .. "LeechRateTotal"] or 0
			local instantRate = output[res .. "LeechRateInstant"] or 0
			local overTimeRate = output[res .. "LeechRateOverTime"] or 0
			local onHit = output[res .. "OnHit"] or 0
			local onHitRate = output[res .. "OnHitRate"] or 0
			if onHitRate <= 0 then
				return leechBreakdown
			end
			if leechRate > 0 then
				t_insert(out, "Leech Rate:")
				if instantRate > 0 and overTimeRate > 0 then
					t_insert(out, s_format("%.1f ^8(instant leech)", instantRate))
					t_insert(out, s_format("+ %.1f ^8(over-time leech)", overTimeRate))
				end
				t_insert(out, s_format("= %.1f ^8per second", leechRate))
				t_insert(out, "")
			end
			breakdown.multiChain(out, {
				label = "Gain on Hit Rate:",
				base = { "%.1f ^8(gain per hit)", onHit },
				{ "%.2f ^8(hits per second)", hitRate },
				total = s_format("= %.1f ^8per second", onHitRate),
			})
			if leechRate > 0 then
				t_insert(out, "")
				t_insert(out, "Total Recovery on Hit:")
				t_insert(out, s_format("%.1f ^8(leech)", leechRate))
				t_insert(out, s_format("+ %.1f ^8(gain on hit)", onHitRate))
				t_insert(out, s_format("= %.1f ^8per second", leechRate + onHitRate))
			end
		end
		return out
	end

	return breakdown
end
