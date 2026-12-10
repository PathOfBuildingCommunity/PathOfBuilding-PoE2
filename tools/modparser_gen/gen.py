"""Generates crates/pob-modparser/src/tables/*.rs from src/Modules/ModParser.lua.

Each Lua pattern table becomes a function filling a `PatternList` in source order.
Table values become `Value` constructors; functions become closures over the
dynamic runtime in `crate::lua`, translated expression by expression.

Usage: python tools/modparser_gen/gen.py
"""

import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
import lua_ast  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LUA = os.path.join(ROOT, "src", "Modules", "ModParser.lua")
OUT = os.path.join(ROOT, "crates", "pob-modparser", "src", "tables")

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
    "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
}
RESERVED = RUST_KEYWORDS | {
    "a", "v", "arg", "index", "set", "push", "len", "concat", "seq", "kv", "mixed", "add", "sub", "mul", "div", "neg",
    "eq", "lt", "le", "not", "tonumber", "gsub", "lower", "upper", "format", "st", "bor", "t", "l", "e",
}

CHUNK = 260
FAILURES = []


class GenError(Exception):
    pass


def rust_str(b):
    s = b.decode("utf-8") if isinstance(b, bytes) else b
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\r":
            out.append("\\r")
        elif ord(ch) < 32 or ord(ch) == 127:
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def rust_num(v, text):
    if v == int(v) and abs(v) < 2**31:
        return str(int(v))
    r = repr(v)
    if "e" in r or "inf" in r:
        return r + "_f64" if "inf" not in r else "f64::INFINITY"
    return r


def snake(name):
    s = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", name).lower()
    if s in RESERVED:
        s += "_"
    return s


def lit_str(e):
    return e[1].decode("utf-8") if e[0] == "str" else None


class FuncCtx:
    def __init__(self, key, params, body):
        self.key = key
        self.vars = {}
        self.assigned = set()
        self.params = params
        self.reads = {}
        self.decl_loop = {}
        self.loop = 0
        collect_assigned(body, self.assigned)
        count_reads(body, self.reads)


def count_reads(node, out):
    if isinstance(node, tuple):
        if node and node[0] == "name":
            out[node[1]] = out.get(node[1], 0) + 1
            return
        if node and node[0] == "assign":
            for t in node[1]:
                if t[0] != "name":
                    count_reads(t, out)
            count_reads(node[2], out)
            return
        for c in (node[1:] if node and isinstance(node[0], str) else node):
            count_reads(c, out)
    elif isinstance(node, list):
        for c in node:
            count_reads(c, out)


def collect_assigned(block, out):
    for s in block:
        k = s[0]
        if k == "assign":
            for t in s[1]:
                base = t
                while base[0] == "index":
                    base = base[1]
                if base[0] == "name":
                    out.add(base[1])
        elif k == "callstat":
            c = s[1]
            if c[0] == "call" and c[1] == ("index", ("name", "table"), ("str", b"insert")):
                if c[2][0][0] == "name":
                    out.add(c[2][0][1])
        elif k == "if":
            for _, b in s[1]:
                collect_assigned(b, out)
            if s[2]:
                collect_assigned(s[2], out)
        elif k in ("forin", "fornum", "while", "do"):
            collect_assigned(s[-1], out)


def uses_name(node, name):
    if isinstance(node, tuple):
        if node[:2] == ("name", name):
            return True
        children = node[1:] if node and isinstance(node[0], str) else node
        return any(uses_name(c, name) for c in children)
    if isinstance(node, list):
        return any(uses_name(c, name) for c in node)
    return False


FLAG_GROUPS = {"ModFlag", "KeywordFlag"}


def flag_const(e):
    if e[0] == "index" and e[1][0] == "name" and e[1][1] in FLAG_GROUPS and e[2][0] == "str":
        return f"{e[1][1]}::{e[2][1].decode()}"
    return None


