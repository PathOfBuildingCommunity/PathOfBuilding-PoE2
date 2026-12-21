-- Path of Building Community Fork (PoE2)
--
-- Module: CalcDashboard
-- Dark-fantasy summary dashboard for the Calcs tab ("Overview" sub-tab):
-- 4 KPI cards, damage breakdown stacked/comparison bars, resistance cap bars,
-- and 2 native-quad donut charts. Reads only pre-computed actor.output values.

local m_floor = math.floor
local m_max = math.max
local m_min = math.min

local CalcDashboard = { }

local function formatCompact(val)
	val = tonumber(val) or 0
	local abs = math.abs(val)
	if abs >= 1000000 then
		return string.format("%.2fM", val / 1000000)
	elseif abs >= 10000 then
		return string.format("%.1fK", val / 1000)
	elseif abs >= 100 then
		return formatNumSep(tostring(m_floor(val + 0.5)))
	elseif abs >= 10 then
		return string.format("%.1f", val)
	end
	return string.format("%.2f", val)
end

local function drawKpiCard(x, y, w, h, accent, title, primary, secondary)
	Theme:DrawCardCalcKpi(x, y, w, h, accent)
	-- Subtle top glow band under the accent line (uses calc_header_tint.png when available)
	if Theme:HasAsset("calcHeaderTint") then
		SetDrawColor(accent[1], accent[2], accent[3], 0.35)
		Theme:DrawCalcHeaderTint(x + 4, y + 4, m_max(0, w - 8), 24)
	else
		SetDrawColor(accent[1], accent[2], accent[3], 0.12)
		DrawImage(nil, x + 4, y + 5, m_max(0, w - 8), 22)
	end

	-- Title (SmallCaps)
	SetDrawColor(unpack(Theme.colour.text))
	DrawString(x + w / 2, y + 10, "CENTER_X", 12, "VAR BOLD", title)

	-- Primary value
	SetDrawColor(unpack(Theme.colour.textHighlight))
	DrawString(x + w / 2, y + m_floor(h * 0.40), "CENTER_X", m_min(22, m_floor(h * 0.28)), "VAR BOLD", primary)

	-- Secondary line
	SetDrawColor(unpack(Theme.colour.textDisabled))
	DrawString(x + w / 2, y + h - 20, "CENTER_X", 11, "VAR", secondary)
end

