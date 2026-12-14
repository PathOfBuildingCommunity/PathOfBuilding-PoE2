-- Path of Building
--
-- Module: AgentBridgeServer (subscript thread)
-- Local HTTP server for the agent control channel. Runs in its own thread so
-- blocking socket calls never freeze the UI. Commands are forwarded to the
-- main instance through the blocking proxy AgentBridgeDispatch.
--
-- HTTP conventions:
--   * One request per connection; the server closes after responding.
--   * POST body: one line of compact JSON followed by a newline. The newline
--     is a delimiter and is NOT counted in Content-Length.
--   * GET query parameters are merged into the command table, but values are
--     strings: use POST JSON for numbers, booleans and lists.
--   * Every response is HTTP 200 with a JSON body:
--       {"ok":true,"data":{...}} or {"ok":false,"error":"..."}
--   * The action comes from the JSON "action" field, or from the path:
--       /api/<action> or /<action>   (e.g. GET /status, GET /help)
--   * The command reference is served by GET /help.
--

local port = ...

local socket = require("socket")
local dkjson = require("dkjson")

local function urlDecode(str)
	str = str:gsub("+", " ")
	return (str:gsub("%%(%x%x)", function(hex)
		return string.char(tonumber(hex, 16))
	end))
end

local function parseQuery(query)
	local params = { }
	if not query then
		return params
	end
	for pair in query:gmatch("[^&]+") do
		local key, value = pair:match("^([^=]+)=?(.*)$")
		if key then
			params[urlDecode(key)] = urlDecode(value)
		end
	end
	return params
end

-- The bundled LuaSocket raises on timeouts instead of returning nil, err.
local function readLine(client)
	local ok, line = pcall(client.receive, client, "*l")
	if not ok then
		return nil
	end
	return line
end

local function readRequest(client)
	local requestLine = readLine(client)
	if not requestLine then
		return nil, "no request line"
	end
	local method, target = requestLine:match("^(%a+) (%S+)")
	if not method then
		return nil, "malformed request line"
	end
	local contentLength = 0
	while true do
		local line = readLine(client)
		if not line or line == "" then
			break
		end
		local header, value = line:match("^([%w%-]+):%s*(.+)$")
		if header and header:lower() == "content-length" then
			contentLength = tonumber(value) or 0
		end
	end
	-- The request body is a single JSON line terminated by a newline
	-- (the newline is not counted in Content-Length).
	local body = ""
	if contentLength > 0 then
		body = readLine(client) or ""
	end
	return {
		method = method:upper(),
		target = target,
		body = body,
	}
end

local function handleClient(client)
	client:settimeout(5)
	local req, readErr = readRequest(client)
	local response
	if not req then
		response = dkjson.encode({ ok = false, error = readErr })
	else
		local path, query = req.target:match("^([^?]*)%??(.*)$")
		local payload = { }
		if req.body and req.body ~= "" then
			local decoded = dkjson.decode(req.body)
			if type(decoded) == "table" then
				payload = decoded
			end
		end
		for key, value in pairs(parseQuery(query)) do
			payload[key] = value
		end
		payload.action = payload.action or path:match("^/api/([%w_]+)$") or path:match("^/([%w_]+)$")
		local okCall, result = pcall(AgentBridgeDispatch, dkjson.encode(payload))
		if okCall then
			response = result
		else
			response = dkjson.encode({ ok = false, error = "dispatch failed: " .. tostring(result) })
		end
	end
	response = response or dkjson.encode({ ok = false, error = "empty response" })
	local head = string.format(
		"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: %d\r\nConnection: close\r\n\r\n",
		#response)
	pcall(client.send, client, head .. response)
	pcall(client.close, client)
end

local server = socket.tcp4()
server:settimeout(-1)
local res, err = server:bind("127.0.0.1", port)
if not res then
	ConPrintf("^1AgentBridge server: failed to bind port %d (%s)", port, tostring(err))
	return
end
server:listen(1)
ConPrintf("AgentBridge server listening on http://127.0.0.1:%d", port)

while true do
	local okAccept, client = pcall(server.accept, server)
	if okAccept and client then
		pcall(handleClient, client)
	end
end
