-- Path of Building Community Fork (PoE2)
--
-- Module: Theme
-- Dark fantasy ARPG theme layer: 9-slice frames, tiled backgrounds and palette.
-- Isolated from the original UI files so rebasing onto upstream/dev stays easy.
-- Assets live in src/Assets/ui_theme/ (see ASSETS_SPEC.md for dimensions/slices).

local m_floor = math.floor
local m_min = math.min
local m_max = math.max

Theme = { }

------------------------
-- Layout constants   --
------------------------

-- Mirror of the layout in Modules/Build.lua and Modules/Main.lua.
Theme.SIDEBAR_W = 324        -- sidebar: 320 content + 4 divider (10px inner padding around 300px controls)
Theme.TOPBAR_H = 34          -- top bar height (plus 4px divider = 38)
Theme.DIVIDER_SIZE = 4
Theme.BOTTOMBAR_BASE_H = 62  -- bottom-left bar base height (grows with toastHeight)

------------------------
-- Palette            --
------------------------

Theme.colour = {
	background = { 0.05, 0.05, 0.06 },          -- near-black backdrop
	panel = { 0.08, 0.08, 0.09, 0.96 },         -- dark slate panel fill
	panelDark = { 0.06, 0.06, 0.07, 0.98 },     -- deeper charcoal fill for sidebar/modals
	topBar = { 0.07, 0.07, 0.08, 0.98 },        -- top bar fill
	inputBg = { 0.05, 0.05, 0.06 },             -- recessed input/dropdown fill
	inputBgHover = { 0.10, 0.09, 0.08 },        -- hovered input fill
	panelBorder = { 0.36, 0.30, 0.21 },         -- aged bronze
	panelBorderDisabled = { 0.22, 0.20, 0.18 }, -- muted bronze/iron
	text = { 0.88, 0.85, 0.78 },                -- warm parchment
	textHighlight = { 1.00, 0.96, 0.86 },       -- bright parchment/gold-white
	textDisabled = { 0.45, 0.43, 0.40 },        -- muted parchment
	accent = { 0.60, 0.15, 0.10 },              -- dried blood red
	highlight = { 0.82, 0.67, 0.34 },           -- warm gold
}

------------------------
-- Asset registry     --
------------------------