class Emitter:
    def __init__(self):
        self.ctx = None

    # -- expressions: returns (code, kind) with kind "val" (a Value) or "lit" (Into<Value>)

    def val(self, e):
        code, kind = self.expr(e)
        return code if kind == "val" else f"v({code})"

    def any(self, e):
        return self.expr(e)[0]

    def expr(self, e):
        k = e[0]
        if k == "nil":
            return "Value::Nil", "val"
        if k in ("true", "false"):
            return k, "lit"
        if k == "num":
            return rust_num(e[1], e[2]), "lit"
        if k == "str":
            return rust_str(e[1]), "lit"
        if k == "paren":
            return self.expr(e[1])
        if k == "name":
            return self.name(e[1])
        if k == "index":
            return self.index(e)
        if k == "safeindex":
            if e[1] == ("name", "SkillType"):
                return f"skill_type_named({self.any(e[2])})", "val"
            raise GenError("safe navigation on a non-SkillType table")
        if k == "call":
            return self.call(e)
        if k == "mcall":
            return self.mcall(e)
        if k == "table":
            return self.table(e), "val"
        if k == "func":
            if self.ctx is None:
                raise GenError("function value outside an entry function")
            return f"closure_descriptor({rust_str(self.ctx.key)}, a)", "val"
        if k == "unop":
            op, x = e[1], e[2]
            if op == "-":
                if x[0] == "num":
                    return rust_num(-x[1], "-" + x[2]), "lit"
                return f"neg({self.any(x)})", "val"
            if op == "not":
                raise GenError("`not` in value position")
            if op == "#":
                return f"len({self.ref(x)})", "val"
        if k == "binop":
            return self.binop(e)
        if k == "vararg":
            raise GenError("vararg expression")
        raise GenError(f"unsupported expression {k}")

    def ref(self, e):
        if e[0] == "name" and self.ctx and e[1] in self.ctx.vars:
            return "&" + self.ctx.vars[e[1]]
        if e[0] == "paren":
            return self.ref(e[1])
        return "&" + self.val(e)

    def name(self, n):
        if self.ctx and n in self.ctx.vars:
            r = self.ctx.vars[n]
            if self.ctx.reads.get(n, 0) == 1 and self.ctx.decl_loop.get(n) == self.ctx.loop:
                return r, "val"
            return f"{r}.clone()", "val"
        if n == "m_huge":
            return "f64::INFINITY", "lit"
        if n == "dmgTypes":
            return "dmg_types()", "val"
        if n == "conquerorList":
            return "conqueror_list()", "val"
        if n == "itemSlotName":
            return "Value::Nil", "val"
        raise GenError(f"free name {n}")

    def index(self, e):
        obj, key = e[1], e[2]
        fc = flag_const(e)
        if fc:
            return fc, "lit"
        if obj == ("name", "SkillType") and key[0] == "str":
            return f"st(SkillType::{key[1].decode()})", "val"
        if obj == ("name", "SkillType"):
            return f"skill_type_named({self.any(key)})", "val"
        if obj == ("name", "ModFlag"):
            return f"mod_flag_named({self.any(key)})", "val"
        if obj == ("name", "math") and key == ("str", b"huge"):
            return "f64::INFINITY", "lit"
        if obj == ("name", "data") and key[0] == "str":
            return f"data_const({rust_str(key[1])})", "val"
        if obj == ("name", "gemIdLookup"):
            return f"gem_id_lookup({self.any(key)})", "val"
        return f"index({self.ref(obj)}, {self.any(key)})", "val"

    def args(self, args):
        return ", ".join(self.any(a) for a in args)

    def vec(self, args):
        return "vec![" + ", ".join(self.val(a) for a in args) + "]"

    def call(self, e):
        fn, args = e[1], e[2]
        if fn[0] == "name":
            n = fn[1]
            if self.ctx and n in self.ctx.vars:
                raise GenError(f"call of local {n}")
            if n == "mod":
                return f"md!({self.args(args)})", "val"
            if n == "flag":
                return f"fl!({self.args(args)})", "val"
            if n == "tonumber":
                return f"tonumber({self.any(args[0])})", "val"
            if n == "bor":
                consts = [flag_const(a) for a in args]
                if all(consts):
                    return " | ".join(consts), "lit"
                raise GenError("bor of non-constant flags")
            if n == "firstToUpper":
                return f"first_to_upper({self.any(args[0])})", "val"
            if n == "combineToUpper":
                sep = self.any(args[1]) if len(args) > 1 else "Value::Nil"
                return f"combine_to_upper({self.any(args[0])}, {sep})", "val"
            if n == "explodeFunc":
                return f"explode_func({self.vec(args)})", "val"
            if n in ("grantedExtraSkill", "triggerExtraSkill", "extraSupport"):
                padded = [self.val(a) for a in args] + ["Value::Nil"] * (3 - len(args))
                return f"{snake(n)}({', '.join(padded)})", "val"
            if n == "parseLeechRateMod":
                return f"parse_leech_rate_mod({', '.join(self.val(a) for a in args)})", "val"
            if n == "triggeredSkillVariant":
                return f"triggered_skill_variant({self.val(args[0])})", "val"
            raise GenError(f"call of {n}")
        if fn[0] == "index" and fn[1][0] == "name" and fn[2][0] == "str":
            lib, f = fn[1][1], fn[2][1].decode()
            if lib == "math" and f == "min":
                return f"math_{f}({self.vec(args)})", "val"
            if lib == "math" and f == "floor":
                return f"math_floor({self.any(args[0])})", "val"
            if lib == "string" and f == "format":
                return f"format({self.any(args[0])}, {self.vec(args[1:])})", "val"
            if lib == "string" and f == "gsub":
                return self.gsub(args[0], args[1:]), "val"
            if lib == "string" and f in ("lower", "upper"):
                return f"{f}({self.any(args[0])})", "val"
        raise GenError(f"call of {fn}")

    def gsub(self, s, args):
        pat, repl = args[0], args[1]
        if repl == ("index", ("name", "string"), ("str", b"upper")):
            r = "GRepl::Upper"
        else:
            r = f"GRepl::Str({self.val(repl)})"
        return f"gsub({self.any(s)}, {self.any(pat)}, {r})"

    def mcall(self, e):
        obj, m, args = e[1], e[2], e[3]
        if m == "gsub":
            return self.gsub(obj, args), "val"
        if m in ("lower", "upper"):
            return f"{m}({self.any(obj)})", "val"
        if m == "sub":
            j = self.any(args[1]) if len(args) > 1 else "Value::Nil"
            return f"sub_str({self.any(obj)}, {self.any(args[0])}, {j})", "val"
        raise GenError(f"method {m}")

    def table(self, e):
        items = e[1]
        if not items:
            return "list![]"
        pos = [it for it in items if it[0] == "pos"]
        named = [it for it in items if it[0] == "named"]
        keyed = [it for it in items if it[0] == "keyed"]
        if pos and pos[-1][1][0] in ("call", "mcall", "vararg") and pos[-1] is items[-1]:
            last = pos[-1][1]
            single = last[0] == "call" and last[1][0] == "name" and last[1][1] in ("mod", "flag", "tonumber", "firstToUpper", "bor")
            if not single:
                raise GenError("multi-value expansion in table constructor")
        if not named and not keyed:
            return "list![" + ", ".join(self.any(it[1]) for it in pos) + "]"
        if not pos and not keyed:
            return "tbl! { " + ", ".join(f"{it[1]} = {self.any(it[2])}" for it in named) + " }"
        fields = [(f"v({rust_str(it[1])})", self.val(it[2])) for it in named]
        fields += [(self.val(it[1]), self.val(it[2])) for it in keyed]
        return ("mixed(vec![" + ", ".join(self.val(it[1]) for it in pos) + "], vec![" +
                ", ".join(f"({k}, {x})" for k, x in fields) + "])")

    def concat_parts(self, e, out):
        if e[0] == "binop" and e[1] == "..":
            self.concat_parts(e[2], out)
            self.concat_parts(e[3], out)
        else:
            out.append(self.any(e))

    ARITH = {"+": "add", "-": "sub", "*": "mul", "/": "div"}
    CMP = {"==": "eq({a}, {b})", "~=": "!eq({a}, {b})"}

    def binop(self, e):
        op, a, b = e[1], e[2], e[3]
        if op == "..":
            parts = []
            self.concat_parts(e, parts)
            return "cat!(" + ", ".join(parts) + ")", "val"
        if op in self.ARITH:
            return f"{self.ARITH[op]}({self.any(a)}, {self.any(b)})", "val"
        if op in self.CMP:
            return "v(" + self.CMP[op].format(a=self.any(a), b=self.any(b)) + ")", "val"
        if op == "and":
            return f"{{ let t = {self.val(a)}; if truthy(&t) {{ {self.val(b)} }} else {{ t }} }}", "val"
        if op == "or":
            if a[0] == "binop" and a[1] == "and" and always_truthy(a[3]):
                return f"if {self.cond(a[2])} {{ {self.val(a[3])} }} else {{ {self.val(b)} }}", "val"
            return f"{{ let t = {self.val(a)}; if truthy(&t) {{ t }} else {{ {self.val(b)} }} }}", "val"
        raise GenError(f"binop {op}")

    def cond(self, e):
        k = e[0]
        if k == "paren":
            return self.cond(e[1])
        if k == "binop" and e[1] in self.CMP:
            return self.CMP[e[1]].format(a=self.any(e[2]), b=self.any(e[3]))
        if k == "binop" and e[1] == "and":
            return f"({self.cond(e[2])} && {self.cond(e[3])})"
        if k == "binop" and e[1] == "or":
            return f"({self.cond(e[2])} || {self.cond(e[3])})"
        if k == "unop" and e[1] == "not":
            return f"!{self.cond(e[2])}"
        return f"truthy({self.ref(e)})"

    # -- statements

    def block(self, stmts, ind, top=False):
        lines = []
        for i, s in enumerate(stmts):
            last = top and i == len(stmts) - 1
            lines.extend(self.stmt(s, ind, last))
        return lines

    def bind(self, lua_name):
        r = snake(lua_name)
        self.ctx.vars[lua_name] = r
        self.ctx.decl_loop[lua_name] = self.ctx.loop
        return ("mut " if lua_name in self.ctx.assigned else "") + r

    def stmt(self, s, ind, last):
        p = "    " * ind
        k = s[0]
        if k == "return":
            if len(s[1]) > 1:
                raise GenError("multiple return values")
            x = self.val(s[1][0]) if s[1] else "Value::Nil"
            return [p + x] if last else [p + f"return {x};"]
        if k == "local":
            names, exprs = s[1], s[2]
            if len(exprs) > len(names) or (len(names) > 1 and exprs):
                raise GenError("multi-assignment local")
            vals = [self.val(x) for x in exprs] + ["Value::Nil"] * (len(names) - len(exprs))
            out = []
            for n, x in zip(names, vals):
                out.append(p + f"let {self.bind(n)} = {x};")
            return out
        if k == "assign":
            if len(s[1]) != 1 or len(s[2]) != 1:
                raise GenError("multi-assignment")
            t, x = s[1][0], s[2][0]
            if t[0] == "name":
                if t[1] not in self.ctx.vars:
                    raise GenError(f"assignment to global {t[1]}")
                return [p + f"{self.ctx.vars[t[1]]} = {self.val(x)};"]
            if t[0] == "index" and t[1][0] == "name" and t[1][1] in self.ctx.vars:
                return [p + f"set(&mut {self.ctx.vars[t[1][1]]}, {self.any(t[2])}, {self.any(x)});"]
            raise GenError("complex assignment target")
        if k == "callstat":
            c = s[1]
            if c[0] == "call" and c[1] == ("index", ("name", "table"), ("str", b"insert")) and len(c[2]) == 2 and c[2][0][0] == "name":
                return [p + f"push(&mut {self.ctx.vars[c[2][0][1]]}, {self.any(c[2][1])});"]
            raise GenError("call statement")
        if k == "if":
            out = []
            for i, (c, b) in enumerate(s[1]):
                head = "if" if i == 0 else "} else if"
                out.append(p + f"{head} {strip_parens(self.cond(c))} {{")
                out.extend(self.block(b, ind + 1, top=last and returns([s])))
            if s[2] is not None:
                out.append(p + "} else {")
                out.extend(self.block(s[2], ind + 1, top=last and returns([s])))
            out.append(p + "}")
            return out
        if k == "forin":
            names, exprs, body = s[1], s[2], s[3]
            if len(exprs) != 1:
                raise GenError("forin with several expressions")
            it = exprs[0]
            if it[0] == "call" and it[1] == ("name", "ipairs"):
                src = f"ipairs({self.ref(it[2][0])})"
                binds = [self.loop_bind(n) for n in names] + ["_"] * (2 - len(names))
                head = f"for ({binds[0]}, {binds[1]}) in {src} {{"
            elif it[0] == "mcall" and it[2] == "gmatch":
                head = f"for {self.loop_bind(names[0])} in gmatch({self.any(it[1])}, {self.any(it[3][0])}) {{"
            else:
                raise GenError("unsupported iterator")
            self.ctx.loop += 1
            inner = self.block(body, ind + 1)
            self.ctx.loop -= 1
            return [p + head] + inner + [p + "}"]
        raise GenError(f"statement {k}")

    def loop_bind(self, n):
        if n == "_":
            return "_"
        return self.bind(n)

    # -- entries

    def entry(self, key, val):
        if val[0] != "func":
            self.ctx = None
            return self.val(val), False
        _, params, vararg, body = val
        if vararg:
            raise GenError("vararg entry function")
        self.ctx = FuncCtx(key, params, body)
        lines = []
        for i, pn in enumerate(params):
            if pn == "_" or not uses_name(body, pn):
                continue
            lines.append(f"let {self.bind(pn)} = arg(a, {i});")
        stmts = self.block(body, 0, top=True)
        if not body or not returns(body):
            stmts.append("Value::Nil")
        lines.extend(stmts)
        self.ctx = None
        return lines, True


