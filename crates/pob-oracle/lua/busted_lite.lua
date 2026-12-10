-- Minimal busted/luassert-compatible runner used to execute spec/System/*_spec.lua
-- against the original Lua implementation. Supports the subset of the busted API the
-- specs use: describe/it/pending, setup/teardown, before_each/after_each, luassert
-- style chained assertions, and basic spy/stub.

local runner = { results = {} }

local function newBlock(name, parent)
	return { name = name, parent = parent, children = {}, setup = {}, teardown = {}, before = {}, after = {} }
end

local root = newBlock("", nil)
local current = root

function describe(name, fn)
	local block = newBlock(name, current)
	table.insert(current.children, { kind = "describe", block = block })
	local prev = current
	current = block
	fn()
	current = prev
end
context = describe

-- busted reports an `it` without a function as pending.
function it(name, fn)
	if fn == nil then
		table.insert(current.children, { kind = "pending", name = name })
		return
	end
	table.insert(current.children, { kind = "it", name = name, fn = fn })
end
test = it

function pending(name)
	table.insert(current.children, { kind = "pending", name = name })
end

function setup(fn) table.insert(current.setup, fn) end
lazy_setup = setup
strict_setup = setup
function teardown(fn) table.insert(current.teardown, fn) end
lazy_teardown = teardown
strict_teardown = teardown
function before_each(fn) table.insert(current.before, fn) end
function after_each(fn) table.insert(current.after, fn) end
function finally(fn) runner.finallyFn = fn end
function insulate(name, fn) describe(name, fn) end
function expose(name, fn) describe(name, fn) end

-- Deep comparison matching luassert's `same`.
local function deepEqual(a, b, seen)
	if a == b then return true end
	if type(a) ~= "table" or type(b) ~= "table" then return false end
	seen = seen or {}
	if seen[a] == b then return true end
	seen[a] = b
	for k, v in pairs(a) do
		if not deepEqual(v, b[k], seen) then return false end
	end
	for k in pairs(b) do
		if a[k] == nil then return false end
	end
	return true
end

local function show(v)
	if type(v) == "string" then return string.format("%q", v) end
	if type(v) == "table" then
		local ok, s = pcall(function()
			local parts = {}
			for k, val in pairs(v) do
				parts[#parts + 1] = tostring(k) .. "=" .. tostring(val)
				if #parts > 8 then parts[#parts + 1] = "..."; break end
			end
			return "{" .. table.concat(parts, ", ") .. "}"
		end)
		return ok and s or tostring(v)
	end
	return tostring(v)
end

local checks = {}
checks.equals = function(expected, actual) return expected == actual, "Expected " .. show(expected) .. ", got " .. show(actual) end
checks.equal = checks.equals
checks.same = function(expected, actual) return deepEqual(expected, actual), "Expected same as " .. show(expected) .. ", got " .. show(actual) end
checks.near = function(expected, actual, tolerance)
	return type(actual) == "number" and math.abs(expected - actual) <= tolerance,
		"Expected " .. show(expected) .. " +/- " .. show(tolerance) .. ", got " .. show(actual)
end
checks["true"] = function(v) return v == true, "Expected true, got " .. show(v) end
checks["false"] = function(v) return v == false, "Expected false, got " .. show(v) end
checks["nil"] = function(v) return v == nil, "Expected nil, got " .. show(v) end
checks.truthy = function(v) return not not v, "Expected truthy, got " .. show(v) end
checks.falsy = function(v) return not v, "Expected falsy, got " .. show(v) end
checks.matches = function(pattern, str, init, plain)
	return type(str) == "string" and str:find(pattern, init, plain) ~= nil, "Expected " .. show(str) .. " to match " .. show(pattern)
end
checks.match = checks.matches
checks.errors = function(fn, expectedMsg)
	local ok, err = pcall(fn)
	if ok then return false, "Expected an error" end
	if expectedMsg ~= nil and type(err) == "string" and not err:find(expectedMsg, 1, true) then
		return false, "Expected error " .. show(expectedMsg) .. ", got " .. show(err)
	end
	return true, "Expected no error, got " .. show(err)
end
checks.error = checks.errors
for _, t in ipairs({ "table", "function", "string", "number", "boolean", "userdata" }) do
	checks[t] = function(v) return type(v) == t, "Expected " .. t .. ", got " .. type(v) end
end
checks.fail = function(msg) return false, msg or "assert.fail" end

local ignoredWords = { is = true, are = true, has = true, does = true, was = true, be = true, the = true, a = true, an = true, to = true }

local function makeAssert(neg)
	return setmetatable({}, {
		__index = function(_, key)
			local tokens = {}
			for word in key:gmatch("[^_]+") do tokens[#tokens + 1] = word:lower() end
			local n = neg
			local name
			for _, word in ipairs(tokens) do
				if word == "not" or word == "no" then
					n = not n
				elseif not ignoredWords[word] then
					name = word
				end
			end
			if not name then
				return makeAssert(n)
			end
			local check = checks[name]
			if not check then
				error("busted_lite: unsupported assertion '" .. key .. "'", 2)
			end
			return function(...)
				local ok, msg = check(...)
				if n then ok = not ok end
				if not ok then
					error((n and "(negated) " or "") .. tostring(msg), 2)
				end
				return ...
			end
		end,
		__call = function(_, v, msg, ...)
			if not v then error(msg or "assertion failed!", 2) end
			return v, msg, ...
		end,
	})
end
assert = makeAssert(false)

-- spy/stub: record calls; `spy.on` calls through, `stub` returns fixed values.
local function makeSpy(fn, obj, name, original)
	local s = { calls = {} }
	function s:revert()
		if obj then obj[name] = original end
	end
	return setmetatable(s, {
		__call = function(self, ...)
			table.insert(self.calls, { ... })
			if fn then return fn(...) end
		end,
	})
end
spy = {
	new = function(fn) return makeSpy(fn) end,
	on = function(obj, name)
		local original = obj[name]
		local s = makeSpy(original, obj, name, original)
		obj[name] = s
		return s
	end,
}
function stub(obj, name, ...)
	local rets = { ... }
	local original = obj and obj[name]
	local s = makeSpy(function() return unpack(rets) end, obj, name, original)
	if obj then obj[name] = s end
	return s
end
mock = function(t) return t end
assert.spy = function(s)
	local function count() return s and s.calls and #s.calls or 0 end
	local function called(n)
		if n == nil then
			if count() == 0 then error("Expected spy to be called", 2) end
		elseif count() ~= n then
			error("Expected spy to be called " .. n .. " times, got " .. count(), 2)
		end
	end
	local function notCalled()
		if count() ~= 0 then error("Expected spy not to be called, got " .. count() .. " calls", 2) end
	end
	local was = { called = called, not_called = notCalled }
	return { was = was, called = called, was_called = called, was_not_called = notCalled, not_called = notCalled }
end

local function collectHooks(block, field)
	local chain = {}
	local b = block
	while b do
		table.insert(chain, 1, b)
		b = b.parent
	end
	local hooks = {}
	for _, blk in ipairs(chain) do
		for _, h in ipairs(blk[field]) do hooks[#hooks + 1] = h end
	end
	return hooks
end

local function fullName(block, name)
	local parts = { name }
	local b = block
	while b and b.name ~= "" do
		table.insert(parts, 1, b.name)
		b = b.parent
	end
	return table.concat(parts, " ")
end

local function traceback(err)
	return debug.traceback(tostring(err), 2)
end

-- Whether `block` has a test whose full name is `only` (every test when `only` is nil).
local function hasTest(block, only)
	if not only then return true end
	for _, child in ipairs(block.children) do
		if child.kind == "describe" then
			if hasTest(child.block, only) then return true end
		elseif fullName(block, child.name) == only then
			return true
		end
	end
	return false
end

local function runBlock(block, excludeTag, only)
	if excludeTag and block.name:find("#" .. excludeTag, 1, true) then
		return
	end
	if not hasTest(block, only) then
		return
	end
	for _, fn in ipairs(block.setup) do
		local ok, err = xpcall(fn, traceback)
		if not ok then
			table.insert(runner.results, { name = fullName(block, "setup"), status = "error", message = tostring(err) })
			return
		end
	end
	for _, child in ipairs(block.children) do
		if child.kind == "describe" then
			runBlock(child.block, excludeTag, only)
		elseif only and fullName(block, child.name) ~= only then
			goto continue
		elseif child.kind == "pending" then
			table.insert(runner.results, { name = fullName(block, child.name), status = "pending" })
		elseif not (excludeTag and child.name:find("#" .. excludeTag, 1, true)) then
			runner.finallyFn = nil
			local ok, err = xpcall(function()
				for _, h in ipairs(collectHooks(block, "before")) do h() end
				child.fn()
			end, traceback)
			local afterHooks = collectHooks(block, "after")
			for i = #afterHooks, 1, -1 do pcall(afterHooks[i]) end
			if runner.finallyFn then pcall(runner.finallyFn) end
			table.insert(runner.results, {
				name = fullName(block, child.name),
				status = ok and "success" or "failure",
				message = (not ok) and tostring(err) or nil,
			})
		end
		::continue::
	end
	for _, fn in ipairs(block.teardown) do pcall(fn) end
end

-- `only`: run just the test with this full name (describe names and the test name joined by spaces).
function runner.run(specFile, excludeTag, only)
	local chunk, err = loadfile(specFile)
	if not chunk then
		table.insert(runner.results, { name = specFile, status = "error", message = err })
		return runner.results
	end
	local ok, loadErr = xpcall(chunk, traceback)
	if not ok then
		table.insert(runner.results, { name = specFile, status = "error", message = tostring(loadErr) })
		return runner.results
	end
	runBlock(root, excludeTag, only)
	return runner.results
end

return runner