-- key -> { path, texW, texH, sliceX, sliceY, drawSliceX, drawSliceY }
Theme.assets = {
	-- frames (hollow RGBA borders; dark interior drawn by DrawFramedPanel)
	panelSidebar       = { path = "Assets/ui_theme/frames/panel_sidebar_9s.png",        texW = 512, texH = 512, sliceX = 44, sliceY = 44, drawSliceX = 14, drawSliceY = 14 },
	panelFooter        = { path = "Assets/ui_theme/frames/panel_footer_9s.png",         texW = 614, texH = 154, sliceX = 24, sliceY = 20, drawSliceX = 12, drawSliceY = 10 },
	panelTopbar        = { path = "Assets/ui_theme/frames/panel_topbar_9s.png",         texW = 845, texH = 106, sliceX = 48, sliceY = 20, drawSliceX = 16, drawSliceY = 8 },
	panelSubtabBar     = { path = "Assets/ui_theme/frames/panel_subtab_bar_9s.png",     texW = 845, texH = 106, sliceX = 32, sliceY = 18, drawSliceX = 12, drawSliceY = 8 },
	panelSection       = { path = "Assets/ui_theme/frames/panel_section_9s.png",        texW = 512, texH = 512, sliceX = 28, sliceY = 28, drawSliceX = 10, drawSliceY = 10 },
	panelSectionHeader = { path = "Assets/ui_theme/frames/panel_section_header_9s.png", texW = 845, texH = 106, sliceX = 24, sliceY = 18, drawSliceX = 10, drawSliceY = 8 },
	panelChart         = { path = "Assets/ui_theme/frames/panel_chart_9s.png",          texW = 845, texH = 106, sliceX = 32, sliceY = 18, drawSliceX = 14, drawSliceY = 10 },
	cardCalc           = { path = "Assets/ui_theme/frames/card_calc_9s.png",            texW = 512, texH = 512, sliceX = 36, sliceY = 36, drawSliceX = 12, drawSliceY = 12 },
	cardCalcKpi        = { path = "Assets/ui_theme/frames/card_calc_kpi_9s.png",        texW = 408, texH = 230, sliceX = 28, sliceY = 28, drawSliceX = 12, drawSliceY = 12 },
	popupModal         = { path = "Assets/ui_theme/frames/popup_modal_9s.png",          texW = 512, texH = 512, sliceX = 96, sliceY = 96, drawSliceX = 22, drawSliceY = 22 },
	-- bars (topbar_bg_tile.png is a 256x256 hollow riveted bronze frame, drawn as 9-slice)
	topBarTile   = { path = "Assets/ui_theme/bars/topbar_bg_tile.png",     texW = 256, texH = 256, sliceX = 40, sliceY = 40, drawSliceX = 10, drawSliceY = 10 },
	barDividerH      = { path = "Assets/ui_theme/bars/bar_divider_h.png",      texW = 512, texH = 16 },
	barDividerV      = { path = "Assets/ui_theme/bars/bar_divider_v.png",      texW = 10,  texH = 512 },
	gaugeRingFrame   = { path = "Assets/ui_theme/bars/gauge_ring_frame.png",   texW = 256, texH = 256 },
	gaugeRingOverlay = { path = "Assets/ui_theme/bars/gauge_ring_overlay.png", texW = 256, texH = 256 },
	-- backgrounds
	bgSlateTile    = { path = "Assets/ui_theme/backgrounds/bg_slate_tile.png",    texW = 512,  texH = 512 },
	bgTreeVignette = { path = "Assets/ui_theme/backgrounds/bg_tree_vignette.png", texW = 1920, texH = 1080 },
	-- controls
	btnNormal      = { path = "Assets/ui_theme/controls/btn_normal_9s.png",    texW = 256, texH = 73,  sliceX = 28, sliceY = 22 },
	btnWide        = { path = "Assets/ui_theme/controls/btn_wide_9s.png",      texW = 512, texH = 93,  sliceX = 24, sliceY = 18 },
	btnSquare      = { path = "Assets/ui_theme/controls/btn_square_9s.png",    texW = 512, texH = 512, sliceX = 44, sliceY = 44 },
	btnHover       = { path = "Assets/ui_theme/controls/btn_hover_9s.png",     texW = 512, texH = 168, sliceX = 48, sliceY = 38 },
	btnActive      = { path = "Assets/ui_theme/controls/btn_active_9s.png",    texW = 256, texH = 43,  sliceX = 14, sliceY = 10 },
	btnDisabled    = { path = "Assets/ui_theme/controls/btn_disabled_9s.png",  texW = 256, texH = 56,  sliceX = 22, sliceY = 16 },
	checkboxBox    = { path = "Assets/ui_theme/controls/checkbox_box.png",     texW = 512, texH = 512 },
	checkboxCheck  = { path = "Assets/ui_theme/controls/checkbox_check.png",   texW = 512, texH = 512 },
	tabInactive    = { path = "Assets/ui_theme/controls/tab_inactive_9s.png",  texW = 512, texH = 146, sliceX = 36, sliceY = 30 },
	tabActive      = { path = "Assets/ui_theme/controls/tab_active_9s.png",    texW = 512, texH = 147, sliceX = 46, sliceY = 34 },
	inputBg        = { path = "Assets/ui_theme/controls/input_bg_9s.png",      texW = 512, texH = 107, sliceX = 18, sliceY = 16 },
	calcHeaderTint = { path = "Assets/ui_theme/controls/calc_header_tint.png", texW = 512, texH = 64 },
}

------------------------
-- Lazy image cache   --
------------------------

local imageCache = { }

-- Returns handle, texW, texH on success, or nil if the file is missing/broken.
-- Loads at most once per key; never inside a per-frame Draw loop.
function Theme:GetImage(key)
	local entry = imageCache[key]
	if entry then
		return entry.handle, entry.texW, entry.texH
	end
	local spec = self.assets[key]
	if not spec then
		return nil
	end
	local handle = NewImageHandle()
	handle:Load(spec.path, "CLAMP")
	local texW, texH = handle:ImageSize()
	local loaded = texW and texW > 0
	entry = {
		handle = loaded and handle or false, -- false = attempted and failed
		texW = loaded and texW or spec.texW or 0,
		texH = loaded and texH or spec.texH or 0,
	}
	imageCache[key] = entry
	if not loaded then
		return nil
	end
	return entry.handle, entry.texW, entry.texH
