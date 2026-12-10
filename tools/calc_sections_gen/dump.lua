local sections = LoadModule("Modules/CalcSections")
local condKeys = { "flag", "notFlag", "playerFlag", "skillData", "notSkillData", "haveOutput" }
local listKeys = { "flagList", "notFlagList" }
local function cond(t, out)
  for _, k in ipairs(condKeys) do if t[k] ~= nil then out[k] = t[k] end end
  for _, k in ipairs(listKeys) do if t[k] ~= nil then out[k] = t[k] end end
  return out
end
local function entry(e)
  local o = cond(e, {})
  for _, k in ipairs({ "breakdown", "modType", "cfg", "actor", "modSource", "label" }) do if e[k] ~= nil then o[k] = e[k] end end
  if e.enemy ~= nil then o.enemy = e.enemy end
  if e.gearOnly ~= nil then o.gearOnly = e.gearOnly end
  if e.skipSideBarIndex ~= nil then o.skipSideBarIndex = e.skipSideBarIndex end
  if type(e.modName) == "table" then o.modNameList = e.modName elseif e.modName then o.modName = e.modName end
  local extra = {}
  for k in pairs(e) do if type(k) ~= "string" then extra[#extra+1] = tostring(k) end end
  return o
end
local function cell(c)
  local o = entry(c)
  if c.format ~= nil then o.format = c.format end
  o.entries = {}
  for i, e in ipairs(c) do o.entries[i] = entry(e) end
  for k in pairs(c) do
    if type(k) == "string" and k ~= "format" and not o[k] then error("cell key " .. k) end
  end
  return o
end
local function row(r)
  local o = cond(r, {})
  for _, k in ipairs({ "label", "color", "bgCol", "textSize" }) do if r[k] ~= nil then o[k] = r[k] end end
  o.cells = {}
  for i, c in ipairs(r) do o.cells[i] = cell(c) end
  for k in pairs(r) do
    if type(k) == "string" and o[k] == nil then error("row key " .. k) end
  end
  return o
end
local out = {}
for si, s in ipairs(sections) do
  local subs = {}
  for i, sub in ipairs(s[5]) do
    local d = sub.data
    local sd = cond(d, {})
    for _, k in ipairs({ "extra", "colWidth" }) do if d[k] ~= nil then sd[k] = d[k] end end
    sd.rows = {}
    for ri, r in ipairs(d) do sd.rows[ri] = row(r) end
    for k in pairs(d) do
      if type(k) == "string" and sd[k] == nil then error("data key " .. k) end
    end
    subs[i] = { label = sub.label, defaultCollapsed = sub.defaultCollapsed, data = sd }
  end
  out[si] = { width = s[1], id = s[2], group = s[3], colour = s[4], subs = subs }
end
return out
