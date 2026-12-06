-- SimpleGraphic indexes 128 glyphs per font. The bundled VAR and FIXED
-- atlases store Spanish letters in unused slots (see tools/spanish_font.py).
-- Translate only at the drawing boundary; names, notes and clipboard stay UTF-8.
local draw, width, cursor = ...
local slots = {}
local characters = "áéíóúüñÁÉÍÓÚÜÑ·"
local latinPair = "[\194\195][\128-\191]"
local slot = 14
for character in characters:gmatch(latinPair) do
	slots[character] = string.char(slot)
	slot = slot + 1
end

local function forDisplay(font, text)
	if (font == "VAR" or font == "FIXED") and type(text) == "string" and text:find("[\194\195]") then
		return (text:gsub(latinPair, slots))
	end
	return text
end

local function drawText(x, y, align, height, font, text)
	return draw(x, y, align, height, font, forDisplay(font, text))
end

local function textWidth(height, font, text)
	return width(height, font, forDisplay(font, text))
end

local function cursorIndex(height, font, text, x, y)
	local rendered = forDisplay(font, text)
	local index = cursor(height, font, rendered, x, y)
	if rendered ~= text then
		-- The native cursor is a one-based byte index. Each mapped glyph
		-- consumed two UTF-8 bytes but only one atlas slot.
		for start, character in text:gmatch("()(" .. latinPair .. ")") do
			if start >= index then break end
			if slots[character] then index = index + 1 end
		end
	end
	return index
end

return drawText, textWidth, cursorIndex