end

-- True only if the texture exists on disk and loaded successfully.
function Theme:HasAsset(key)
	return self:GetImage(key) ~= nil
end

------------------------
-- Fallback helpers   --
------------------------

local function drawFallbackRect(x, y, w, h, colour)
	SetDrawColor(unpack(colour or Theme.colour.panel))
	DrawImage(nil, x, y, w, h)
end

------------------------
-- 9-slice drawing    --
------------------------

-- Draws a 9-sliced texture using actual loaded image dimensions and separate X/Y slices.
-- When w or h is smaller than 2 * drawSlice, the slice is clamped so corners never overlap.
-- Returns true if the texture was drawn, false on fallback.
function Theme:DrawNineSlice(key, x, y, w, h, sliceX, sliceY, drawSliceX, drawSliceY, tint)
	local handle, texW, texH = self:GetImage(key)
	if not handle then
		drawFallbackRect(x, y, w, h)
		return false
	end
	local spec = self.assets[key]
	sliceX = sliceX or (spec and (spec.sliceX or spec.slicePx)) or 0
	sliceY = sliceY or (spec and spec.sliceY) or sliceX
	drawSliceX = drawSliceX or (spec and spec.drawSliceX) or sliceX
	drawSliceY = drawSliceY or (spec and spec.drawSliceY) or drawSliceX

	local sx = m_min(drawSliceX, w / 2)
	local sy = m_min(drawSliceY, h / 2)
	if sx < 1 or sy < 1 or texW < 1 or texH < 1 then
		drawFallbackRect(x, y, w, h)
		return false
	end

	-- Normalised UV coords of the slice boundaries in the texture
	local u = m_min(sliceX / texW, 0.49)
	local v = m_min(sliceY / texH, 0.49)

	-- Destination layout
	local dx1 = x + sx
	local dy1 = y + sy
	local dx2 = x + w - sx
	local dy2 = y + h - sy
	local cw = w - 2 * sx
	local ch = h - 2 * sy

	if tint then
		SetDrawColor(unpack(tint))
	else
		SetDrawColor(1, 1, 1)
	end

	-- corners: (texture quad) -> (screen quad)
	DrawImage(handle, x,   y,   sx, sy, 0,     0,     u,     v)
	DrawImage(handle, dx2, y,   sx, sy, 1 - u, 0,     1,     v)
	DrawImage(handle, x,   dy2, sx, sy, 0,     1 - v, u,     1)
	DrawImage(handle, dx2, dy2, sx, sy, 1 - u, 1 - v, 1,     1)

	-- edges
	if cw > 0 then
		DrawImage(handle, dx1, y,   cw, sy, u, 0,     1 - u, v)
		DrawImage(handle, dx1, dy2, cw, sy, u, 1 - v, 1 - u, 1)
	end
	if ch > 0 then
		DrawImage(handle, x,   dy1, sx, ch, 0,     v, u, 1 - v)
		DrawImage(handle, dx2, dy1, sx, ch, 1 - u, v, 1, 1 - v)
	end

	-- centre
	if cw > 0 and ch > 0 then
		DrawImage(handle, dx1, dy1, cw, ch, u, v, 1 - u, 1 - v)
	end
	return true
end

-- Draws a dark interior fill behind a hollow RGBA 9-slice frame.
function Theme:DrawFramedPanel(key, x, y, w, h, fillColour, inset)
	if not self:HasAsset(key) then
		return false
	end
	inset = inset or 2
	SetDrawColor(unpack(fillColour or self.colour.panel))
	DrawImage(nil, x + inset, y + inset, m_max(0, w - inset * 2), m_max(0, h - inset * 2))
	return self:DrawNineSlice(key, x, y, w, h)
end

------------------------
-- Tiled drawing      --
------------------------

