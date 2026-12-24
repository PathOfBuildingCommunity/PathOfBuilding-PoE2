-- Only transfer the outputs needed by the selected metric. Keep the desktop's
-- existing scoring functions in charge of transforms and comparisons.
local stats = { }
local combinedFields = {
	"LifeUnreserved", "Life", "Armour", "EnergyShield", "Evasion",
	"LifeRegenRecovery", "EnergyShieldRegenRecovery", "CombinedDPS",
}

local function encode(n)
	-- Immunity can make a maximum hit or EHP infinite. JSON has no such number.
	if n == math.huge then return "+inf" end
	if n == -math.huge then return "-inf" end
	assert(n == n, "NaN Power Report value")
	return string.format("%.17g", n)
end

function stats.encode(output, metric)
	if not metric.combinedOffDef then
		return encode(data.powerStatList.GetFromOutput(output, metric, true))
	end
	-- Preserve the separate minion value so the addition order stays the same.
	local values = { }
	for i, field in ipairs(combinedFields) do
		values[i] = encode(output[field] or 0)
	end
	values[#values + 1] = encode(output.EnergyShieldRecoveryCap or output.EnergyShield or 0)
	values[#values + 1] = encode(output.Minion and output.Minion.CombinedDPS or 0)
	return table.concat(values, " ")
end

local function number(value)
	if value == "+inf" then return math.huge end
	if value == "-inf" then return -math.huge end
	local n = tonumber(value)
	if n and n == n and math.abs(n) ~= math.huge then return n end
end

function stats.decode(value, stat)
	if stat == "OffenceDefence" then
		if type(value) ~= "string" then return end
		local output, index = { }, 0
		for field in value:gmatch("%S+") do
			local n = number(field)
			if not n then return end
			index = index + 1
			if index <= #combinedFields then
				output[combinedFields[index]] = n
			elseif index == #combinedFields + 1 then
				output.EnergyShieldRecoveryCap = n
			elseif index == #combinedFields + 2 then
				output.Minion = { CombinedDPS = n }
			else
				return
			end
		end
		if index == #combinedFields + 2 then return output end
	else
		local n = number(value)
		if not n then return end
		local minion = stat:match("^Minion(.+)")
		if minion then return { Minion = { [minion] = n } } end
		return { [stat] = n }
	end
end

return stats