def strip_parens(c):
    if not (c.startswith("(") and c.endswith(")")):
        return c
    depth = 0
    for i, ch in enumerate(c):
        depth += ch == "("
        depth -= ch == ")"
        if depth == 0 and i < len(c) - 1:
            return c
    return c[1:-1]


def returns(block):
    if not block:
        return False
    s = block[-1]
    if s[0] == "return":
        return True
    if s[0] == "if" and s[2] is not None:
        return all(returns(b) for _, b in s[1]) and returns(s[2])
    return False


def always_truthy(e):
    k = e[0]
    if k in ("num", "str", "table", "true"):
        return True
    if k == "unop" and e[1] in ("-", "#"):
        return True
    if k == "binop" and e[1] in Emitter.ARITH or (k == "binop" and e[1] == ".."):
        return True
    if k == "call" and e[1][0] == "name" and e[1][1] in ("mod", "flag", "bor"):
        return True
    return False


WIDTH = 120
OPEN = {"(": ")", "[": "]", "{": "}"}


class Group:
    def __init__(self, open_):
        self.open = open_
        self.close = OPEN[open_]
        self.items = [[]]


def split_code(code):
    """Splits generated code into text and bracket groups whose items are separated by top-level commas."""
    root = Group("(")
    stack = [root]
    i, buf = 0, ""

    def flush():
        nonlocal buf
        if buf:
            stack[-1].items[-1].append(buf)
            buf = ""

    while i < len(code):
        c = code[i]
        if c == '"':
            j = i + 1
            while code[j] != '"':
                j += 2 if code[j] == "\\" else 1
            buf += code[i:j + 1]
            i = j + 1
            continue
        if c == "'" and i + 2 < len(code) and code[i + 2] == "'":
            buf += code[i:i + 3]
            i += 3
            continue
        if c in OPEN:
            flush()
            g = Group(c)
            stack[-1].items[-1].append(g)
            stack.append(g)
        elif c in ")]}":
            flush()
            stack.pop()
            if not stack:
                raise GenError("unbalanced")
        elif c == "," and len(stack) > 1:
            flush()
            stack[-1].items.append([])
            i += 1
            while i < len(code) and code[i] == " ":
                i += 1
            continue
        else:
            buf += c
        i += 1
    flush()
    if len(stack) != 1:
        raise GenError("unbalanced")
    return root.items[0]