-- Draws a seamless texture tiled over w x h, clipping partial edge tiles via UV.
-- Returns true if the texture was drawn, false on fallback.
function Theme:DrawTiled(key, x, y, w, h, tileW, tileH)
	local handle, texW, texH = self:GetImage(key)
	if not handle then
		drawFallbackRect(x, y, w, h)
		return false
	end
	tileW = tileW or texW
	tileH = tileH or texH
	if tileW < 1 or tileH < 1 then
		drawFallbackRect(x, y, w, h)
		return false
	end
	SetDrawColor(1, 1, 1)
	for ty = y, y + h - 1, tileH do
		local dh = m_min(tileH, y + h - ty)
		local v2 = dh / tileH
		for tx = x, x + w - 1, tileW do
			local dw = m_min(tileW, x + w - tx)
			local u2 = dw / tileW
			DrawImage(handle, tx, ty, dw, dh, 0, 0, u2, v2)
		end
	end
	return true
end

------------------------
-- Convenience draws  --
------------------------

-- Named shortcuts for the registered assets; UI files should call these.

function Theme:DrawPanelSidebar(x, y, w, h)
	return self:DrawFramedPanel("panelSidebar", x, y, w, h, self.colour.panelDark, 2)
end

function Theme:DrawFooter(x, y, w, h)
	if self:DrawFramedPanel("panelFooter", x, y, w, h, self.colour.panelDark, 2) then
		return true
	end
	return self:DrawPanelSidebar(x, y, w, h)
end

function Theme:DrawSubtabBar(x, y, w, h)
	if self:HasAsset("panelSubtabBar") then
		return self:DrawNineSlice("panelSubtabBar", x, y, w, h)
	end
	SetDrawColor(unpack(self.colour.panelDark))
	DrawImage(nil, x, y, w, h)
	SetDrawColor(unpack(self.colour.panelBorder))
	DrawImage(nil, x, y + h - 1, w, 1)
	return true
end

function Theme:DrawPanelSection(x, y, w, h)
	return self:DrawFramedPanel("panelSection", x, y, w, h, self.colour.panel, 2)
end

function Theme:DrawPanelChart(x, y, w, h)
	if self:DrawFramedPanel("panelChart", x, y, w, h, self.colour.panel, 2) then
		return true
	end
	return self:DrawPanelSection(x, y, w, h)
end

function Theme:DrawSectionHeader(x, y, w, h, accentColour)
	if not self:HasAsset("panelSectionHeader") then
		return false
	end
	self:DrawNineSlice("panelSectionHeader", x, y, w, h)
	if accentColour then
		if type(accentColour) == "table" then
			SetDrawColor(accentColour[1], accentColour[2], accentColour[3], 0.75)
		else
			SetDrawColor(accentColour)
		end
		DrawImage(nil, x + 2, y + 1, m_max(0, w - 4), 1)
	end
	return true
end

function Theme:DrawCardCalc(x, y, w, h, accentColour)
	if not self:DrawFramedPanel("cardCalc", x, y, w, h, self.colour.panel, 2) then
		return false
	end
	if accentColour then
		if type(accentColour) == "table" then
			SetDrawColor(accentColour[1], accentColour[2], accentColour[3], 0.85)
		else
			SetDrawColor(accentColour)
		end
		DrawImage(nil, x + 5, y + 3, m_max(0, w - 10), 2)
	end
	return true
end

function Theme:DrawCardCalcKpi(x, y, w, h, accentColour)
	local drew = self:DrawFramedPanel("cardCalcKpi", x, y, w, h, self.colour.panel, 2)
	if not drew then
		return self:DrawCardCalc(x, y, w, h, accentColour)
	end
	if accentColour then
		if type(accentColour) == "table" then
			SetDrawColor(accentColour[1], accentColour[2], accentColour[3], 0.85)
		else
			SetDrawColor(accentColour)
		end
		DrawImage(nil, x + 5, y + 3, m_max(0, w - 10), 2)
	end
	return true
end

function Theme:DrawPopupModal(x, y, w, h)
	return self:DrawFramedPanel("popupModal", x, y, w, h, self.colour.panelDark, 5)
end

