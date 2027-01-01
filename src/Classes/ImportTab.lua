-- Path of Building
--
-- Module: Import Tab
-- Import/Export tab for the current build.
--
local ipairs = ipairs
local t_insert = table.insert
local t_remove = table.remove
local t_concat = table.concat
local s_format = string.format
local m_max = math.max
local dkjson = require "dkjson"

local tradeHelpers = LoadModule("Classes/TradeHelpers")

local realmList = {
	{ label = "PoE2", id = "PoE2", realmCode = "poe2", hostName = "https://www.pathofexile.com/", profileURL = "account/view-profile/" },
}

---@class ImportTab: ControlHost, Control
local ImportTabClass = newClass("ImportTab", "ControlHost", "Control")

function ImportTabClass:ImportTab(build)
	self:ControlHost()
	self:Control()

	self.build = build
	if not main.api then
		main.api = new("PoEAPI"):PoEAPI(main.lastToken, main.lastRefreshToken, main.tokenExpiry)
	end


	self.charImportMode = "AUTHENTICATION"
	self.charImportStatus = colorCodes.WARNING.."Not authenticated"
	self.controls.sectionCharImport = new("SectionControl"):SectionControl({ "TOPLEFT", self, "TOPLEFT" }, { 10, 18, 650, 200 }, "Character Import")
	self.controls.charImportStatusLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.sectionCharImport, "TOPLEFT" }, { 6, 14, 200, 16 }, function()
		return "^7Character import status: "..(type(self.charImportStatus) == "function" and self.charImportStatus() or self.charImportStatus)
	end)

	self.controls.logoutApiButton = new("ButtonControl"):ButtonControl({ "TOPLEFT", self.controls.charImportStatusLabel, "TOPRIGHT" }, { 4, 0, 180, 16 }, "^7Logout from Path of Exile API", function()
		main.lastToken = nil
		main.api.authToken = nil
		main.lastRefreshToken = nil
		main.api.refreshToken = nil
		main.tokenExpiry = nil
		main.api.tokenExpiry = nil
		main:SaveSettings()
		self.charImportMode = "AUTHENTICATION"
		self.charImportStatus = colorCodes.WARNING.."Not authenticated"
	end)
	self.controls.logoutApiButton.shown = function()
		return (self.charImportMode == "SELECTCHAR" or self.charImportMode == "GETACCOUNTNAME") and main.api.authToken ~= nil
	end

	self.controls.characterImportAnchor = new("Control"):Control({ "TOPLEFT", self.controls.sectionCharImport, "TOPLEFT" }, { 6, 40, 200, 16 })
	self.controls.sectionCharImport.height = function() return self.charImportMode == "AUTHENTICATION" and 60 or 200 end

	-- Stage: Authenticate
	self.controls.authenticateButton = new("ButtonControl"):ButtonControl({ "TOPLEFT", self.controls.characterImportAnchor, "TOPLEFT" }, { 0, 0, 200, 16 }, "^7Authorize with Path of Exile", function()
		main.api:FetchAuthToken(function(_, errCode)
			if main.api.authToken then
				self.charImportMode = "GETACCOUNTNAME"
				self.charImportStatus = "Authenticated"

				main.lastToken = main.api.authToken
				main.lastRefreshToken = main.api.refreshToken
				main.tokenExpiry = main.api.tokenExpiry
				main:SaveSettings()
				self:DownloadCharacterList()
			elseif errCode and errCode ~= main.api.ERROR_NO_AUTH then
				self.charImportStatus = colorCodes.NEGATIVE .. "Authentication failed: " .. errCode
			else
				self.charImportStatus = colorCodes.WARNING.."Not authenticated"
			end
		end)
		local clickTime = os.time()
		self.charImportStatus = function() return "Logging in... (" .. m_max(0, (clickTime + 60) - os.time()) .. ") - URL copied to clipboard" end
	end)
	self.controls.authenticateButton.shown = function()
		return self.charImportMode == "AUTHENTICATION"
	end

	-- Stage: fetch characters
	self.controls.accountNameHeader = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.characterImportAnchor, "TOPLEFT" }, { 0, 0, 200, 16 }, "^7To start importing a character, select your character's realm:")
	self.controls.accountNameHeader.shown = function()
		return self.charImportMode == "GETACCOUNTNAME"
	end
	self.controls.accountRealm = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.accountNameHeader, "BOTTOMLEFT" }, { 0, 4, 60, 20 }, realmList)
	self.controls.accountRealm:SelByValue(main.lastRealm or "PC", "id")

	self.controls.accountNameGo = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.accountNameHeader, "RIGHT" }, { 8, 0, 60, 20 }, "Start", function()
		self:DownloadCharacterList()
	end)

	-- Stage: select character and import data
	self.controls.charSelectHeader = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.sectionCharImport, "TOPLEFT" }, { 6, 40, 200, 16 }, "^7Choose character to import data from:")
	self.controls.charSelectHeader.shown = function()
		return self.charImportMode == "SELECTCHAR" or self.charImportMode == "IMPORTING"
	end
	self.controls.charSelectLeagueLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.charSelectHeader, "BOTTOMLEFT" }, { 0, 6, 0, 14 }, "^7League:")
	self.controls.charSelectLeague = new("DropDownControl"):DropDownControl({ "LEFT", self.controls.charSelectLeagueLabel, "RIGHT" }, { 4, 0, 150, 18 }, nil, function(index, value)
		self:BuildCharacterList(value.league)
	end)
	self.controls.charSelect = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.charSelectHeader, "BOTTOMLEFT" }, { 0, 24, 400, 18 })
	self.controls.charSelect.enabled = function()
		return self.charImportMode == "SELECTCHAR"
	end
	self.controls.charImportHeader = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.charSelect, "BOTTOMLEFT" }, { 0, 16, 200, 16 }, "^7Import:")
	self.controls.charImportTree = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.charImportHeader, "RIGHT" }, { 8, 0, 170, 20 }, "Passive Tree and Jewels", function()
		if self.build.spec:CountAllocNodes() > 0 then
			main:OpenConfirmPopup("Character Import", "Importing the passive tree will overwrite your current tree.", "Import", function()
				self:DownloadPassiveTree()
			end)
		else
			self:DownloadPassiveTree()
		end
	end)
	self.controls.charImportTree.enabled = function()
		return self.charImportMode == "SELECTCHAR"
	end
	self.controls.charImportTreeClearJewels = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.charImportTree, "RIGHT" }, { 90, 0, 18 }, "Delete jewels:", nil, "Delete all existing jewels when importing.", true)
	self.controls.charImportItems = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.charImportTree, "LEFT" }, { 0, 36, 110, 20 }, "Items and Skills", function()
		self:DownloadItems()
	end)
	self.controls.charImportItems.enabled = function()
		return self.charImportMode == "SELECTCHAR"
	end
	self.controls.charImportItemsClearSkills = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.charImportItems, "RIGHT" }, { 85, 0, 18 }, "Delete skills:", nil, "Delete all existing skills when importing.", true)
	self.controls.charImportItemsClearItems = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.charImportItems, "RIGHT" }, { 220, 0, 18 }, "Delete equipment:", nil, "Delete all equipped items when importing.\nItems that other item sets use are kept.", true)
	self.controls.charImportItemsIgnoreWeaponSwap = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.charImportItems, "RIGHT" }, { 380, 0, 18 }, "Ignore weapon swap:", nil, "Ignore items and skills in weapon swap.", false)

	-- Build import/export
	self.controls.sectionBuild = new("SectionControl"):SectionControl({ "TOPLEFT", self.controls.sectionCharImport, "BOTTOMLEFT", true }, { 0, 18, 650, 182 }, "Build Sharing")
	self.controls.generateCodeLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.sectionBuild, "TOPLEFT" }, { 6, 14, 0, 16 }, "^7Generate a code to share this build with other Path of Building users:")
	self.controls.generateCode = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.generateCodeLabel, "RIGHT" }, { 4, 0, 80, 20 }, "Generate", function()
		self.controls.generateCodeOut:SetText(common.base64.encode(Deflate(self.build:SaveDB("code"))):gsub("+","-"):gsub("/","_"))
	end)
	self.controls.enablePartyExportBuffs = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.generateCode, "RIGHT" }, { 100, 0, 18 }, "Export Support", function(state)
		self.build.partyTab.enableExportBuffs = state
		self.build.buildFlag = true
	end, "This is for party play, to export support character, it enables the exporting of auras, curses and modifiers to the enemy", false)
	self.controls.generateCodeOut = new("EditControl"):EditControl({ "TOPLEFT", self.controls.generateCodeLabel, "BOTTOMLEFT" }, { 0, 8, 250, 20 }, "", "Code", "%Z")
	self.controls.generateCodeOut.enabled = function()
		return #self.controls.generateCodeOut.buf > 0
	end
	self.controls.generateCodeCopy = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.generateCodeOut, "RIGHT" }, { 8, 0, 60, 20 }, "Copy", function()
		Copy(self.controls.generateCodeOut.buf)
		self.controls.generateCodeOut:SetText("")
	end)
	self.controls.generateCodeCopy.enabled = function()
		return #self.controls.generateCodeOut.buf > 0
	end

	local getExportSitesFromImportList = function()
		local exportWebsites = { }
		for k,v in pairs(buildSites.websiteList) do
			-- if entry has fields needed for Export
			if buildSites.websiteList[k].postUrl and buildSites.websiteList[k].postFields and buildSites.websiteList[k].codeOut then
				table.insert(exportWebsites, v)
			end
		end
		return exportWebsites
	end
	local exportWebsitesList = getExportSitesFromImportList()

	self.controls.exportFrom = new("DropDownControl"):DropDownControl({ "LEFT", self.controls.generateCodeCopy, "RIGHT" }, { 8, 0, 120, 20 }, exportWebsitesList, function(_, selectedWebsite)
		main.lastExportWebsite = selectedWebsite.id
		self.exportWebsiteSelected = selectedWebsite.id
	end)
	self.controls.exportFrom:SelByValue(self.exportWebsiteSelected or main.lastExportWebsite or "Pastebin", "id")
	self.controls.generateCodeByLink = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.exportFrom, "RIGHT" }, { 8, 0, 100, 20 }, "Share", function()
		local exportWebsite = exportWebsitesList[self.controls.exportFrom.selIndex]
		local subScriptId = buildSites.UploadBuild(self.controls.generateCodeOut.buf, exportWebsite)
		if subScriptId then
			self.controls.generateCodeOut:SetText("")
			self.controls.generateCodeByLink.label = "Creating link..."
			launch:RegisterSubScript(subScriptId, function(pasteLink, errMsg)
				self.controls.generateCodeByLink.label = "Share"
				if errMsg then
					main:OpenMessagePopup(exportWebsite.id, "Error creating link:\n"..errMsg)
				else
					self.controls.generateCodeOut:SetText(exportWebsite.codeOut..pasteLink)
				end
			end)
		end
	end)
	self.controls.generateCodeByLink.enabled = function()
		for _, exportSite in ipairs(exportWebsitesList) do
			if #self.controls.generateCodeOut.buf > 0 and self.controls.generateCodeOut.buf:match(exportSite.matchURL) then
				return false
			end
		end
		return #self.controls.generateCodeOut.buf > 0
	end
	self.controls.exportFrom.enabled = function()
		for _, exportSite in ipairs(exportWebsitesList) do
			if #self.controls.generateCodeOut.buf > 0 and self.controls.generateCodeOut.buf:match(exportSite.matchURL) then
				return false
			end
		end
		return #self.controls.generateCodeOut.buf > 0
	end
	self.controls.generateCodeNote = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.generateCodeOut, "BOTTOMLEFT" }, { 0, 4, 0, 14 }, "^7Note: this code can be very long; you can use 'Share' to shrink it.")
	self.controls.importCodeHeader = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.generateCodeNote, "BOTTOMLEFT" }, { 0, 26, 0, 16 }, "^7To import a build, enter URL or code here:")

	local importCodeHandle = function (buf)
		self.importCodeSite = nil
		self.importCodeDetail = ""
		self.importCodeXML = nil
		self.importCodeValid = false
		self.importCodeJson = nil

		if #buf == 0 then
			return
		end

		if not self.build.dbFileName then
			self.controls.importCodeMode.selIndex = 2
		end

		self.importCodeDetail = colorCodes.NEGATIVE.."Invalid input"
		local urlText = buf:gsub("^[%s?]+", ""):gsub("[%s?]+$", "") -- Quick Trim
		if urlText:match("youtube%.com/redirect%?") or urlText:match("google%.com/url%?") then
			local nested_url = urlText:gsub(".*[?&]q=([^&]+).*", "%1")
			urlText = UrlDecode(nested_url)
		end

		for j=1,#buildSites.websiteList do
			if urlText:match(buildSites.websiteList[j].matchURL) then
				self.controls.importCodeIn.text = urlText
				self.importCodeValid = true
				self.importCodeDetail = colorCodes.POSITIVE.."URL is valid ("..buildSites.websiteList[j].label..")"
				self.importCodeSite = j
				if buf ~= urlText then
					self.controls.importCodeIn:SetText(urlText, false)
				end
				return
			end
		end

		-- If we are in dev mode and the string is a json
		if launch.devMode and urlText:match("^%{.*%}$") ~= nil then
			local jsonData, _, errDecode = dkjson.decode(urlText)
			if errDecode then
				self.importCodeDetail = colorCodes.NEGATIVE.."Invalid JSON format (decode error)"
				return
			end
			if not jsonData.character then
				self.importCodeDetail = colorCodes.NEGATIVE.."Invalid JSON format (character missing)"
				return
			end
			jsonData = jsonData.character
			if not jsonData.equipment or not jsonData.passives then
				self.importCodeDetail = colorCodes.NEGATIVE.."Invalid JSON format (equipment or passives missing)"
				return
			end
			self.importCodeJson = jsonData
			self.importCodeDetail = colorCodes.POSITIVE.."JSON is valid"
			self.importCodeValid = true
			return
		end

		local xmlText = Inflate(common.base64.decode(buf:gsub("-","+"):gsub("_","/")))
		if not xmlText then
			return
		end
		if launch.devMode and IsKeyDown("SHIFT") then
			Copy(xmlText)
		end
		self.importCodeValid = true
		self.importCodeDetail = colorCodes.POSITIVE.."Code is valid"
		self.importCodeXML = xmlText
	end

	local importSelectedBuild = function()
		if not self.importCodeValid or self.importCodeFetching then
			return
		end

		if self.controls.importCodeMode.selIndex == 1 then
			main:OpenConfirmPopup("Build Import", colorCodes.WARNING.."Warning:^7 Importing to the current build will erase ALL existing data for this build.", "Import", function()
				self.build:Shutdown()
				self.build:Init(self.build.dbFileName, self.build.buildName, self.importCodeXML, false, self.importCodeSite and self.controls.importCodeIn.buf or nil)
				self.build.viewMode = "TREE"
			end)
		elseif self.controls.importCodeMode.selIndex == 3 then
			-- Import as comparison build
			if self.build.compareTab then
				if self.build.compareTab:ImportBuild(self.importCodeXML, "Imported comparison") then
					self.build.viewMode = "COMPARE"
				else
					main:OpenMessagePopup("Import Error", "Failed to import build for comparison.")
				end
			end
		else
			self.build:Shutdown()
			self.build:Init(false, "Imported build", self.importCodeXML, false, self.importCodeSite and self.controls.importCodeIn.buf or nil)
			self.build.viewMode = "TREE"
		end
	end

	self.controls.importCodeIn = new("EditControl"):EditControl({ "TOPLEFT", self.controls.importCodeHeader, "BOTTOMLEFT" }, { 0, 4, 328, 20 }, "", nil, nil, nil, importCodeHandle, nil, nil, true)
	self.controls.importCodeIn.enterFunc = function()
		if self.importCodeValid then
			self.controls.importCodeGo.onClick()
		end
	end
	self.controls.importCodeState = new("LabelControl"):LabelControl({ "LEFT", self.controls.importCodeIn, "RIGHT" }, { 8, 0, 0, 16 })
	self.controls.importCodeState.label = function()
		return self.importCodeDetail or ""
	end
	self.controls.importCodeMode = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.importCodeIn, "BOTTOMLEFT" }, { 0, 4, 200, 20 }, { "Import to this build", "Import to a new build", "Import as comparison" })
	self.controls.importCodeMode.enabled = function()
		return (self.build.dbFileName or self.controls.importCodeMode.selIndex == 3) and self.importCodeValid
	end
	self.controls.importCodeGo = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.importCodeMode, "RIGHT" }, { 8, 0, 160, 20 }, "Import", function()
		if self.importCodeSite and not self.importCodeXML then
			self.importCodeFetching = true
			local selectedWebsite = buildSites.websiteList[self.importCodeSite]
			buildSites.DownloadBuild(self.controls.importCodeIn.buf, selectedWebsite, function(isSuccess, data)
				self.importCodeFetching = false
				if not isSuccess then
					self.importCodeDetail = colorCodes.NEGATIVE..data
					self.importCodeValid = false
				else
					importCodeHandle(data)
					importSelectedBuild()
				end
			end)
			return
		end

		if self.importCodeJson then
			self:ImportPassiveTreeAndJewels(self.importCodeJson)
			self.build.calcsTab:BuildOutput()
			self:ImportItemsAndSkills(self.importCodeJson)
			return
		end

		importSelectedBuild()
	end)
	self.controls.importCodeGo.label = function ()
		return self.importCodeFetching and "Retrieving paste.." or "Import"
	end
	self.controls.importCodeGo.enabled = function()
		return self.importCodeValid and not self.importCodeFetching
	end
	self.controls.importCodeGo.enterFunc = function()
		if self.importCodeValid then
			self.controls.importCodeGo.onClick()
		end
	end

	-- Path of Exile 2 BuildPlanner export
	local BuildExportPoE2 = require("Modules.BuildExportPoE2")
	local function updateBuildPlannerPath()
		if not self.controls.poe2ExportPath then return end
		local buildName = self.controls.buildPlannerBuildName.buf ~= "" and self.controls.buildPlannerBuildName.buf or self.controls.buildPlannerBuildName.placeholder
		local spec = self.build.treeTab and self.build.treeTab.specList[self.exportSpecIndex]
		self.controls.poe2ExportPath:SetText(BuildExportPoE2.BuildPath(buildName, spec and spec.treeVersion, self.controls.poe2ExportPath.buf))
	end
	self.controls.sectionPoE2Export = new("SectionControl"):SectionControl({ "TOPLEFT", self.controls.sectionBuild, "BOTTOMLEFT", true }, { 0, 18, 650, 384 }, "In-game build planner")
	self.controls.poe2ExportDesc = new("LabelControl"):LabelControl({"TOPLEFT",self.controls.sectionPoE2Export,"TOPLEFT"}, {6, 14, 0, 16}, "^7Save this build as a .build file the in-game build planner can load, or import a tree from one.")
	self.controls.poe2ExportDesc2 = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.poe2ExportDesc, "BOTTOMLEFT" }, { 0, 2, 0, 14 }, "^8Each file holds one passive tree, one skill set and one item set.")

	self.controls.buildPlannerBuildName = new("EditControl"):EditControl({ "TOPLEFT", self.controls.poe2ExportDesc2, "BOTTOMLEFT" }, { 0, 8, 200, 20 }, nil, "Build name", nil, nil, function()
		updateBuildPlannerPath()
	end)
	self.controls.buildPlannerBuildName:SetPlaceholder("Unnamed Build")
	self.controls.buildPlannerAuthorName = new("EditControl"):EditControl({"LEFT",self.controls.buildPlannerBuildName,"RIGHT"}, {8, 0, 200, 20}, nil, "Author name", nil, nil)
	self.controls.buildPlannerAuthorName:SetPlaceholder("Author")
	self.controls.buildPlannerTreeLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.buildPlannerBuildName, "BOTTOMLEFT" }, { 0, 8, 0, 16 }, "^7Tree")
	self.controls.buildPlannerSkillLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.buildPlannerBuildName, "BOTTOMLEFT" }, { 188, 8, 0, 16 }, "^7Skill")
	self.controls.buildPlannerItemLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.buildPlannerBuildName, "BOTTOMLEFT" }, { 376, 8, 0, 16 }, "^7Item")
	self.controls.buildPlannerSpec = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.buildPlannerTreeLabel, "BOTTOMLEFT" }, { 0, 2, 180, 20 }, {}, function(index, value)
		self.exportSpecIndex = value.key
		updateBuildPlannerPath()
	end, "^7Which passive tree to export")
	self.controls.buildPlannerSkillSet = new("DropDownControl"):DropDownControl({ "LEFT", self.controls.buildPlannerSpec, "RIGHT" }, { 8, 0, 180, 20 }, {}, function(index, value)
		self.exportSkillSetId = value.key
	end, "^7Which skill set to export")
	self.controls.buildPlannerItemSet = new("DropDownControl"):DropDownControl({ "LEFT", self.controls.buildPlannerSkillSet, "RIGHT" }, { 8, 0, 180, 20 }, {}, function(index, value)
		self.exportItemSetId = value.key
	end, "^7Which item set to export")
	self.controls.buildPlannerUseGeneratedItemText = new("CheckBoxControl"):CheckBoxControl({ "TOPLEFT", self.controls.buildPlannerSpec, "BOTTOMLEFT" }, { 0, 2, 18 }, "Generated text for empty item notes", function()
		self.build.modFlag = true
	end, "^7For items without a note, generate a note that contains the current mods, item name and item base", true)
	self.controls.buildPlannerUseGeneratedItemText.labelRight = true
	self:RefreshBuildPlannerSets()

	self.controls.buildPlannerDescLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.buildPlannerSpec, "BOTTOMLEFT" }, { 0, 28, 0, 16 }, "^7Description:")
	self.controls.buildPlannerDescription = new("EditControl"):EditControl({"TOPLEFT",self.controls.buildPlannerDescLabel,"BOTTOMLEFT"}, {0, 8, 560, 64}, "", nil, "^%C\t\n", nil, nil, 16)
	self.controls.poe2ExportPath = new("EditControl"):EditControl({ "TOPLEFT", self.controls.buildPlannerDescription, "BOTTOMLEFT" }, { 0, 8, 560, 20 }, BuildExportPoE2.BuildPath(self.controls.buildPlannerBuildName.placeholder), "Path", nil, 260)
	updateBuildPlannerPath()
	self.controls.poe2ExportPath.shown = function() return self.controls.poe2ExportShowPath.state end
	self.controls.poe2ExportPathDisplay = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.buildPlannerDescription, "BOTTOMLEFT" }, { 0, 10, 0, 16 }, function()
		return "^8Save location: " .. BuildExportPoE2.DisplayPath(self.controls.poe2ExportPath.buf)
	end)
	self.controls.poe2ExportPathDisplay.shown = function() return not self.controls.poe2ExportShowPath.state end
	local function displayPath(path)
		return self.controls.poe2ExportShowPath.state and path or BuildExportPoE2.DisplayPath(path)
	end
	self.controls.poe2ExportOpenFolder = new("ButtonControl"):ButtonControl({ "TOPLEFT", self.controls.buildPlannerDescription, "BOTTOMLEFT" }, { 0, 36, 110, 20 }, "Open Folder", function()
		local path = self.controls.poe2ExportPath.buf
		local directory = path:match("^(.*[/\\])") or "."
		local err = OpenURL(directory)
		if err then
			main:OpenMessagePopup("Error", "Couldn't open the folder:\n" .. displayPath(directory) .. "\n\n" .. err)
		end
	end)
	self.controls.poe2ExportOpenFolder.tooltipText = "^7Open the build planner save folder."
	self.controls.poe2ExportShowPath = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.poe2ExportOpenFolder, "RIGHT" }, { 120, 1, 18 }, "Show full path", nil, "^7Reveal the editable absolute save path.", false)
	self.controls.poe2ExportSave = new("ButtonControl"):ButtonControl({ "TOPLEFT", self.controls.buildPlannerDescription, "BOTTOMLEFT" }, { 0, 64, 140, 20 }, "Export Selected Sets", function()
		local path = self.controls.poe2ExportPath.buf
		local function doWrite()
			local ok, err = BuildExportPoE2.WriteFile(self.build, path, self:GetBuildPlannerMetadata(), {
				specIndex = self.exportSpecIndex,
				skillSetId = self.exportSkillSetId,
				itemSetId = self.exportItemSetId,
			})
			if not ok then
				main:OpenMessagePopup("Error", "Couldn't save the build file to:\n" .. displayPath(path) .. "\n\n" .. err .. "\nMake sure the save folder exists and is writable.")
			else
				main:OpenMessagePopup("Success", string.format("Build file exported successfully to:\n%s", displayPath(path)))
				self:RefreshBuildPlannerFiles()
			end
		end
		-- Confirm overwrite if the file already exists.
		local existing = io.open(path, "r")
		if existing then
			existing:close()
			main:OpenConfirmPopup("Overwrite?", "A file already exists at:\n" .. displayPath(path) .. "\n\nOverwrite it?", "Overwrite", doWrite)
		else
			doWrite()
		end
	end)
	self.controls.poe2ExportSave.enabled = function()
		return self.controls.poe2ExportPath.buf and self.controls.poe2ExportPath.buf ~= ""
	end
	self.controls.poe2ExportSave.tooltipText = "^7Writes a single file containing the three sets picked above."
	self.controls.poe2ExportSaveAll = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.poe2ExportSave, "RIGHT" }, { 8, 0, 140, 20 }, "Export All Loadouts", function()
		local path = self.controls.poe2ExportPath.buf
		local loadouts = BuildExportPoE2.GetLoadouts(self.build)
		local function doWrite()
			local written, errors = BuildExportPoE2.WriteAllLoadouts(self.build, path, self:GetBuildPlannerMetadata(), loadouts)
			local displayedPaths = {}
			for _, writtenPath in ipairs(written) do
				t_insert(displayedPaths, displayPath(writtenPath))
			end
			local msg = s_format("Wrote %d file(s):\n%s", #written, t_concat(displayedPaths, "\n"))
			if #errors > 0 then
				msg = msg .. s_format("\n\n%d failed:\n%s", #errors, t_concat(errors, "\n"))
			end
			main:OpenMessagePopup("Loadout export", msg)
			self:RefreshBuildPlannerFiles()
		end
		local existingFiles = {}
		for _, loadout in ipairs(loadouts) do
			local spec = BuildExportPoE2.ResolveSelection(self.build, loadout)
			local loadoutPath = BuildExportPoE2.LoadoutPath(path, loadout.fileName or loadout.name, spec and spec.treeVersion)
			local existing = io.open(loadoutPath, "r")
			if existing then
				existing:close()
				t_insert(existingFiles, loadoutPath:match("([^/\\]+)$"))
			end
		end
		if #existingFiles > 0 then
			main:OpenConfirmPopup("Overwrite?",
				s_format("%d file(s) already exist:\n%s\n\nOverwrite them?", #existingFiles, t_concat(existingFiles, "\n")),
				"Overwrite", doWrite)
		else
			doWrite()
		end
	end)
	self.controls.poe2ExportSaveAll.enabled = function()
		return self.controls.poe2ExportPath.buf and self.controls.poe2ExportPath.buf ~= ""
	end
	self.controls.poe2ExportSaveAll.tooltipText = "^7Exports one file per loadout. The loadout name is appended to each filename."

	self.controls.poe2ImportLabel = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.poe2ExportSave, "BOTTOMLEFT" }, { 0, 12, 0, 16 }, "^7Import a passive tree or skills from a .build file in the save folder:")
	self.controls.poe2ImportFile = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.poe2ImportLabel, "BOTTOMLEFT" }, { 0, 4, 360, 20 }, {}, nil, "^7.build files in the save folder")
	self.controls.poe2ImportRefresh = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.poe2ImportFile, "RIGHT" }, { 8, 0, 70, 20 }, "Refresh", function()
		self:RefreshBuildPlannerFiles()
	end)
	self.controls.poe2ImportGo = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.poe2ImportRefresh, "RIGHT" }, { 8, 0, 80, 20 }, "Import Tree", function()
		self:ImportBuildPlannerTree(self.controls.poe2ImportFile:GetSelValue().path)
	end)
	self.controls.poe2ImportGo.enabled = function()
		return self.controls.poe2ImportFile:GetSelValue() ~= nil
	end
	self.controls.poe2ImportGo.tooltipText = "^7Adds the file's passive tree to this build as a new tree."
	self.controls.poe2ImportSkills = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.poe2ImportGo, "RIGHT" }, { 8, 0, 90, 20 }, "Import Skills", function()
		self:ImportBuildPlannerSkills(self.controls.poe2ImportFile:GetSelValue().path)
	end)
	self.controls.poe2ImportSkills.enabled = self.controls.poe2ImportGo.enabled
	self.controls.poe2ImportSkills.tooltipText = "^7Adds the file's skills to this build as a new skill set."
	self:RefreshBuildPlannerFiles()

	-- validate the status of the api the first time
	self:RefreshAuthStatus()
	return self