def flat(parts):
    out = []
    for p in parts:
        if isinstance(p, str):
            out.append(p)
            continue
        items = [flat(it).strip() for it in p.items if it]
        inner = ", ".join(items)
        if p.open == "{":
            out.append("{ " + inner + " }" if inner else "{}")
        else:
            out.append(p.open + inner + p.close)
    return "".join(out)


def render(parts, indent):
    text = flat(parts)
    if indent + len(text) <= WIDTH:
        return text
    out = []
    for p in parts:
        if isinstance(p, str):
            out.append(p)
            continue
        items = [it for it in p.items if it]
        pad = " " * (indent + 4)
        body = "".join(pad + render(it, indent + 4).strip() + ",\n" for it in items)
        if p.open == "{" and len(items) == 1:
            body = body.rstrip(",\n") + "\n"
        out.append(p.open + "\n" + body + " " * indent + p.close)
    return "".join(out)


def wrap(line):
    stripped = line.lstrip(" ")
    indent = len(line) - len(stripped)
    if len(line) <= WIDTH:
        return line
    try:
        parts = split_code(stripped)
    except GenError:
        return line
    return " " * indent + render(parts, indent)


def gen_entries(em, items):
    """Yields (key, rust_code_lines) per table entry."""
    for it in items:
        if it[0] != "keyed" or it[1][0] != "str":
            raise GenError(f"unexpected table item {it[0]}")
        key = it[1][1].decode("utf-8")
        try:
            code, is_func = em.entry(key, it[2])
        except GenError as err:
            FAILURES.append((key, str(err)))
            em.ctx = None
            continue
        if not is_func:
            yield key, [f"l.set({rust_str(key)}, {code});"]
            continue
        # Lua functions that return `nil, remainder` need the two-value entry
        ctor = "Entry::func_extra" if any("triggered_skill_variant(" in c for c in code) else "Entry::func"
        if len(code) == 1:
            yield key, [f"l.set({rust_str(key)}, {ctor}(|a| {code[0]}));"]
            continue
        body = ["    " + c for c in code]
        yield key, [f"l.set({rust_str(key)}, {ctor}(|a| {{"] + body + ["}));"]