function Theme:DrawTopBar(x, y, w, h)
	if self:HasAsset("panelTopbar") then
		return self:DrawNineSlice("panelTopbar", x, y, w, h)
	end
	return self:DrawFramedPanel("topBarTile", x, y, w, h, self.colour.topBar, 2)
end

function Theme:DrawDividerH(x, y, w, h)
	local handle = self:GetImage("barDividerH")
	if not handle then
		return false
	end
	SetDrawColor(1, 1, 1)
	DrawImage(handle, x, y, w, h)
	return true
end

function Theme:DrawDividerV(x, y, w, h)
	local handle = self:GetImage("barDividerV")
	if not handle then
		return false
	end
	SetDrawColor(1, 1, 1)
	DrawImage(handle, x, y, w, h)
	return true
end

function Theme:DrawBackground(x, y, w, h)
	return self:DrawTiled("bgSlateTile", x, y, w, h)
end

-- For a control of height h, pick a proportional vertical slice that keeps corners clear.
function Theme:ControlSlice(h)
	return m_max(4, m_min(m_floor(h * 0.36), 10))
end

function Theme:DrawButton(state, x, y, w, h)
	local tint
	local key
	if w <= h * 1.4 and self:HasAsset("btnSquare") then
		key = "btnSquare"
		if state == "hover" then
			tint = { 1.30, 1.20, 1.00 }
		elseif state == "active" then
			tint = { 1.45, 1.25, 0.85 }
		elseif state == "disabled" then
			tint = { 0.55, 0.55, 0.55 }
		end
	elseif w >= h * 5.2 and self:HasAsset("btnWide") then
		key = "btnWide"
		if state == "hover" then
			tint = { 1.30, 1.20, 1.00 }
		elseif state == "active" then
			tint = { 1.45, 1.25, 0.85 }
		elseif state == "disabled" then
			tint = { 0.55, 0.55, 0.55 }
		end
	else
		if state == "hover" and not self:HasAsset("btnHover") then
			state = "normal"
			tint = { 1.25, 1.18, 1.05 }
		end
		key = ({ normal = "btnNormal", hover = "btnHover", active = "btnActive", disabled = "btnDisabled" })[state] or "btnNormal"
	end
	local spec = self.assets[key]
	local sy = self:ControlSlice(h)
	local ratio = (spec and spec.sliceY and spec.sliceY > 0) and (spec.sliceX / spec.sliceY) or 1
	local sx = m_max(4, m_min(m_floor(sy * ratio), m_floor(w / 2)))
	return self:DrawNineSlice(key, x, y, w, h, nil, nil, sx, sy, tint)
end

function Theme:DrawCheckBox(x, y, size, state, mOver, enabled)
	local box = self:GetImage("checkboxBox")
	if not box then
		return false
	end
	if not enabled then
		SetDrawColor(0.55, 0.55, 0.55, 1)
	elseif mOver or state then
		SetDrawColor(1.30, 1.20, 1.00, 1)
	else
		SetDrawColor(1, 1, 1, 1)
	end
	DrawImage(box, x, y, size, size)
	if state then
		local check = self:GetImage("checkboxCheck")
		if check then
			SetDrawColor(unpack(enabled and { 1, 1, 1, 1 } or { 0.45, 0.45, 0.45, 1 }))
			DrawImage(check, x + 2, y + 2, m_max(1, size - 4), m_max(1, size - 4))
		else
			SetDrawColor(unpack(enabled and (mOver and self.colour.textHighlight or self.colour.highlight) or self.colour.textDisabled))
			main:DrawCheckMark(x + size / 2, y + size / 2, size * 0.8)
		end
	end
	return true
end

function Theme:DrawTab(active, x, y, w, h)
	local key = active and "tabActive" or "tabInactive"
	local spec = self.assets[key]
	local sy = self:ControlSlice(h)
	local ratio = (spec and spec.sliceY and spec.sliceY > 0) and (spec.sliceX / spec.sliceY) or 1
	local sx = m_max(4, m_min(m_floor(sy * ratio), m_floor(w / 2)))
	return self:DrawNineSlice(key, x, y, w, h, nil, nil, sx, sy)
end