end

-- Metadata shared by both export buttons.
function ImportTabClass:GetBuildPlannerMetadata()
	return {
		name = self.controls.buildPlannerBuildName.buf ~= "" and self.controls.buildPlannerBuildName.buf or self.controls.buildPlannerBuildName.placeholder,
		author = self.controls.buildPlannerAuthorName.buf ~= "" and self.controls.buildPlannerAuthorName.buf or self.controls.buildPlannerAuthorName.placeholder,
		description = self.controls.buildPlannerDescription.buf,
		useGeneratedItemText = self.controls.buildPlannerUseGeneratedItemText.state,
	}
end

function ImportTabClass:RefreshBuildPlannerFiles()
	local BuildExportPoE2 = require("Modules.BuildExportPoE2")
	local dir = self.controls.poe2ExportPath.buf:match("^(.*[/\\])") or BuildExportPoE2.DefaultDir()
	self.controls.poe2ImportFile:SetList(BuildExportPoE2.ListBuildFiles(dir))
	self.controls.poe2ImportFile.selIndex = nil
	self.controls.poe2ImportFile:SetSel(1)
end

function ImportTabClass:ImportBuildPlannerTree(path)
	local BuildExportPoE2 = require("Modules.BuildExportPoE2")
	local buildTable, err = BuildExportPoE2.ReadFile(path)
	if not buildTable then
		main:OpenMessagePopup("Import Error", err)
		return
	end
	local treeTab = self.build.treeTab
	local spec = new("PassiveSpec"):PassiveSpec(self.build, latestTreeVersion)
	spec.title = type(buildTable.name) == "string" and buildTable.name or nil
	-- classes sharing a start node can't be told apart, so prefer the build's current class
	spec:SelectClass(self.build.spec.curClassId)
	local unknown, disconnected, foundAscendancy = BuildExportPoE2.ImportTree(spec, buildTable)
	t_insert(treeTab.specList, spec)
	treeTab:SetActiveSpec(#treeTab.specList)
	treeTab.modFlag = true
	spec:AddUndoState()
	self:RefreshBuildPlannerSets()

	local warnings = { }
	if not buildTable.ascendancy then
		t_insert(warnings, "The file has no ascendancy, so the class was guessed from the tree as " .. spec.curClassName .. ".")
	elseif not foundAscendancy then
		t_insert(warnings, s_format("Unknown ascendancy '%s', so the class was guessed from the tree as %s.", tostring(buildTable.ascendancy), spec.curClassName))
	end
	if #unknown > 0 then
		t_insert(warnings, s_format("%d unknown passive(s) were skipped.", #unknown))
	end
	if disconnected > 0 then
		t_insert(warnings, s_format("%d passive(s) aren't connected to the class start and were skipped.", disconnected))
	end
	if #warnings > 0 then
		main:OpenMessagePopup("Tree Import", t_concat(warnings, "\n"))
	end
end

function ImportTabClass:ImportBuildPlannerSkills(path)
	local BuildExportPoE2 = require("Modules.BuildExportPoE2")
	local buildTable, err = BuildExportPoE2.ReadFile(path)
	if not buildTable then
		main:OpenMessagePopup("Import Error", err)
		return
	end
	local skillsTab = self.build.skillsTab
	local skillSet = skillsTab:NewSkillSet(nil, type(buildTable.name) == "string" and buildTable.name or nil)
	local unknown = BuildExportPoE2.ImportSkills(skillsTab, skillSet, buildTable)
	skillsTab:SetActiveSkillSet(skillSet.id)
	skillsTab:AddUndoState()
	self:RefreshBuildPlannerSets()

	if #unknown > 0 then
		main:OpenMessagePopup("Skill Import", s_format("%d unknown gem(s) were skipped:\n%s", #unknown, t_concat(unknown, "\n")))
	end
end

-- Rebuild the three set dropdowns
function ImportTabClass:RefreshBuildPlannerSets()
	local build = self.build
	if not (build and build.treeTab and build.skillsTab and build.itemsTab) then return end

	-- these shouldn't really ever be empty as even a fresh build will have default sets active
	local treeList = {}
	for index, spec in ipairs(build.treeTab.specList) do
		t_insert(treeList, { label = spec.title or "Default", key = index })
	end

	local skillList = {}
	for _, setId in ipairs(build.skillsTab.skillSetOrderList) do
		local skillSet = build.skillsTab.skillSets[setId]
		if skillSet then
			t_insert(skillList, { label = skillSet.title or "Default", key = setId })
		end
	end

	local itemList = {}
	for _, setId in ipairs(build.itemsTab.itemSetOrderList) do
		local itemSet = build.itemsTab.itemSets[setId]
		if itemSet then
			t_insert(itemList, { label = itemSet.title or "Default", key = setId })
		end
	end

	self.controls.buildPlannerSpec:SetList(treeList)
	self.controls.buildPlannerSkillSet:SetList(skillList)
	self.controls.buildPlannerItemSet:SetList(itemList)

	-- ensure selected index is in bounds and that something is selected
	self.controls.buildPlannerSpec.selIndex = nil
	self.controls.buildPlannerSkillSet.selIndex = nil
	self.controls.buildPlannerItemSet.selIndex = nil
	self.controls.buildPlannerSpec:SetSel(1)
	self.controls.buildPlannerSkillSet:SetSel(1)
	self.controls.buildPlannerItemSet:SetSel(1)
end
function ImportTabClass:RefreshAuthStatus()
	main.api:ValidateAuth(function(valid, updateSettings)
			if valid then
				if self.charImportMode == "AUTHENTICATION" then
					self.charImportMode = "GETACCOUNTNAME"
					self.charImportStatus = "Authenticated"
				end
				if updateSettings then
					self:SaveApiSettings()
				end
			else
				self.charImportMode = "AUTHENTICATION"
				self.charImportStatus = colorCodes.WARNING.."Not authenticated"
			end
		end)
end

function ImportTabClass:SaveApiSettings()
	main.lastToken = main.api.authToken
	main.lastRefreshToken = main.api.refreshToken
	main.tokenExpiry = main.api.tokenExpiry
	main:SaveSettings()
end

function ImportTabClass:Load(xml, fileName)
	self.lastRealm = xml.attrib.lastRealm
	self.controls.accountRealm:SelByValue(self.lastRealm or main.lastRealm or "PC", "id")
	self.lastLeague = xml.attrib.lastLeague
	self.controls.charSelectLeague:SelByValue(self.lastLeague or "Standard", "id")
	self.lastAccountHash = xml.attrib.lastAccountHash
	self.importLink = xml.attrib.importLink
	self.controls.enablePartyExportBuffs.state = xml.attrib.exportParty == "true"
	self.build.partyTab.enableExportBuffs = self.controls.enablePartyExportBuffs.state
	self.controls.buildPlannerUseGeneratedItemText.state = xml.attrib.useGeneratedItemText ~= "false"
	if self.lastAccountHash then
		for accountName in pairs(main.gameAccounts) do
			if common.sha1(accountName) == self.lastAccountHash then
				self.controls.accountName:SetText(accountName)
			end
		end
	end
	self.lastCharacterHash = xml.attrib.lastCharacterHash
end

function ImportTabClass:Save(xml)
	xml.attrib = {
		lastRealm = self.lastRealm,
		lastLeague = self.lastLeague,
		lastAccountHash = self.lastAccountHash,
		lastCharacterHash = self.lastCharacterHash,
		exportParty = tostring(self.controls.enablePartyExportBuffs.state),
		useGeneratedItemText = tostring(self.controls.buildPlannerUseGeneratedItemText.state),
		importLink = self.importLink
	}

	if self.build.importLink then
		xml.attrib.importLink = self.build.importLink
	end
	-- Gets rid of erroneous, potentially infinitely nested full base64 XML stored as an import link
	xml.attrib.importLink = (xml.attrib.importLink and xml.attrib.importLink:len() < 100) and xml.attrib.importLink or nil
end

function ImportTabClass:Draw(viewPort, inputEvents)
	self.x = viewPort.x
	self.y = viewPort.y
	self.width = viewPort.width
	self.height = viewPort.height

	self:ProcessControlsInput(inputEvents, viewPort)

	main:DrawBackground(viewPort)

	self:DrawControls(viewPort)
end

function ImportTabClass:DownloadCharacterList()
	function FindMatchingStandardLeague(league)
		-- Find a Standard league name for a given league name
		-- Reference https://api.pathofexile.com/league?realm=pc
		if string.find(league, "Hardcore") then
			return "Hardcore"
		elseif string.find(league, "HC SSF") then
			-- includes Ruthless "HC SSF R "
			return "SSF Hardcore"
		elseif string.find(league, "SSF") then
			-- Any non HardCore SSF's - includes Ruthless "SSF R "
			return "SSF Standard"
		else
			-- normal league and ruthless league (Sanctum, Ruthless Sanctum)
			return "Standard"
		end
	end

	self.charImportMode = "DOWNLOADCHARLIST"
	self.charImportStatus = "Retrieving character list..."
	local realm = realmList[self.controls.accountRealm.selIndex]
	main.api:DownloadCharacterList(realm.realmCode, function(body, errMsg, updateSettings)
		if updateSettings then
			self:SaveApiSettings()
		end
		if errMsg == main.api.ERROR_NO_AUTH then
			self.charImportMode = "AUTHENTICATION"
			self.charImportStatus = colorCodes.WARNING.."Not authenticated"
			return
		elseif errMsg == "Response code: 401" then
			self.charImportStatus = colorCodes.NEGATIVE.."Sign-in is required."
			self.charImportMode = "GETSESSIONID"
			return
		elseif errMsg == "Response code: 403" then
			self.charImportStatus = colorCodes.NEGATIVE.."Account profile is private."
			self.charImportMode = "GETSESSIONID"
			return
		elseif errMsg == "Response code: 404" then
			self.charImportStatus = colorCodes.NEGATIVE.."Account name is incorrect."
			self.charImportMode = "GETACCOUNTNAME"
			return
		elseif errMsg == "Response code: 429" then
			self.charImportStatus = function() return colorCodes.NEGATIVE.."Requests are being sent too fast, try again in " .. tostring(m_max(0, body - os.time())) .. " seconds." end
			self.charImportMode = "GETACCOUNTNAME"
			return
		elseif errMsg then
			self.charImportStatus = colorCodes.NEGATIVE.."Error retrieving character list, try again ("..errMsg:gsub("\n"," ")..")"
			self.charImportMode = "GETACCOUNTNAME"
			return
		end
		local charList, _pos, errDecode = dkjson.decode(body)
		if errDecode then
			self.charImportStatus = colorCodes.NEGATIVE.."Error processing character list, try again later"
			self.charImportMode = "GETACCOUNTNAME"
			return
		end
		charList = charList.characters
		--ConPrintTable(charList)
		if #charList == 0 then
			self.charImportStatus = colorCodes.NEGATIVE.."The account has no characters to import."
			self.charImportMode = "GETACCOUNTNAME"
			return
		end

		self.charImportStatus = "Character list successfully retrieved."
		self.charImportMode = "SELECTCHAR"
		self.lastRealm = realm.id
		main.lastRealm = realm.id
		local leagueList = { }
		for i, char in ipairs(charList) do
			-- validate if the class have internal class
			if self.build.latestTree.internalAscendNameMap[char.class] ~= nil then
				char.class = self.build.latestTree.internalAscendNameMap[char.class].ascendClass.name
			end
			if not isValueInArray(leagueList, char.league) then
				t_insert(leagueList, char.league)
			end
		end
		table.sort(leagueList)
		charSelectLeague = self.controls.charSelectLeague
		wipeTable(self.controls.charSelectLeague.list)
		for _, league in ipairs(leagueList) do
			t_insert(self.controls.charSelectLeague.list, {
				label = league,
				league = league,
			})
		end
		t_insert(self.controls.charSelectLeague.list, {
			label = "All",
		})
		-- set the league combo to the last used if possible, used for previously imported characters
			if self.lastLeague then
				charSelectLeague:SelByValue(self.lastLeague, "league")
				-- check that it worked
				if charSelectLeague:GetSelValueByKey("league") ~= self.lastLeague then
					-- League maybe over, Character will be in standard
					local standardLeagueName = FindMatchingStandardLeague(self.lastLeague)
					self.controls.charSelectLeague:SelByValue(standardLeagueName, "league")
					if charSelectLeague:GetSelValueByKey("league") ~= standardLeagueName then
						-- give up and select the first entry. Ruthless mode may not have Standard equivalents
						charSelectLeague.selIndex = 1
					else
						self.lastLeague = standardLeagueName
					end
				end
			else
				if self.controls.charSelectLeague.selIndex > #self.controls.charSelectLeague.list then
					self.controls.charSelectLeague.selIndex = 1
				end
		end
		self.lastCharList = charList
		self:BuildCharacterList(self.controls.charSelectLeague:GetSelValueByKey("league"))
	end)
end

function ImportTabClass:BuildCharacterList(league)
	wipeTable(self.controls.charSelect.list)
	for i, char in ipairs(self.lastCharList) do
		if not league or char.league == league then
			charLvl = char.level or 0
			charLeague = char.league or "?"
			charName = char.name or "?"
			charClass = char.class or "?"

			classColor = colorCodes.DEFAULT
			if charClass ~= "?" then
				local tree = main:LoadTree(latestTreeVersion)
				local ascendClass = tree and tree.ascendNameMap[charClass]
				local baseClassName = ascendClass and ascendClass.class.name
				classColor = colorCodes[charClass:upper()] or (baseClassName and colorCodes[baseClassName:upper()]) or "^7"
			end

			local detail
			if league == nil then
				detail = string.format("%s%s ^x808080lvl %d in %s", classColor, charClass, charLvl, charLeague)
			else
				detail = string.format("%s%s ^x808080lvl %d", classColor, charClass, charLvl)
			end
			t_insert(self.controls.charSelect.list, {
				label = charName,
				char = char,
				searchFilter = charName.." "..charClass,
				detail = detail
			})
		end
	end
	table.sort(self.controls.charSelect.list, function(a,b)
		return a.char.name:lower() < b.char.name:lower()
	end)
	self.controls.charSelect.selIndex = 1
	if self.lastCharacterHash then
		for i, char in ipairs(self.controls.charSelect.list) do
			if common.sha1(char.char.name) == self.lastCharacterHash then
				self.controls.charSelect.selIndex = i
				break
			end
		end
	end
end

function ImportTabClass:DownloadCharacter(callback)
	self.charImportMode = "IMPORTING"
	self.charImportStatus = "Retrieving character data..."
	local realm = realmList[self.controls.accountRealm.selIndex]
	local charSelect = self.controls.charSelect
	local charData = charSelect.list[charSelect.selIndex].char
	main.api:DownloadCharacter(realm.realmCode, charData.name, function(body, errMsg, updateSettings)
		self.charImportMode = "SELECTCHAR"
		if updateSettings then
			self:SaveApiSettings()
		end
		if errMsg then
			if errMsg == main.api.ERROR_NO_AUTH then
				self.charImportMode = "AUTHENTICATION"
				self.charImportStatus = colorCodes.WARNING.."Not authenticated"
				return
			elseif errMsg == "Response code: 429" then
				self.charImportStatus = function() return colorCodes.NEGATIVE.."Requests are being sent too fast, try again in " .. tostring(m_max(0, body - os.time())) .. " seconds." end
				self.charImportMode = "GETACCOUNTNAME"
				return
			else
				self.charImportStatus = colorCodes.NEGATIVE.."Error importing character data, try again ("..errMsg:gsub("\n"," ")..")"
				return
			end
		elseif body == "false" then
			self.charImportStatus = colorCodes.NEGATIVE.."Failed to retrieve character data, try again."
			return
		end
		self.lastCharacterHash = common.sha1(charData.name)
		if not self.lastLeague then
			self.lastLeague = charSelectLeague:GetSelValueByKey("league")
		end
		--local out = io.open("get-passive-skills.json", "w")
		--out:write(json)
		--out:close()
		local fullCharData, _pos, errParsing = dkjson.decode(body)
		--local out = io.open("get-passive-skills.json", "w")
		--writeLuaTable(out, charPassiveData, 1)
		--out:close()

		if errParsing then
			self.charImportStatus = colorCodes.NEGATIVE.."Error processing character data, try again later."
			return
		end
		fullCharData = fullCharData.character
		charSelect.list[charSelect.selIndex].char = fullCharData
		callback(fullCharData)
	end)
end

function ImportTabClass:DownloadPassiveTree()
	self:DownloadCharacter(function(charData)
		self:ImportPassiveTreeAndJewels(charData)
	end)
end

function ImportTabClass:DownloadItems()
	self:DownloadCharacter(function(charData)
		self:ImportItemsAndSkills(charData)
	end)
end

function ImportTabClass:ImportQuestRewardConfig(questStats)
	local configTab = self.build.configTab

	-- Reduce a stat line to a numberless key + value (e.g. "+30 to [Spirit|Spirit]" -> "+# to spirit", 30)
	local function statKey(text)
		text = escapeGGGString(text):lower():gsub("^%s+", ""):gsub("%s+$", "")
		return tradeHelpers.modLineTemplate(text), tradeHelpers.modLineValue(text) or 0
	end

	local updated = false
	for _, stat in ipairs(questStats) do
		local key, value = statKey(stat)
		if key == "# broken boss faces" and configTab.placeholder.configBossFaceBroken ~= value then
			configTab.placeholder.configBossFaceBroken = value
			updated = true
		end
	end

	if updated then
		configTab:BuildModList()
		configTab:UpdateControls()
		configTab.modFlag = true
		self.build.buildFlag = true
	end
end

function ImportTabClass:ImportPassiveTreeAndJewels(charData)
	local charPassiveData = charData.passives
	self.charImportStatus = colorCodes.POSITIVE.."Passive tree and jewels successfully imported."
	self.build.spec.jewel_data = copyTable(charPassiveData.jewel_data)
	--ConPrintTable(charPassiveData)
	if self.controls.charImportTreeClearJewels.state then
		for _, slot in pairs(self.build.itemsTab.slots) do
			if slot.selItemId ~= 0 and slot.nodeId then
				self.build.itemsTab.build.spec.ignoreAllocatingSubgraph = true -- ignore allocated cluster nodes on Import when Delete Jewel is true, clean slate
				self.build.itemsTab:DeleteItem(self.build.itemsTab.items[slot.selItemId])
			end
		end
	end
	for _, itemData in ipairs(charData.jewels) do
		self:ImportItem(itemData)
	end
	self.build.itemsTab:PopulateSlots()
	self.build.itemsTab:AddUndoState()

	local hashes = copyTable(charPassiveData.hashes, true)
	local weaponSets = {}
	for setName, nodesId in pairs(charPassiveData.specialisations) do
		local weaponSet = tonumber(setName:match("^set(%d)"))
		for _, nodeId in ipairs(nodesId) do
			weaponSets[nodeId] = weaponSet
			t_insert(hashes, nodeId)
		end
	end

	local variantOverrides = {}
	local tree = main:LoadTree(latestTreeVersion)
	for skillId, nodeInfo in pairs(charPassiveData.skill_overrides) do
		local id = tonumber(skillId)
		local node = id and tree.nodes[id]
		if node and node.isMultipleChoiceVariant then
			local matched = false
			for _, option in ipairs(node.options) do
				if option.dn == nodeInfo.name then
					variantOverrides[id] = { variantEffectId = option.effectId }
					matched = true
					break
				end
			end
			if not matched then
				ConPrintf("[ImportPassiveTreeAndJewels] Unknown variant '%s' for node %s", tostring(nodeInfo.name), tostring(skillId))
			end
		end
	end

	self.build.spec:ImportFromNodeList(charData.class, nil, nil, charPassiveData.alternate_ascendancy or 0, hashes, weaponSets, variantOverrides, charPassiveData.mastery_effects or {}, latestTreeVersion)

	-- workaround to update the ui to last option
	self.build.treeTab.controls.versionSelect.selIndex = #self.build.treeTab.treeVersions
	-- attributes nodes
	for skillId, nodeInfo in pairs(charPassiveData.skill_overrides) do
		local id = tonumber(skillId)
		local changeAttributeIndex = self.build.spec:GetAttributeIndexForNodeId(id, nodeInfo.name)
		
		if changeAttributeIndex > 0 then
			self.build.spec:SwitchAttributeNode(id, changeAttributeIndex)
		end
	end
	-- Applies the overrides before timeless jewel conquests add to them
	self.build.spec:BuildAllDependsAndPaths()

	self.build.spec:AddUndoState()
	self:ImportQuestRewardConfig(charPassiveData.quest_stats)
	if not self.lastLeague then
		self.lastLeague = charSelectLeague and charSelectLeague:GetSelValueByKey("league")
	end
	self.build.characterLevel = charData.level
	self.build.characterLevelAutoMode = false
	self.build.configTab:UpdateLevel()
	self.build.controls.characterLevel:SetText(charData.level)
	self.build:EstimatePlayerProgress()
	self.build.configTab.varControls["resistancePenalty"]:SetSel(self.build.Act or 1)
	self.build.buildFlag = true
	main:SetWindowTitleSubtext(string.format("%s (%s, %s, %s)", self.build.buildName, charData.name, charData.class, charData.league))
end

local SOCKET_GROUP_REIMPORT_KEY_SEPARATOR = "\31"

local function getSocketGroupReimportKey(socketGroup)
	-- Use a rarely-used separator to avoid accidental collisions when concatenating fields.
	local gemNameParts = { }
	for _, gem in ipairs(socketGroup.gemList) do
		t_insert(gemNameParts, (gem.nameSpec or ""):lower())
	end
	return table.concat({
		tostring(#socketGroup.gemList),
		-- Same-name variants can arrive in a different order on reimport.
		socketGroup.gemList[1] and socketGroup.gemList[1].skillId or "",
		table.concat(gemNameParts, SOCKET_GROUP_REIMPORT_KEY_SEPARATOR),
	}, SOCKET_GROUP_REIMPORT_KEY_SEPARATOR)
end

local function snapshotSocketGroupReimportState(socketGroup, isMainGroup)
	local gemStates = { }
	for gemIndex, gem in ipairs(socketGroup.gemList) do
		gemStates[gemIndex] = {
			enabled = gem.enabled,
			count = gem.count,
			statSet = gem.statSet and copyTable(gem.statSet),
			statSetCalcs = gem.statSetCalcs and copyTable(gem.statSetCalcs),
			skillPart = gem.skillPart,
			skillPartCalcs = gem.skillPartCalcs,
			skillStageCount = gem.skillStageCount,
			skillStageCountCalcs = gem.skillStageCountCalcs,
			skillMineCount = gem.skillMineCount,
			skillMineCountCalcs = gem.skillMineCountCalcs,
			skillMinion = gem.skillMinion,
			skillMinionCalcs = gem.skillMinionCalcs,
			skillMinionItemSet = gem.skillMinionItemSet,
			skillMinionItemSetCalcs = gem.skillMinionItemSetCalcs,
			skillMinionSkill = gem.skillMinionSkill,
			skillMinionSkillCalcs = gem.skillMinionSkillCalcs,
			skillMinionSkillStatSetIndexLookup = gem.skillMinionSkillStatSetIndexLookup and copyTable(gem.skillMinionSkillStatSetIndexLookup),
			skillMinionSkillStatSetIndexLookupCalcs = gem.skillMinionSkillStatSetIndexLookupCalcs and copyTable(gem.skillMinionSkillStatSetIndexLookupCalcs),
			enableGlobal1 = gem.enableGlobal1,
			enableGlobal2 = gem.enableGlobal2,
		}
	end
	return {
		enabled = socketGroup.enabled,
		includeInFullDPS = socketGroup.includeInFullDPS,
		groupCount = socketGroup.groupCount,
		set1 = socketGroup.set1,
		set2 = socketGroup.set2,
		set3 = socketGroup.set3,
		label = socketGroup.label,
		mainActiveSkill = socketGroup.mainActiveSkill,
		mainActiveSkillCalcs = socketGroup.mainActiveSkillCalcs,
		gemStates = gemStates,
		isMainGroup = isMainGroup,
	}
end

local function applyGemReimportState(gem, state)
	gem.enabled = state.enabled
	gem.count = state.count
	gem.statSet = state.statSet and copyTable(state.statSet)
	gem.statSetCalcs = state.statSetCalcs and copyTable(state.statSetCalcs)
	gem.skillPart = state.skillPart
	gem.skillPartCalcs = state.skillPartCalcs
	gem.skillStageCount = state.skillStageCount
	gem.skillStageCountCalcs = state.skillStageCountCalcs
	gem.skillMineCount = state.skillMineCount
	gem.skillMineCountCalcs = state.skillMineCountCalcs
	gem.skillMinion = state.skillMinion
	gem.skillMinionCalcs = state.skillMinionCalcs
	gem.skillMinionItemSet = state.skillMinionItemSet
	gem.skillMinionItemSetCalcs = state.skillMinionItemSetCalcs
	gem.skillMinionSkill = state.skillMinionSkill
	gem.skillMinionSkillCalcs = state.skillMinionSkillCalcs
	gem.skillMinionSkillStatSetIndexLookup = state.skillMinionSkillStatSetIndexLookup and copyTable(state.skillMinionSkillStatSetIndexLookup)
	gem.skillMinionSkillStatSetIndexLookupCalcs = state.skillMinionSkillStatSetIndexLookupCalcs and copyTable(state.skillMinionSkillStatSetIndexLookupCalcs)
	gem.enableGlobal1 = state.enableGlobal1
	gem.enableGlobal2 = state.enableGlobal2
end

local function applySocketGroupReimportState(socketGroup, state)
	socketGroup.enabled = state.enabled
	socketGroup.includeInFullDPS = state.includeInFullDPS
	socketGroup.groupCount = state.groupCount
	socketGroup.set1 = state.set1
	socketGroup.set2 = state.set2
	socketGroup.set3 = state.set3
	socketGroup.label = state.label
	socketGroup.mainActiveSkill = state.mainActiveSkill
	socketGroup.mainActiveSkillCalcs = state.mainActiveSkillCalcs
	if state.gemStates then
		for gemIndex, gemState in ipairs(state.gemStates) do
			if socketGroup.gemList[gemIndex] then
				applyGemReimportState(socketGroup.gemList[gemIndex], gemState)
			end
		end
	end
end

local function isItemInInactiveSet(itemsTab, itemId)
	for itemSetId, itemSet in pairs(itemsTab.itemSets) do
		if itemSetId ~= itemsTab.activeItemSetId then
			for slotName, slot in pairs(itemsTab.slots) do
				if not slot.nodeId and itemSet[slotName].selItemId == itemId then
					return true
				end
			end
		end
	end
	return false
end

function ImportTabClass:ImportItemsAndSkills(charData)
	local charItemData = charData.equipment
	if self.controls.charImportItemsClearItems.state then
		for _, slot in pairs(self.build.itemsTab.slots) do
			if slot.selItemId ~= 0 and not slot.nodeId then
				if isItemInInactiveSet(self.build.itemsTab, slot.selItemId) then
					-- Another item set still uses this item, so only unequip it here
					slot:SetSelItemId(0)
					self.build.buildFlag = true
				else
					self.build.itemsTab:DeleteItem(self.build.itemsTab.items[slot.selItemId])
				end
			end
		end
		for _, slotName in ipairs(self.build.itemsTab.runeSlotOrder) do
			self.build.itemsTab.runeSlots[slotName]:SelByValue("None", "name")
			self.build.itemsTab.activeItemSet[slotName].runeName = "None"
		end
	end

	local mainSkillEmpty = #self.build.skillsTab.socketGroupList == 0
	local skillOrder
	local preservedSocketGroupStateByKey
	if self.controls.charImportItemsClearSkills.state then
		skillOrder = { }
		preservedSocketGroupStateByKey = { }
		for _, socketGroup in ipairs(self.build.skillsTab.socketGroupList) do
			for _, gem in ipairs(socketGroup.gemList) do
				if gem.grantedEffect and not gem.grantedEffect.support then
					t_insert(skillOrder, gem.grantedEffect.name)
				end
			end
		end
		for index, socketGroup in ipairs(self.build.skillsTab.socketGroupList) do
			local key = getSocketGroupReimportKey(socketGroup)
			preservedSocketGroupStateByKey[key] = preservedSocketGroupStateByKey[key] or { }
			t_insert(preservedSocketGroupStateByKey[key], snapshotSocketGroupReimportState(socketGroup, index == self.build.mainSocketGroup))
		end
		wipeTable(self.build.skillsTab.socketGroupList)
		self.build.skillsTab.controls.groupList.selIndex = nil
		self.build.skillsTab.controls.groupList.selValue = nil
		self.build.skillsTab:SetDisplayGroup()
	end
	self.charImportStatus = colorCodes.POSITIVE.."Items and skills successfully imported."
	--ConPrintTable(charItemData)
	for _, itemData in ipairs(charItemData) do
		self:ImportItem(itemData)
	end

	-- Several default attacks share a name. Resolve variants from the same weapon pairs as CalcSetup.
	local defaultSkills = { }
	local itemsTab = self.build.itemsTab
	for set = 1, itemsTab:GetWeaponSetCount() do
		local mainItem = itemsTab.items[itemsTab.activeItemSet[weaponSetSlotName("Weapon 1", set)].selItemId]
		local offItem = itemsTab.items[itemsTab.activeItemSet[weaponSetSlotName("Weapon 2", set)].selItemId]
		local mainSkills, offSkills = itemLib.getDefaultSkills(mainItem, offItem)
		for hand, gems in ipairs({ mainSkills, offSkills }) do
			local item = hand == 1 and mainItem or offItem
			for _, gem in ipairs(gems) do
				if gem then
					defaultSkills[gem.name] = defaultSkills[gem.name] or { }
					t_insert(defaultSkills[gem.name], { id = gem.id, base = item and item.base, weaponSet = set })
				end
			end
		end
	end

	-- The character response has no explicit weapon set for skills, but the default attack panel
	-- has one column per set. In other panels, x is only the position of the skill.
	local matchedSkills = {}
	for _, skill in pairs(charData.skills) do
		local variants = skill.inventoryId == "DefaultAttackSkills" and skill.x and defaultSkills[sanitiseText(skill.typeLine)]
		local index = variants and isValueInArrayPred(variants, function(variant)
			return variant.weaponSet == skill.x + 1
		end)
		if index then
			matchedSkills[skill] = t_remove(variants, index)
		end
	end
	-- Reserve exact weapon matches before assigning entries without requirements.
	-- The character response need not list same-name skills in weapon set order.
	for _, skill in pairs(charData.skills) do
		local requirement = not matchedSkills[skill] and skill.weaponRequirements and skill.weaponRequirements[1]
		local value = requirement and requirement.values and requirement.values[1]
		if value and value[1] then
			local requiredType = escapeGGGString(value[1])
			local name = sanitiseText(skill.typeLine)
			local variants = defaultSkills[name]
			local index = variants and isValueInArrayPred(variants, function(variant)
				local base = variant.base
				return base and (base.type == requiredType or base.subType == requiredType or base.tags[requiredType:lower()])
			end)
			if index then
				matchedSkills[skill] = t_remove(variants, index)
			elseif name == "Mace Strike" and requiredType == "Two Hand Mace" then
				matchedSkills[skill] = { id = self.build.data.characterMeleeSkills[requiredType].Any[1].id }
			end
		end
	end

	-- Item-triggered skills are excluded from gemForBaseName because their names can
	-- overlap with normal gems. Resolve only unambiguous grants from equipped items.
	local itemTriggeredSkills = { }
	for _, slot in pairs(itemsTab.slots) do
		local item = itemsTab.items[slot.selItemId]
		for _, grant in ipairs(item and item.grantedSkills or { }) do
			local effect = self.build.data.skills[grant.skillId]
			local gemId = effect and self.build.data.gemForSkill[effect]
			local gem = gemId and self.build.data.gems[gemId]
			if effect and effect.fromItem and (not gem or gem.uniqueTriggered) then
				local name = (gem or effect).name:lower()
				local existing = itemTriggeredSkills[name]
				if existing == nil then
					itemTriggeredSkills[name] = grant
				elseif existing and existing.skillId ~= grant.skillId then
					itemTriggeredSkills[name] = false
				end
			end
		end
	end

	local funcGetGemInstance = function(skillData)
		local typeLine = sanitiseText(skillData.typeLine) .. (skillData.support and " Support" or "")
		local gemId = self.build.data.gemForBaseName[typeLine:lower()]

		if typeLine:match("^Spectre:") then
			gemId = "Metadata/Items/Gems/SkillGemSummonSpectre"
		end
		if typeLine:match("^Companion:") then
			gemId = "Metadata/Items/Gems/SkillGemSummonBeast"
		end

		local variants = defaultSkills[typeLine]
		local variant = matchedSkills[skillData] or variants and variants[1] and t_remove(variants, 1)
		if variant then
			gemId = variant.id
		elseif typeLine == "Mace Strike" then
			-- Facebreaker uses the one-handed variant when no mace is equipped.
			gemId = self.build.data.characterMeleeSkills["One Hand Mace"].Any[1].id
		end

		local grant
		if not gemId and not skillData.support then
			-- Some item skills (e.g. Crater) have a skill ID but no gem ID.
			local support = self.build.data.gems[self.build.data.gemForBaseName[typeLine:lower() .. " support"]]
			grant = itemTriggeredSkills[(support and support.secondaryEffectName or typeLine):lower()]
		end
		if gemId or grant then
			local gemInstance = { level = 20, quality = 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1,  gemId = gemId }
			gemInstance.support = skillData.support
			gemInstance.corrupted = skillData.corrupted

			local spectreList = data.spectres
			if typeLine:sub(1, 8) == "Spectre:" then
				local spectreName = typeLine:sub(10) -- gets monster name after "Spectre: "
				for _, property in pairs(skillData.properties) do
					if property.name == "Reservation" and property.values and property.values[1] and property.values[1][1] then
						-- Example: "42 [Spirit]"
						local reservationValue = property.values[1][1]:match("(%d+)")
						if reservationValue then
							gemInstance.reservation = tonumber(reservationValue)
						end
					end
				end
				for id, spectre in pairs(spectreList) do
					if spectre.name == spectreName and gemInstance.reservation == spectre.spectreReservation then
						if not isValueInArray(self.build.spectreList, id) then
							t_insert(self.build.spectreList, id)
						end
						gemInstance.skillMinion = id -- Sets imported minion in dropdown on left
						gemInstance.skillMinionCalcs = id-- Sets imported minion in dropdown in calcs tab
						break
					end
				end
			end
			if typeLine:sub(1, 10) == "Companion:" then
				local companionName = typeLine:sub(12)
				for _, property in pairs(skillData.properties) do
					if property.name == "Reservation" and property.values and property.values[1] and property.values[1][1] then
						-- Example: "42.3% [Spirit]"
						local companionReservation = property.values[1][1]:match("([%d%.]+)%%?")
						if companionReservation then
							gemInstance.companionReservation = tonumber(companionReservation)
						end
					end
				end
				for id, spectre in pairs(spectreList) do
					if spectre.name == companionName and gemInstance.companionReservation == spectre.companionReservation then
						if not isValueInArray(self.build.beastList, id) then
							t_insert(self.build.beastList, id)
						end
						gemInstance.skillMinion = id
						gemInstance.skillMinionCalcs = id
						break
					end
				end
			end

			if grant then
				gemInstance.skillId = grant.skillId
				gemInstance.nameSpec = self.build.data.skills[grant.skillId].name
				gemInstance.level = grant.level
			else
				gemInstance.nameSpec = self.build.data.gems[gemId].name
			end
			for _, property in pairs(skillData.properties or { }) do
				if property.name == "Level" then
					if skillData.properties[_ + 1] and skillData.properties[_ + 1].values[1][1]:match("(%d+) Level[s]? from Gem") then
						gemInstance.level = tonumber(skillData.properties[_ + 1].values[1][1]:match("(%d+) Level[s]? from Gem"))
					else
						gemInstance.level = tonumber(property.values[1][1]:match("%d+"))
					end
					if skillData.properties[_ + 2] and skillData.properties[_ + 2].values[1][1]:match("(-?%d+) Level[s]? from Corruption") then
						gemInstance.corruptLevel = tonumber(skillData.properties[_ + 2].values[1][1]:match("(-?%d+) Level[s]? from Corruption"))
					else
						gemInstance.corruptLevel = 0
					end
				elseif escapeGGGString(property.name) == "Quality" then
					gemInstance.quality = tonumber(property.values[1][1]:match("%d+"))
				end
			end

			return gemInstance, variant and variant.weaponSet
		end
		return nil
	end
	-- Skills granted by equipped items (e.g. "Grants Skill: Level 18 Cast on Critical") are also
	-- listed in charData.skills. Link those entries to the item's granted skill group instead of
	-- adding them as a normal gem group, otherwise the skill ends up in the build twice and the
	-- copy counts towards the gem group limit.
	local itemGrantedSkills = { }
	for _, slot in ipairs(itemsTab.orderedSlots) do
		local item = itemsTab.items[slot.selItemId]
		for _, grant in ipairs(item and item.grantedSkills or { }) do
			t_insert(itemGrantedSkills, { skillId = grant.skillId, level = grant.level, source = grant.source, slot = slot.slotName })
		end
	end
	local function claimItemGrantedSkill(gemInstance)
		local gemData = self.build.data.gems[gemInstance.gemId]
		for index, grant in ipairs(itemGrantedSkills) do
			if gemData and grant.skillId == gemData.grantedEffectId and grant.level == gemInstance.level then
				return t_remove(itemGrantedSkills, index)
			end
		end
	end

	local unrecognisedGems = { }
	local defaultWeaponSets = { }
	for _, skillData in pairs(charData.skills) do
		local gemInstance, weaponSet = funcGetGemInstance(skillData)

		if gemInstance then
			local group = { label = "", enabled = true, gemList = { } }
			defaultWeaponSets[group] = weaponSet
			local itemGrant = claimItemGrantedSkill(gemInstance)
			if itemGrant then
				group.source = itemGrant.source
				group.slot = itemGrant.slot
			end
			t_insert(group.gemList, gemInstance )

			if skillData.socketedItems then
				for _, anotherSkillData in pairs(skillData.socketedItems) do
					local anotherGemInstance = funcGetGemInstance(anotherSkillData)
					if anotherGemInstance then
						t_insert(group.gemList, anotherGemInstance )
					else
						t_insert(unrecognisedGems, sanitiseText(anotherSkillData.typeLine))
					end
				end
			end

			t_insert(self.build.skillsTab.socketGroupList, group)
			self.build.skillsTab:ProcessSocketGroup(group)
		else
			-- Supports socketed into an unrecognised skill are skipped along with it
			local supportCount = skillData.socketedItems and #skillData.socketedItems or 0
			t_insert(unrecognisedGems, sanitiseText(skillData.typeLine) .. (supportCount > 0 and s_format(" (and %d socketed support%s)", supportCount, supportCount == 1 and "" or "s") or ""))
		end
	end
	if unrecognisedGems[1] then
		self.charImportStatus = colorCodes.WARNING..s_format("Items and skills imported, but %d unrecognised gem%s skipped.", #unrecognisedGems, #unrecognisedGems == 1 and " was" or "s were")
		main:OpenMessagePopup("Unrecognised Gems", "These gems are not recognised by this version of Path of Building and were not imported:\n"..t_concat(unrecognisedGems, "\n"))
	end

	if skillOrder then
		local groupOrder = { }
		for index, socketGroup in ipairs(self.build.skillsTab.socketGroupList) do
			groupOrder[socketGroup] = index
		end
		table.sort(self.build.skillsTab.socketGroupList, function(a, b)
			local orderA
			for _, gem in ipairs(a.gemList) do
				if gem.grantedEffect and not gem.grantedEffect.support then
					local i = isValueInArray(skillOrder, gem.grantedEffect.name)
					if i and (not orderA or i < orderA) then
						orderA = i
					end
				end
			end
			local orderB
			for _, gem in ipairs(b.gemList) do
				if gem.grantedEffect and not gem.grantedEffect.support then
					local i = isValueInArray(skillOrder, gem.grantedEffect.name)
					if i and (not orderB or i < orderB) then
						orderB = i
					end
				end
			end
			if orderA and orderB then
				if orderA ~= orderB then
					return orderA < orderB
				else
					return groupOrder[a] < groupOrder[b]
				end
			elseif not orderA and not orderB then
				return groupOrder[a] < groupOrder[b]
			else
				return orderA
			end
		end)
	end
	if preservedSocketGroupStateByKey then
		local restoredMainSocketGroup
		for index, socketGroup in ipairs(self.build.skillsTab.socketGroupList) do
			local stateList = preservedSocketGroupStateByKey[getSocketGroupReimportKey(socketGroup)]
			if stateList and stateList[1] then
				-- Two sets can grant the same skill ID with identical supports.
				local weaponSet = defaultWeaponSets[socketGroup]
				local match
				if weaponSet and #stateList > 1 then
					match = isValueInArrayPred(stateList, function(state)
						return state["set" .. weaponSet]
					end)
				end
				local state = t_remove(stateList, match or 1)
				applySocketGroupReimportState(socketGroup, state)
				if state.isMainGroup then
					restoredMainSocketGroup = index
				end
			end
		end
		if restoredMainSocketGroup then
			self.build.mainSocketGroup = restoredMainSocketGroup
		end
	end
	-- A default skill follows its current equipment, even if the saved group was disabled or moved.
	for group, weaponSet in pairs(defaultWeaponSets) do
		for set = 1, 3 do
			group["set" .. set] = set == weaponSet
		end
	end
	if mainSkillEmpty then
		self.build.mainSocketGroup = self:GuessMainSocketGroup()
	end
	self.build.calcsTab:BuildOutput(true)
	self.build.itemsTab:PopulateSlots()
	self.build.itemsTab:AddUndoState()
	self.build.skillsTab:AddUndoState()
	self.build.characterLevel = charData.level
	self.build.configTab:UpdateLevel()
	self.build.controls.characterLevel:SetText(charData.level)
	self.build.buildFlag = true
	return charData -- For the wrapper
end

local rarityMap = { [0] = "NORMAL", "MAGIC", "RARE", "UNIQUE", [9] = "RELIC", [10] = "RELIC", [11] = "NORMAL", [12] = "MAGIC", [13] = "RARE", [14] = "UNIQUE" }
local slotMap = { ["Weapon"] = "Weapon 1", ["Offhand"] = "Weapon 2", ["Weapon2"] = "Weapon 1 Swap", ["Offhand2"] = "Weapon 2 Swap", ["Weapon3"] = "Weapon 1 Set 3", ["Offhand3"] = "Weapon 2 Set 3", ["Helm"] = "Helmet", ["BodyArmour"] = "Body Armour", ["Gloves"] = "Gloves", ["Boots"] = "Boots", ["Amulet"] = "Amulet", ["Ring"] = "Ring 1", ["Ring2"] = "Ring 2", ["Ring3"] = "Ring 3", ["Belt"] = "Belt", ["IncursionArmLeft"] = "Arm 2", ["IncursionArmRight"] = "Arm 1", ["IncursionLegLeft"] = "Leg 2", ["IncursionLegRight"] = "Leg 1", ["AssassinCoin1"] = "Prospero's Coin 1", ["AssassinCoin2"] = "Prospero's Coin 2", }
local weaponSwapInventories = { ["Weapon2"] = true, ["Offhand2"] = true, ["Weapon3"] = true, ["Offhand3"] = true }

-- Mod groups that are also mod line flags
local modLineFlagGroups = { enchant = true, fractured = true, crafted = true, desecrated = true, mutated = true }
-- Mod descriptions of each mod line list
local modDescriptionKeys = { implicit = "implicitMods", explicit = "explicitMods", enchant = "enchantMods" }

-- Returns the lines of mod descriptions such as itemData.explicitMods
local function getModDescriptionLines(itemModDescriptions, enchant)
	local modLines = { }
	for _, itemMod in ipairs(itemModDescriptions or { }) do
		local flags = type(itemMod) == "table" and itemMod.flags or { }
		for line in (itemMod.description or itemMod):gmatch("[^\n]+") do
			t_insert(modLines, { line = line, modTags = { }, enchant = enchant or nil,
				fractured = flags.fractured, crafted = flags.crafted, mutated = flags.mutated, desecrated = flags.desecrated })
		end
	end
	return modLines
end
-- Escapes all punctuation, so that the text is matched literally when used in a pattern
local function escape(text)
	return (text:gsub("%p", "%%%0"))
end

-- Writes the rolled values in front of the ranges of a mod line, like advanced copy does
-- e.g. "+(5-8) to Strength" rolled as "+7 to Strength" becomes "+7(5-8) to Strength"
-- Also returns where each value rolled within its range, from 0 to 1
local function getAdvancedModLine(line, rolledLine)
	-- Turn the mod line into a pattern for the rolled line, capturing a number in place of each range
	-- e.g. "+(5-8) to Strength" becomes "^%+(%-?%d+%.?%d*) to Strength$"
	local numberPattern, rangePattern = itemLib.numberPattern, itemLib.rangePattern
	local pattern = "^"
	local textStart = 1
	for rangeStart, rangeEnd in line:gmatch("()" .. rangePattern .. "()") do
		pattern = pattern .. escape(line:sub(textStart, rangeStart - 1)) .. "(" .. numberPattern .. ")"
		textStart = rangeEnd
	end
	pattern = pattern .. escape(line:sub(textStart)) .. "$"
	local values = { rolledLine:match(pattern) }
	if not values[1] then
		return
	end
	local rollRanges = { }
	local rolledModLine = line:gsub(rangePattern, function(range)
		local value = values[#rollRanges + 1]
		local min, max = range:match("%((" .. numberPattern .. ")%-(" .. numberPattern .. ")%)")
		t_insert(rollRanges, itemLib.getRollRange(value, min, max))
		return value .. range
	end)
	return rolledModLine, rollRanges
end

-- Converts the non-advanced lines of a mod to advanced x(y-z) lines
-- Also returns the range of each rolled value, or nil unless every line matches the mod's line with the same index
local function getAdvancedModLines(mod, lines)
	local rolledLines, ranges = { }, mod and #lines == #mod and { } or nil
	for i, line in ipairs(lines) do
		local rolledLine, lineRanges
		if ranges then
			rolledLine, lineRanges = getAdvancedModLine(mod[i], line)
		end
		rolledLines[i] = rolledLine or line
		if rolledLine then
			for _, range in ipairs(lineRanges) do
				t_insert(ranges, range)
			end
		else
			ranges = nil
		end
	end
	return rolledLines, ranges
end

local function findItemMod(id)
	for _, mods in pairs(data.itemMods) do
		if mods[id] then
			return mods[id]
		end
	end
end

-- Mod ids can only be used if every mod is known, as the lines would otherwise be missing or
-- without tags. If we don't have them, we want to fall back to using the GGG given mod
-- descriptions
local function canBuildModLinesFromIds(itemData)
	local lineCounts = { implicit = 0, explicit = 0, enchant = 0 }
	for group, itemModList in pairs(itemData.mods or {}) do
		local key = lineCounts[group] and group or "explicit"
		for _, itemMod in ipairs(itemModList) do
			local lines = data.describeStats(itemMod.stats, "stat_descriptions")
			-- Lines of unknown mods have no tags, so they can only be kept if they have no values to scale,
			-- such as granted passives. Stats that can't be described have no lines, which the line count catches
			if not findItemMod(itemMod.id) and table.concat(lines):match("%d") then
				return false
			end
			lineCounts[key] = lineCounts[key] + #lines
		end
	end
	for key, descriptionKey in pairs(modDescriptionKeys) do
		-- More descriptions than lines means that some are missing
		if #(itemData[descriptionKey] or {}) > lineCounts[key] then
			return false
		end
	end
	return true
end
-- Rebuilds mod lines from the mod ids and rolled stats, so that they keep their mod tags
-- When given the item's affix pool, also returns the prefixes and suffixes that can be selected when crafting
function ImportTabClass:BuildModLinesFromIds(itemData, affixes)
	local out = { implicit = {}, explicit = {}, enchant = {} }
	local prefixes, suffixes = { }, { }
	local affixLists = { Prefix = prefixes, Suffix = suffixes }
	for group, itemModList in pairsSortByKey(itemData.mods or {}) do
		local key = out[group] and group or "explicit"
		local modLines = out[key]
		local flag = modLineFlagGroups[group] and group
		for _, itemMod in ipairs(itemModList) do
			local mod = findItemMod(itemMod.id)
			-- Describe the stats as non-advanced lines
			local lines = data.describeStats(itemMod.stats, "stat_descriptions")
			local radiusPrefix = mod and data.jewelRadiusNodeTypePrefixes[mod.nodeType]
			if radiusPrefix then
				for i, line in ipairs(lines) do
					lines[i] = radiusPrefix .. line
				end
			end
			local advancedLines, ranges = getAdvancedModLines(mod, lines)
			local affixList = ranges and affixes and affixes[itemMod.id] and affixLists[mod.type]
			for i, line in ipairs(advancedLines) do
				local modLine = mod and itemLib.newModLine(mod, i, line) or { line = line, modTags = { } }
				modLine.order = modLine.order or 0
				modLine.index = #modLines
				if flag then
					modLine[flag] = true
				end
				-- Crafting only rebuilds the lines of the selected affixes, so other explicit lines need to be kept
				if affixes and key == "explicit" and not affixList then
					modLine.custom = true
				end
				t_insert(modLines, modLine)
			end
			if affixList then
				-- Values that roll separately keep separate ranges
				local affix = { modId = itemMod.id, range = ranges[2] and ranges or ranges[1] }
				if flag then
					affix[flag] = true
				end
				t_insert(affixList, affix)
			end
		end
	end
	for _, modLines in pairs(out) do
		table.sort(modLines, function(a, b) return a.order < b.order or (a.order == b.order and a.index < b.index) end)
	end
	return out, prefixes, suffixes
end
function ImportTabClass:ImportItem(itemData, slotName)
	if not slotName then
		if itemData.inventoryId == "Chakra" then
			slotName = self.build.itemsTab.runeSlotOrder[itemData.x + 1]
			local slot = slotName and self.build.itemsTab.runeSlots[slotName]
			if slot and itemData.baseType then
				slot:SelByValue(itemData.baseType, "name")
				if slot:GetSelValue().name == itemData.baseType then
					self.build.itemsTab.activeItemSet[slotName].runeName = itemData.baseType
				end
				return
			end
		elseif itemData.inventoryId == "PassiveJewels" then
			local socketNodeId = itemData.x and self.build.latestTree.jewelSlots[itemData.x + 1]
			if socketNodeId then
				slotName = "Jewel " .. socketNodeId
			else
				ConPrintf("Unrecognised jewel socket index in imported item: %s", tostring(itemData.x))
			end
		elseif itemData.inventoryId == "Flask" then
			if itemData.x > 1 then
				slotName = "Charm " .. (itemData.x - 1)
			else
				slotName = "Flask "..(itemData.x + 1)
			end
		elseif itemData.inventoryId == "AssassinCoins" then
			slotName = "Prospero's Coin " .. (itemData.x + 1)
		elseif not (self.controls.charImportItemsIgnoreWeaponSwap.state and weaponSwapInventories[itemData.inventoryId]) then
			slotName = slotMap[itemData.inventoryId]
		end
	end
	if not slotName then
		-- Ignore any items that won't go into known slots
		return
	end

	local item = new("Item"):Item()

	-- Determine rarity, display name and base type of the item
	item.rarity = rarityMap[itemData.frameType]
	if #itemData.name > 0 then
		item.title = sanitiseText(itemData.name)
		item.baseName = sanitiseText(itemData.typeLine):gsub("Synthesised ","")
		item.name = item.title .. ", " .. item.baseName
		item.base = self.build.data.getItemBase(item.baseName)
		if item.base then
			item.type = item.base.type
		else
			ConPrintf("Unrecognised base in imported item: %s", item.baseName)
		end
	else
		item.name = sanitiseText(itemData.typeLine)
		item.baseName = sanitiseText(itemData.baseType)
		item.base = self.build.data.getItemBase(item.baseName)
		if item.base then
			local s, e = item.name:find(item.baseName, 1, true)
			item.namePrefix = item.name:sub(1, s - 1)
			item.nameSuffix = item.name:sub(e + 1)
			item.type = item.base.type
		else
			ConPrintf("Unrecognised base in imported item: %s", item.name)
		end
	end
	if not item.base or not item.rarity then
		return
	end

	-- Import item data
	item.uniqueID = itemData.id
	if itemData.ilvl > 0 then
		item.itemLevel = itemData.ilvl
	end
	if item.base.quality then
		item.quality = 0
	end
	if itemData.properties then
		for _, property in pairs(itemData.properties) do
			local propertyName = escapeGGGString(property.name)
			if propertyName == "Quality" then
				item.quality = tonumber(property.values[1][1]:match("%d+"))
			elseif propertyName:match("Quality %(%a+ Modifiers%)") then
				item:ParseCatalystQuality(propertyName, property.values[1][1])
			elseif propertyName == "Radius" then
				item.jewelRadiusLabel = property.values[1][1]
			elseif propertyName == "Limited to" then
				item.limit = tonumber(property.values[1][1])
			end
			if propertyName == "Energy Shield" or propertyName == "Runic Ward" or propertyName == "Armour" or propertyName == "Evasion Rating" then
				item.armourData = item.armourData or { }
				local defenceType = propertyName:gsub("Runic Ward", "Ward"):gsub(" Rating", ""):gsub(" ", "")
				for _, value in ipairs(property.values) do
					item.armourData[defenceType] = (item.armourData[defenceType] or 0) + tonumber(value[1])
				end
			end
		end
	end
	item.mirrored = itemData.duplicated or itemData.mirrored
	item.corrupted = itemData.corrupted
	item.sanctified = itemData.sanctified
	item.doubleCorrupted = itemData.doubleCorrupted
	item.fractured = itemData.fractured
	item.desecrated = itemData.desecrated
	item.mutated = itemData.mutated
	if itemData.sockets and itemData.sockets[1] then
		item.sockets = { }
		item.itemSocketCount = 0
		item.jewelSocketCount = 0
		for i, socket in pairs(itemData.sockets) do
			if socket.type == "jewel" then
				item.jewelSocketCount = item.jewelSocketCount + 1
			else
				item.sockets[i] = { }
				item.itemSocketCount = item.itemSocketCount + 1
			end
		end
	end

	item.runes = { }
	if itemData.socketedItems then
		self:ImportSocketedItems(item, itemData.socketedItems, slotName, itemData.sockets)
	end
	if itemData.requirements and (not itemData.socketedItems or not itemData.socketedItems[1]) then
		-- Requirements cannot be trusted if there are socketed gems, as they may override the item's natural requirements
		item.requirements = { }
		for _, req in ipairs(itemData.requirements) do
			if req.name == "Level" then
				item.requirements.level = req.values[1][1]
			elseif req.name == "Class:" then
				item.classRestriction = req.values[1][1]
			elseif req.name == "Charm Slots:" then
				item.charmLimit = req.values[1][1]
			end
		end
	end
	local dbItem = item:GetUniqueDBItem()
	if dbItem then
		item.requirements = item.requirements or { }
		item.requirements.level = dbItem.requirements.naturalLevel or dbItem.requirements.level
	end
	-- Magic and rare items keep their affixes, so that they can be recrafted
	local base = (item.rarity == "MAGIC" or item.rarity == "RARE") and item.baseName and self.build.data.getItemBase(item.baseName)
	local modLines = {}
	-- Sometimes we don't have the mods exported, in which case we use the descriptions GGG gives us
	if canBuildModLinesFromIds(itemData) then
		local prefixes, suffixes
		modLines, prefixes, suffixes = self:BuildModLinesFromIds(itemData, base and itemLib.getAffixPool(base))
		if base then
			item.crafted = true
			item.prefixes = prefixes
			item.suffixes = suffixes
		end
	else
		for key, descriptionKey in pairs(modDescriptionKeys) do
			modLines[key] = getModDescriptionLines(itemData[descriptionKey], key == "enchant")
		end
	end
	item.enchantModLines = modLines.enchant
	item.runeModLines = { }
	item.classRequirementModLines = { }
	item.implicitModLines = modLines.implicit
	item.explicitModLines = modLines.explicit
	if itemData.runeMods then
		for _, line in ipairs(itemData.runeMods) do
			for line in line:gmatch("[^\n]+") do
				local modList, extra = modLib.parseMod(line)
				t_insert(item.runeModLines, { line = line, extra = extra, mods = modList or { }, enchant = true, rune = true })
			end
		end
	end
	if itemData.grantedSkills then
		for _, grantedSkillInfo in ipairs(itemData.grantedSkills) do
			local level = grantedSkillInfo.values and #grantedSkillInfo.values > 0 and #grantedSkillInfo.values[1] > 0 and grantedSkillInfo.values[1][1] or "unknown"
			local grantedSkills =  string.format(
				"%s: %s",
				grantedSkillInfo.name,
				level
			)
			local modList, extra = modLib.parseMod(grantedSkills)
			t_insert(item.implicitModLines, { line = grantedSkills, extra = extra, mods = modList or { } })
		end
	end

	-- Sometimes flavour text has actual mods that PoB cares about
	-- Right now, the only known one is "This item can be anointed by Cassia"
	if itemData.flavourText then
		for _, line in ipairs(itemData.flavourText) do
			for line in line:gmatch("[^\n]+") do
				-- Remove any text outside of curly braces, if they exist.
				-- This fixes lines such as:
				--   "<default>{This item can be anointed by Cassia}"
				-- To now be:
				--   "This item can be anointed by Cassia"
				local startBracket = line:find("{")
				local endBracket = line:find("}")
				if startBracket and endBracket and endBracket > startBracket then
					line = line:sub(startBracket + 1, endBracket - 1)
				end

				-- If the line parses, then it should be included as an explicit mod
				local modList, extra = modLib.parseMod(line)
				if modList then
					t_insert(item.explicitModLines, { line = line, extra = extra, mods = modList or { }, custom = item.crafted })
				end
			end
		end
	end

	-- Add and equip the new item
	if item.crafted then
		-- Bugged legacy items can have more affixes than the crafting controls support
		-- A copy is parsed to find how many affixes the crafting controls keep
		local limitItem = new("Item"):Item(item:BuildRaw())
		if #item.prefixes > #limitItem.prefixes or #item.suffixes > #limitItem.suffixes then
			item.crafted = nil
			item.prefixes = { }
			item.suffixes = { }
			for _, modLine in ipairs(item.explicitModLines) do
				modLine.custom = nil
			end
		end
	end
	-- Leave same-named bases to be resolved from the imported implicits instead of saving the default
	item.base = nil
	item:BuildAndParseRaw()
	--ConPrintf("%s", item.raw)
	if item.base then
		local repIndex, repItem
		for index, item in pairs(self.build.itemsTab.items) do
			if item.uniqueID == itemData.id then
				repIndex = index
				repItem = item
				break
			end
		end
		if repIndex then
			-- Item already exists in the build, overwrite it
			item.id = repItem.id
			self.build.itemsTab.items[item.id] = item
			item:BuildModList()
		else
			self.build.itemsTab:AddItem(item, true)
		end
		if self.build.itemsTab.slots[slotName] then
			self.build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		else
			ConPrintf("Unrecognised slot name in imported item: %s", slotName)
		end
	end
end

function ImportTabClass:ImportSocketedItems(item, socketedItems, slotName, sockets)
	-- Build socket group list
	for _, socketedItem in ipairs(socketedItems) do
		if isValueInTable({ "Diamond", "Emerald", "Ruby", "Sapphire" }, socketedItem.baseType) then
			local jewelSocketIndex = socketedItem.socket + 1
			if sockets then
				for index = 1, socketedItem.socket + 1 do
					if sockets[index] and sockets[index].type ~= "jewel" then
						jewelSocketIndex = jewelSocketIndex - 1
					end
				end
			end
			self:ImportItem(socketedItem, slotName .. " Jewel Socket "..jewelSocketIndex)
		else
			t_insert(item.runes, socketedItem.baseType)
		end
	end
end

-- Return the index of the group with the most gems
function ImportTabClass:GuessMainSocketGroup()
	local largestGroupSize = 0
	local largestGroupIndex = 1
	for i, socketGroup in ipairs(self.build.skillsTab.socketGroupList) do
		if #socketGroup.gemList > largestGroupSize then
			largestGroupSize = #socketGroup.gemList
			largestGroupIndex = i
		end
	end
	return largestGroupIndex
end

function HexToChar(x)
	return string.char(tonumber(x, 16))
end

function UrlDecode(url)
	if url == nil then
		return
	end
	url = url:gsub("+", " ")
	url = url:gsub("%%(%x%x)", HexToChar)
	return url
end