GENERATED = "// @generated by tools/modparser_gen/gen.py from src/Modules/ModParser.lua. Do not edit.\n"
SUPPORT_FNS = ["data_const", "gem_id_lookup", "dmg_types", "conqueror_list", "skill_type_named", "mod_flag_named",
               "closure_descriptor", "explode_func", "granted_extra_skill", "trigger_extra_skill", "extra_support",
               "triggered_skill_variant", "parse_leech_rate_mod"]


def header(body):
    """File header with only the imports `body` uses."""
    out = [GENERATED, "#![allow(unused_variables, clippy::all)]\n\n"]
    flags = [f for f in ("KeywordFlag", "ModFlag") if f + "::" in body]
    if flags:
        out.append("use pob_core::flags::" + (flags[0] if len(flags) == 1 else "{" + ", ".join(flags) + "}") + ";\n")
    core = [f for f in ("SkillType", "Value") if f + "::" in body]
    if core:
        out.append("use pob_core::" + (core[0] if len(core) == 1 else "{" + ", ".join(core) + "}") + ";\n")
    out.append(("\n" if flags or core else "") + "use crate::lua::*;\n")
    out.append("use crate::scan::" + ("{Entry, PatternList}" if "Entry::" in body else "PatternList") + ";\n")
    if any(re.search(r"(?<!fn )\b" + f + r"\(", body) for f in SUPPORT_FNS):
        out.append("use crate::support::*;\n")
    return "".join(out) + "\n"