function Theme:DrawInput(x, y, w, h)
	local spec = self.assets.inputBg
	local sy = m_max(3, m_min(m_floor(h * 0.25), 6))
	local ratio = (spec and spec.sliceY and spec.sliceY > 0) and (spec.sliceX / spec.sliceY) or 1
	local sx = m_max(3, m_min(m_floor(sy * ratio), m_floor(w / 2)))
	return self:DrawNineSlice("inputBg", x, y, w, h, nil, nil, sx, sy)
end

-- Draws a dark recessed box with an aged-bronze border (uses input_bg_9s.png when available).
function Theme:DrawInputBox(x, y, w, h, state, borderColour)
	if not borderColour and self:HasAsset("inputBg") then
		local tint = (state == "disabled") and { 0.65, 0.65, 0.65 }
			or (state == "hover" or state == "active") and { 1.35, 1.25, 1.05 }
			or { 1, 1, 1 }
		local spec = self.assets.inputBg
		local sy = m_max(3, m_min(m_floor(h * 0.25), 6))
		local ratio = (spec and spec.sliceY and spec.sliceY > 0) and (spec.sliceX / spec.sliceY) or 1
		local sx = m_max(3, m_min(m_floor(sy * ratio), m_floor(w / 2)))
		if self:DrawNineSlice("inputBg", x, y, w, h, nil, nil, sx, sy, tint) then
			return true
		end
	end
	if borderColour then
		SetDrawColor(unpack(borderColour))
	elseif state == "disabled" then
		SetDrawColor(unpack(self.colour.panelBorderDisabled))
	elseif state == "hover" or state == "active" then
		SetDrawColor(unpack(self.colour.highlight))
	else
		SetDrawColor(unpack(self.colour.panelBorder))
	end
	DrawImage(nil, x, y, w, h)
	if state == "hover" then
		SetDrawColor(unpack(self.colour.inputBgHover))
	else
		SetDrawColor(unpack(self.colour.inputBg))
	end
	DrawImage(nil, x + 1, y + 1, w - 2, h - 2)
	return true
end

------------------------
-- Chart primitives   --
------------------------