-- Returns total height consumed by the dashboard so CalcsTab can place sections below.
function CalcDashboard:Draw(calcsTab, x, y, w)
	if not Theme or not calcsTab or not calcsTab.calcsEnv then
		return 0
	end
	local actor = calcsTab.input.showMinion and calcsTab.calcsEnv.minion or calcsTab.calcsEnv.player
	local out = actor and actor.output
	if not out then
		return 0
	end

	local gap = calcsTab.colGap or 10
	local cardH = 86
	local cardW = m_floor((w - gap * 3) / 4)

	-- Safe reads from precomputed actor.output
	local combinedDps = out.CombinedDPS or out.TotalDPS or out.HitDPS or 0
	local avgDmg = out.AverageDamage or out.AverageBurstDamage or 0
	local speed = out.Speed or 0
	local life = out.Life or 0
	local ehp = out.TotalEHP or 0
	local physMax = out.PhysicalMaximumHitTaken or 0
	local armour = out.Armour or 0
	local evasion = out.Evasion or 0
	local es = out.EnergyShield or 0
	local block = out.BlockChance or 0
	local mana = out.Mana or 0
	local manaRegen = out.ManaRegenRecovery or out.ManaRegen or 0
	local spirit = out.Spirit or 0

	-- Row 1: 4 KPI Cards
	drawKpiCard(x, y, cardW, cardH,
		{ 0.85, 0.68, 0.30 },
		"Combined DPS",
		formatCompact(combinedDps),
		string.format("Hit %s  |  %.2f/s", formatCompact(avgDmg), speed)
	)
	drawKpiCard(x + (cardW + gap) * 1, y, cardW, cardH,
		{ 0.78, 0.25, 0.22 },
		"Life & EHP",
		formatCompact(ehp) .. " EHP",
		string.format("Life %s  |  Phys %s", formatCompact(life), formatCompact(physMax))
	)
	drawKpiCard(x + (cardW + gap) * 2, y, cardW, cardH,
		{ 0.26, 0.72, 0.72 },
		"Defences",
		formatCompact(armour + evasion + es),
		string.format("Arm %s | Eva %s | Blk %.0f%%", formatCompact(armour), formatCompact(evasion), block)
	)
	drawKpiCard(x + (cardW + gap) * 3, y, cardW, cardH,
		{ 0.32, 0.56, 0.88 },
		"Resources",
		formatCompact(mana) .. " Mana",
		string.format("Spirit %s  |  Regen %.1f/s", formatCompact(spirit), manaRegen)
	)

	-- Row 2: 2 Visualization panels (50% / 50%)
	local row2Y = y + cardH + gap
	local panelH = 228
	local panelW = m_floor((w - gap) / 2)
	local leftX = x
	local rightX = x + panelW + gap

	-- Left panel: Damage Breakdown (stacked bar + comparison bars)
	Theme:DrawPanelChart(leftX, row2Y, panelW, panelH)
	SetDrawColor(unpack(Theme.colour.highlight))
	DrawString(leftX + 12, row2Y + 9, "LEFT", 13, "VAR BOLD", "Damage Composition")

	local physMin = out.PhysicalMin or 0
	local physMaxD = out.PhysicalMax or 0
	local fireMin = out.FireMin or 0
	local fireMaxD = out.FireMax or 0
	local coldMin = out.ColdMin or 0
	local coldMaxD = out.ColdMax or 0
	local lightMin = out.LightningMin or 0
	local lightMaxD = out.LightningMax or 0
	local chaosMin = out.ChaosMin or 0
	local chaosMaxD = out.ChaosMax or 0

	local dmgSegs = {
		{ value = (physMin + physMaxD) * 0.5,   colour = { 0.78, 0.76, 0.72 } }, -- Physical
		{ value = (fireMin + fireMaxD) * 0.5,   colour = { 0.86, 0.44, 0.18 } }, -- Fire
		{ value = (coldMin + coldMaxD) * 0.5,   colour = { 0.34, 0.72, 0.88 } }, -- Cold
		{ value = (lightMin + lightMaxD) * 0.5, colour = { 0.88, 0.74, 0.24 } }, -- Lightning
		{ value = (chaosMin + chaosMaxD) * 0.5, colour = { 0.62, 0.34, 0.80 } }, -- Chaos
	}
	local stackY = row2Y + 30
	Theme:DrawStackedBar(leftX + 12, stackY, panelW - 24, 16, dmgSegs)

	-- Legend row under stacked bar
	local legendLabels = {
		{ "Phys",  dmgSegs[1].value, dmgSegs[1].colour },
		{ "Fire",  dmgSegs[2].value, dmgSegs[2].colour },
		{ "Cold",  dmgSegs[3].value, dmgSegs[3].colour },
		{ "Light", dmgSegs[4].value, dmgSegs[4].colour },
		{ "Chaos", dmgSegs[5].value, dmgSegs[5].colour },
	}
	local legX = leftX + 12
	local legStep = m_floor((panelW - 24) / 5)
	for _, leg in ipairs(legendLabels) do
		SetDrawColor(unpack(leg[3]))
		DrawImage(nil, legX, stackY + 22, 8, 8)
		SetDrawColor(unpack(Theme.colour.text))
		DrawString(legX + 11, stackY + 20, "LEFT", 11, "VAR", leg[1] .. " " .. formatCompact(leg[2]))
		legX = legX + legStep
	end

	-- Comparison bars (Offence Metrics / Ailments)
	SetDrawColor(unpack(Theme.colour.textDisabled))
	DrawString(leftX + 12, row2Y + 72, "LEFT", 12, "VAR BOLD", "Offence Breakdown")

	local hitDps = out.TotalDPS or out.HitDPS or 0
	local bleedDps = out.BleedDPS or 0
	local igniteDps = out.IgniteDPS or 0
	local poisonDps = out.TotalPoisonDPS or 0
	local critChance = out.CritChance or 0
	local maxMetric = m_max(1, hitDps, bleedDps, igniteDps, poisonDps)

	local bars = {
		{ "Hit DPS",    hitDps,    hitDps / maxMetric,    { 0.80, 0.78, 0.72 } },
		{ "Bleed DPS",  bleedDps,  bleedDps / maxMetric,  { 0.76, 0.24, 0.22 } },
		{ "Ignite DPS", igniteDps, igniteDps / maxMetric, { 0.86, 0.44, 0.18 } },
		{ "Poison DPS", poisonDps, poisonDps / maxMetric, { 0.44, 0.74, 0.30 } },
		{ "Crit %",     critChance, critChance / 100,     { 0.85, 0.68, 0.30 } },
	}
	local barY = row2Y + 92
	local labelW = 78
	local valW = 52
	local trackW = m_max(40, panelW - 24 - labelW - valW - 10)
	for _, b in ipairs(bars) do
		SetDrawColor(unpack(Theme.colour.text))
		DrawString(leftX + 12, barY, "LEFT", 11, "VAR", b[1])
		Theme:DrawMiniBar(leftX + 12 + labelW, barY + 2, trackW, 10, b[3], b[4])
		SetDrawColor(unpack(Theme.colour.textHighlight))
		local valText = (b[1] == "Crit %") and string.format("%.1f%%", b[2]) or formatCompact(b[2])
		DrawString(leftX + panelW - 12, barY, "RIGHT_X", 11, "VAR", valText)
		barY = barY + 19
	end

	-- Right panel: Resistances (with cap line) + 2 Donut charts
	Theme:DrawPanelChart(rightX, row2Y, panelW, panelH)
	SetDrawColor(unpack(Theme.colour.highlight))
	DrawString(rightX + 12, row2Y + 9, "LEFT", 13, "VAR BOLD", "Resistances & Pools")

	local resList = {
		{ "Fire",  out.FireResist or 0,      { 0.84, 0.34, 0.24 } },
		{ "Cold",  out.ColdResist or 0,      { 0.34, 0.68, 0.88 } },
		{ "Light", out.LightningResist or 0, { 0.88, 0.74, 0.26 } },
		{ "Chaos", out.ChaosResist or 0,     { 0.64, 0.36, 0.80 } },
	}
	local resY = row2Y + 30
	local resLabelW = 48
	local resValW = 46
	local resTrackW = m_max(40, panelW - 24 - resLabelW - resValW - 10)
	for _, r in ipairs(resList) do
		SetDrawColor(unpack(Theme.colour.text))
		DrawString(rightX + 12, resY, "LEFT", 11, "VAR", r[1])
		Theme:DrawThresholdBar(rightX + 12 + resLabelW, resY + 1, resTrackW, 10, r[2], -60, 90, 75, r[3])
		SetDrawColor(unpack(r[2] >= 75 and Theme.colour.highlight or Theme.colour.text))
		DrawString(rightX + panelW - 12, resY, "RIGHT_X", 11, "VAR", string.format("%.0f%%", r[2]))
		resY = resY + 18
	end

	-- 3 Donut charts: Life, Mana, and Spirit (remaining value, not %)
	local lifeUnres = out.LifeUnreserved or life
	local lifeRatio = (life > 0) and m_max(0, m_min(1, lifeUnres / life)) or 0

	local manaUnres = out.ManaUnreserved or mana
	local manaRatio = (mana > 0) and m_max(0, m_min(1, manaUnres / mana)) or 0

	local spiritTotal = out.Spirit or 0
	local spiritUnres = out.SpiritUnreserved or spiritTotal
	local spiritRatio = (spiritTotal > 0) and m_max(0, m_min(1, spiritUnres / spiritTotal)) or 0

	local outerR = m_min(40, m_max(28, m_floor(panelW / 9.2)))
	local innerR = m_floor(outerR * 0.74)
	local donutY = row2Y + 156
	local labelY = donutY + outerR + 6
	local cx1 = rightX + m_floor(panelW * 0.18)
	local cx2 = rightX + m_floor(panelW * 0.50)
	local cx3 = rightX + m_floor(panelW * 0.82)

	Theme:DrawDonutChart(cx1, donutY, outerR, innerR, lifeRatio, { 0.52, 0.08, 0.09 }, { 0.16, 0.14, 0.13, 0.92 })
	SetDrawColor(unpack(Theme.colour.textHighlight))
	DrawString(cx1, donutY - 7, "CENTER_X", 13, "VAR BOLD", formatCompact(lifeUnres))
	SetDrawColor(unpack(Theme.colour.textDisabled))
	DrawString(cx1, labelY, "CENTER_X", 11, "VAR", string.format("Life (%s)", formatCompact(life)))

	Theme:DrawDonutChart(cx2, donutY, outerR, innerR, manaRatio, { 0.10, 0.26, 0.58 }, { 0.16, 0.14, 0.13, 0.92 })
	SetDrawColor(unpack(Theme.colour.textHighlight))
	DrawString(cx2, donutY - 7, "CENTER_X", 13, "VAR BOLD", formatCompact(manaUnres))
	SetDrawColor(unpack(Theme.colour.textDisabled))
	DrawString(cx2, labelY, "CENTER_X", 11, "VAR", string.format("Mana (%s)", formatCompact(mana)))

	Theme:DrawDonutChart(cx3, donutY, outerR, innerR, spiritRatio, { 0.76, 0.56, 0.20 }, { 0.16, 0.14, 0.13, 0.92 })
	if spiritUnres < 0 then
		SetDrawColor(0.90, 0.32, 0.28)
	else
		SetDrawColor(unpack(Theme.colour.textHighlight))
	end
	DrawString(cx3, donutY - 7, "CENTER_X", 13, "VAR BOLD", tostring(m_floor(spiritUnres + 0.5)))
	SetDrawColor(unpack(Theme.colour.textDisabled))
	DrawString(cx3, labelY, "CENTER_X", 11, "VAR", string.format("Spirit %d/%d", m_floor(spiritUnres + 0.5), m_floor(spiritTotal + 0.5)))

	return cardH + gap + panelH + gap
end

return CalcDashboard