def write_table(em, name, items, path, part=""):
    lines = [f"/// `{name}`{part}.\npub(crate) fn fill(l: &mut PatternList) {{\n"]
    for key, code in gen_entries(em, items):
        for c in code:
            lines.append(wrap("    " + c) + "\n")
    lines.append("}\n")
    body = "".join(lines)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(header(body) + body)


LOOKUPS = [
    ("suffixTypes", "suffix_types"),
    ("dmgTypes", "dmg_types"),
    ("penTypes", "pen_types"),
    ("resourceTypes", "resource_types"),
    ("flagTypes", "flag_types"),
    ("statusToEffectMap", "status_to_effect_map"),
    ("conquerorList", "conqueror_list"),
    ("unsupportedModList", "unsupported_mod_list"),
]
JEWEL_TABLES = [
    ("jewelOtherFuncs", "Other"),
    ("jewelSelfFuncs", "Self"),
    ("jewelSelfUnallocFuncs", "SelfUnalloc"),
    ("jewelThresholdFuncs", "Threshold"),
]


def write_lookups(em, tables, path):
    out = []
    for lua_name, fn in LOOKUPS:
        out.append(f"/// `{lua_name}`.\npub(crate) fn {fn}(l: &mut PatternList) {{\n")
        for key, code in gen_entries(em, tables[lua_name][1]):
            for c in code:
                out.append(wrap("    " + c) + "\n")
        out.append("}\n\n")
    body = "".join(out).rstrip("\n") + "\n"
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(header(body) + body)