-- Horizontal stacked bar: segments = { { value = n, colour = { r, g, b } }, ... }
function Theme:DrawStackedBar(x, y, w, h, segments)
	self:DrawInputBox(x, y, w, h, "normal")
	local innerX = x + 1
	local innerY = y + 1
	local innerW = m_max(0, w - 2)
	local innerH = m_max(0, h - 2)
	local total = 0
	for _, seg in ipairs(segments) do
		if seg.value and seg.value > 0 then
			total = total + seg.value
		end
	end
	if total <= 0 or innerW <= 0 then
		return
	end
	local curX = innerX
	for i, seg in ipairs(segments) do
		if seg.value and seg.value > 0 then
			local segW = (i == #segments) and (innerX + innerW - curX) or m_floor(innerW * (seg.value / total) + 0.5)
			if segW > 0 then
				SetDrawColor(unpack(seg.colour))
				DrawImage(nil, curX, innerY, segW, innerH)
				-- subtle inner separator between segments
				if curX > innerX then
					SetDrawColor(0.06, 0.06, 0.07, 0.85)
					DrawImage(nil, curX, innerY, 1, innerH)
				end
				curX = curX + segW
			end
		end
	end
end

-- Simple horizontal progress/comparison bar (ratio clamped to 0..1).
function Theme:DrawMiniBar(x, y, w, h, ratio, colour)
	self:DrawInputBox(x, y, w, h, "normal")
	local clamped = m_max(0, m_min(1, ratio or 0))
	local fillW = m_floor((w - 2) * clamped + 0.5)
	if fillW > 0 then
		SetDrawColor(unpack(colour or self.colour.highlight))
		DrawImage(nil, x + 1, y + 1, fillW, m_max(1, h - 2))
	end
end

-- Horizontal bar with a dashed vertical threshold/cap line (e.g., 75% resist cap).
function Theme:DrawThresholdBar(x, y, w, h, value, minVal, maxVal, capVal, colour)
	self:DrawInputBox(x, y, w, h, "normal")
	local range = m_max(1, maxVal - minVal)
	local ratio = m_max(0, m_min(1, ((value or 0) - minVal) / range))
	local innerX = x + 1
	local innerW = m_max(0, w - 2)
	local fillW = m_floor(innerW * ratio + 0.5)
	if fillW > 0 then
		SetDrawColor(unpack(colour or self.colour.highlight))
		DrawImage(nil, innerX, y + 1, fillW, m_max(1, h - 2))
	end
	if capVal then
		local capRatio = m_max(0, m_min(1, (capVal - minVal) / range))
		local capX = innerX + m_floor(innerW * capRatio + 0.5)
		SetDrawColor(unpack(self.colour.text))
		for dy = y - 2, y + h + 1, 3 do
			DrawImage(nil, capX, dy, 1, 2)
		end
	end
end

-- Ring / donut chart drawn with native quads + optional riveted bronze frame overlay.
function Theme:DrawDonutChart(cx, cy, outerR, innerR, ratio, colour, bgColour, segments)
	segments = segments or 32
	local clamped = m_max(0, m_min(1, ratio or 0))
	local pi2 = math.pi * 2
	local startAngle = -math.pi / 2
	local step = pi2 / segments
	local filledSegs = m_floor(segments * clamped + 0.5)
	local bg = bgColour or { 0.16, 0.15, 0.14, 0.9 }
	local fg = colour or self.colour.highlight
	for i = 0, segments - 1 do
		local a1 = startAngle + i * step
		local a2 = a1 + step
		local c1, s1 = math.cos(a1), math.sin(a1)
		local c2, s2 = math.cos(a2), math.sin(a2)
		SetDrawColor(unpack(i < filledSegs and fg or bg))
		DrawImageQuad(nil,
			cx + c1 * innerR, cy + s1 * innerR,
			cx + c1 * outerR, cy + s1 * outerR,
			cx + c2 * outerR, cy + s2 * outerR,
			cx + c2 * innerR, cy + s2 * innerR
		)
	end
	local overlay = self:GetImage("gaugeRingOverlay")
	if overlay then
		-- Glossy bevel overlay drawn directly on top of the colored arc
		local ovSize = outerR * 2.02
		SetDrawColor(1, 1, 1, 0.38)
		DrawImage(overlay, cx - ovSize / 2, cy - ovSize / 2, ovSize, ovSize)
	end
	local frame = self:GetImage("gaugeRingFrame")
	if frame then
		-- Scaled so the outer bronze ring and inner iron ring hug the colored arc channel
		local frameSize = outerR * 2.58
		SetDrawColor(1, 1, 1, 1)
		DrawImage(frame, cx - frameSize / 2, cy - frameSize / 2, frameSize, frameSize)
	end
end

-- Grayscale tint overlay; caller sets SetDrawColor before invoking.
function Theme:DrawCalcHeaderTint(x, y, w, h)
	local handle = self:GetImage("calcHeaderTint")
	if not handle then
		return false
	end
	-- Stretch full texture; the RGBA grayscale receives the current draw colour.
	DrawImage(handle, x, y, w, h)
	return true
end

------------------------
-- PoE2 font mapping  --
------------------------

Theme.fontMap = {
	["VAR"] = "FONTIN",
	["VAR BOLD"] = "FONTIN SC",
}

local function mapFont(font)
	return Theme.fontMap[font] or font
end

-- Wrap DrawString / DrawStringWidth / DrawStringCursorIndex once so widths,
-- cursor hit-testing, and rendering all use PoE2's Fontin consistently.
if DrawString and DrawStringWidth and DrawStringCursorIndex and not _G._pob2ThemeFontsApplied then
	_G._pob2ThemeFontsApplied = true
	local origDrawString = DrawString
	local origDrawStringWidth = DrawStringWidth
	local origDrawStringCursorIndex = DrawStringCursorIndex
	function DrawString(left, top, align, height, font, text)
		return origDrawString(left, top, align, height, mapFont(font), text)
	end
	function DrawStringWidth(height, font, text)
		return origDrawStringWidth(height, mapFont(font), text)
	end
	function DrawStringCursorIndex(height, font, text, cursorX, cursorY)
		return origDrawStringCursorIndex(height, mapFont(font), text, cursorX, cursorY)
	end
end

return Theme