def write_jewel_keys(tables, path):
    out = ["// @generated by tools/modparser_gen/gen.py from src/Modules/ModParser.lua. Do not edit.\n\n",
           "/// The radius-jewel function tables as `(type, key)` in source order.\n",
           "pub(crate) const JEWEL_FUNCS: &[(&str, &str)] = &[\n"]
    for lua_name, ty in JEWEL_TABLES:
        for it in tables[lua_name][1]:
            out.append(f"    ({rust_str(ty)}, {rust_str(it[1][1])}),\n")
    out.append("];\n")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("".join(out))


def main():
    src = open(LUA, encoding="utf-8").read()
    ast = lua_ast.parse(src)
    tables = {s[1][0]: s[2][0] for s in ast if s[0] == "local" and s[2] and s[2][0][0] == "table"}
    tables["dmgTypes"] = next(s[2][0] for s in ast if s[0] == "assign" and s[1][0] == ("name", "dmgTypes"))
    em = Emitter()
    write_lookups(em, tables, os.path.join(OUT, "lookups.rs"))
    write_jewel_keys(tables, os.path.join(OUT, "jewel_keys.rs"))
    files = {
        "formList": "forms.rs",
        "modNameList": "mod_names.rs",
        "modFlagList": "mod_flags.rs",
        "preFlagList": "pre_flags.rs",
        "modTagList": "mod_tags.rs",
    }
    os.makedirs(os.path.join(OUT, "special"), exist_ok=True)
    for name, fname in files.items():
        write_table(em, name, tables[name][1], os.path.join(OUT, fname))
    items = tables["specialModList"][1]
    chunks = [items[i:i + CHUNK] for i in range(0, len(items), CHUNK)]
    for n, chunk in enumerate(chunks, 1):
        write_table(em, "specialModList", chunk, os.path.join(OUT, "special", f"part{n:02}.rs"),
                    part=f", part {n} of {len(chunks)}")
    with open(os.path.join(OUT, "special", "mod.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("// @generated by tools/modparser_gen/gen.py from src/Modules/ModParser.lua. Do not edit.\n\n")
        for n in range(1, len(chunks) + 1):
            f.write(f"mod part{n:02};\n")
        f.write("\nuse crate::scan::PatternList;\n\n")
        f.write("/// `specialModList` as written in the source, before keys are anchored.\n")
        f.write("pub(crate) fn fill(l: &mut PatternList) {\n")
        for n in range(1, len(chunks) + 1):
            f.write(f"    part{n:02}::fill(l);\n")
        f.write("}\n")
    for k, err in FAILURES:
        print("FAIL", repr(k)[:100], err)
    print("ok", {k: len(tables[k][1]) for k in list(files) + ["specialModList"]}, "special chunks", len(chunks))


if __name__ == "__main__":
    main()
