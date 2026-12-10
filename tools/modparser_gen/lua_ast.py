"""A small Lua 5.1 tokenizer and parser producing a plain AST.

Nodes are tuples whose first element is the node kind. Expression kinds:
  ("nil",) ("true",) ("false",) ("vararg",)
  ("num", float, text) ("str", bytes)
  ("name", id) ("index", obj, key) ("safeindex", obj, key) ("call", fn, args) ("mcall", obj, name, args)
  ("func", params, is_vararg, body)
  ("table", [("pos", e) | ("named", key_str, e) | ("keyed", key_expr, e)])
  ("binop", op, a, b) ("unop", op, a) ("paren", e)
Statement kinds:
  ("local", names, exprs) ("assign", targets, exprs) ("callstat", call)
  ("if", [(cond, body)], else_body) ("fornum", var, start, stop, step, body)
  ("forin", names, exprs, body) ("while", cond, body) ("repeat", body, cond)
  ("do", body) ("return", exprs) ("break",) ("localfunc", name, func) ("funcstat", target, func)
"""

import re

KEYWORDS = {
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
}

SYMBOLS = ["?.", "...", "..", "==", "~=", "<=", ">=", "+", "-", "*", "/", "%", "^", "#", "<", ">", "=",
           "(", ")", "{", "}", "[", "]", ";", ":", ",", "."]

ESCAPES = {"n": 10, "t": 9, "r": 13, "a": 7, "b": 8, "f": 12, "v": 11, "\\": 92, '"': 34, "'": 39, "\n": 10}


LONG_COMMENT = re.compile(r"--\[(=*)\[")
NAME_RE = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
NUM_RE = re.compile(r"0[xX][0-9a-fA-F]+|(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?")
DEC_ESC = re.compile(r"\d{1,3}")
LONG_STR = re.compile(r"\[(=*)\[")


class Tok:
    __slots__ = ("kind", "val", "line")

    def __init__(self, kind, val, line):
        self.kind, self.val, self.line = kind, val, line

    def __repr__(self):
        return f"Tok({self.kind},{self.val!r},{self.line})"


def tokenize(src):
    toks = []
    i, n, line = 0, len(src), 1
    while i < n:
        c = src[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c.isspace():
            i += 1
            continue
        if src.startswith("--", i):
            m = LONG_COMMENT.match(src, i)
            if m:
                close = "]" + m.group(1) + "]"
                j = src.index(close, i + len(m.group(0)))
                line += src.count("\n", i, j)
                i = j + len(close)
            else:
                j = src.find("\n", i)
                i = n if j < 0 else j
            continue
        if c.isalpha() or c == "_":
            m = NAME_RE.match(src, i)
            w = m.group(0)
            toks.append(Tok("kw" if w in KEYWORDS else "name", w, line))
            i += len(w)
            continue
        if c.isdigit() or (c == "." and i + 1 < n and src[i + 1].isdigit()):
            m = NUM_RE.match(src, i)
            t = m.group(0)
            v = float(int(t, 16)) if t[:2].lower() == "0x" else float(t)
            toks.append(Tok("num", (v, t), line))
            i += len(t)
            continue
        if c in "\"'":
            q = c
            i += 1
            buf = bytearray()
            while src[i] != q:
                ch = src[i]
                if ch == "\\":
                    i += 1
                    e = src[i]
                    if e.isdigit():
                        m = DEC_ESC.match(src, i)
                        buf.append(int(m.group(0)))
                        i += len(m.group(0))
                        continue
                    buf.append(ESCAPES[e])
                    i += 1
                    continue
                buf.extend(ch.encode("utf-8"))
                i += 1
            i += 1
            toks.append(Tok("str", bytes(buf), line))
            continue
        m = LONG_STR.match(src, i)
        if m:
            close = "]" + m.group(1) + "]"
            j = src.index(close, i + len(m.group(0)))
            body = src[i + len(m.group(0)):j]
            if body.startswith("\n"):
                body = body[1:]
            line += src.count("\n", i, j)
            toks.append(Tok("str", body.encode("utf-8"), line))
            i = j + len(close)
            continue
        for s in SYMBOLS:
            if src.startswith(s, i):
                toks.append(Tok("op", s, line))
                i += len(s)
                break
        else:
            raise SyntaxError(f"bad char {c!r} at line {line}")
    toks.append(Tok("eof", None, line))
    return toks


BINPRI = {
    "or": (1, 1), "and": (2, 2),
    "<": (3, 3), ">": (3, 3), "<=": (3, 3), ">=": (3, 3), "~=": (3, 3), "==": (3, 3),
    "..": (5, 4), "+": (6, 6), "-": (6, 6), "*": (7, 7), "/": (7, 7), "%": (7, 7), "^": (10, 9),
}
UNARY_PRI = 8


class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.p = 0

    def peek(self, k=0):
        return self.toks[self.p + k]

    def next(self):
        t = self.toks[self.p]
        self.p += 1
        return t

    def check(self, kind, val=None):
        t = self.peek()
        return t.kind == kind and (val is None or t.val == val)

    def accept(self, kind, val=None):
        if self.check(kind, val):
            return self.next()
        return None

    def expect(self, kind, val=None):
        t = self.next()
        if t.kind != kind or (val is not None and t.val != val):
            raise SyntaxError(f"expected {kind} {val!r}, got {t}")
        return t

    def block(self):
        stmts = []
        while True:
            t = self.peek()
            if t.kind == "eof" or (t.kind == "kw" and t.val in ("end", "else", "elseif", "until")):
                return stmts
            if t.kind == "kw" and t.val == "return":
                self.next()
                exprs = []
                if not (self.check("eof") or (self.peek().kind == "kw" and self.peek().val in ("end", "else", "elseif", "until")) or self.check("op", ";")):
                    exprs = self.exprlist()
                self.accept("op", ";")
                stmts.append(("return", exprs))
                return stmts
            stmts.append(self.statement())
            self.accept("op", ";")

    def statement(self):
        t = self.peek()
        if t.kind == "kw":
            v = t.val
            if v == "if":
                self.next()
                clauses = []
                cond = self.expr()
                self.expect("kw", "then")
                clauses.append((cond, self.block()))
                els = None
                while True:
                    if self.accept("kw", "elseif"):
                        cond = self.expr()
                        self.expect("kw", "then")
                        clauses.append((cond, self.block()))
                    elif self.accept("kw", "else"):
                        els = self.block()
                        self.expect("kw", "end")
                        break
                    else:
                        self.expect("kw", "end")
                        break
                return ("if", clauses, els)
            if v == "while":
                self.next()
                cond = self.expr()
                self.expect("kw", "do")
                body = self.block()
                self.expect("kw", "end")
                return ("while", cond, body)
            if v == "do":
                self.next()
                body = self.block()
                self.expect("kw", "end")
                return ("do", body)
            if v == "for":
                self.next()
                n1 = self.expect("name").val
                if self.accept("op", "="):
                    a = self.expr()
                    self.expect("op", ",")
                    b = self.expr()
                    c = self.expr() if self.accept("op", ",") else None
                    self.expect("kw", "do")
                    body = self.block()
                    self.expect("kw", "end")
                    return ("fornum", n1, a, b, c, body)
                names = [n1]
                while self.accept("op", ","):
                    names.append(self.expect("name").val)
                self.expect("kw", "in")
                exprs = self.exprlist()
                self.expect("kw", "do")
                body = self.block()
                self.expect("kw", "end")
                return ("forin", names, exprs, body)
            if v == "repeat":
                self.next()
                body = self.block()
                self.expect("kw", "until")
                return ("repeat", body, self.expr())
            if v == "function":
                self.next()
                target = ("name", self.expect("name").val)
                while self.accept("op", "."):
                    target = ("index", target, ("str", self.expect("name").val.encode()))
                if self.accept("op", ":"):
                    raise SyntaxError("method definitions unsupported")
                return ("funcstat", target, self.funcbody())
            if v == "local":
                self.next()
                if self.accept("kw", "function"):
                    name = self.expect("name").val
                    return ("localfunc", name, self.funcbody())
                names = [self.expect("name").val]
                while self.accept("op", ","):
                    names.append(self.expect("name").val)
                exprs = self.exprlist() if self.accept("op", "=") else []
                return ("local", names, exprs)
            if v == "break":
                self.next()
                return ("break",)
        e = self.suffixedexp()
        if self.check("op", "=") or self.check("op", ","):
            targets = [e]
            while self.accept("op", ","):
                targets.append(self.suffixedexp())
            self.expect("op", "=")
            return ("assign", targets, self.exprlist())
        if e[0] not in ("call", "mcall"):
            raise SyntaxError(f"syntax error near line {self.peek().line}")
        return ("callstat", e)

    def funcbody(self):
        self.expect("op", "(")
        params, vararg = [], False
        if not self.check("op", ")"):
            while True:
                if self.accept("op", "..."):
                    vararg = True
                    break
                params.append(self.expect("name").val)
                if not self.accept("op", ","):
                    break
        self.expect("op", ")")
        body = self.block()
        self.expect("kw", "end")
        return ("func", params, vararg, body)

    def exprlist(self):
        es = [self.expr()]
        while self.accept("op", ","):
            es.append(self.expr())
        return es

    def primaryexp(self):
        t = self.next()
        if t.kind == "name":
            return ("name", t.val)
        if t.kind == "op" and t.val == "(":
            e = self.expr()
            self.expect("op", ")")
            return ("paren", e)
        raise SyntaxError(f"unexpected {t}")

    def suffixedexp(self):
        e = self.primaryexp()
        while True:
            if self.accept("op", "?."):
                if self.accept("op", "["):
                    k = self.expr()
                    self.expect("op", "]")
                else:
                    k = ("str", self.expect("name").val.encode())
                e = ("safeindex", e, k)
            elif self.accept("op", "."):
                e = ("index", e, ("str", self.expect("name").val.encode()))
            elif self.accept("op", "["):
                k = self.expr()
                self.expect("op", "]")
                e = ("index", e, k)
            elif self.accept("op", ":"):
                name = self.expect("name").val
                e = ("mcall", e, name, self.callargs())
            elif self.check("op", "(") or self.check("str") or self.check("op", "{"):
                e = ("call", e, self.callargs())
            else:
                return e

    def callargs(self):
        if self.check("str"):
            return [("str", self.next().val)]
        if self.check("op", "{"):
            return [self.table()]
        self.expect("op", "(")
        if self.accept("op", ")"):
            return []
        args = self.exprlist()
        self.expect("op", ")")
        return args

    def table(self):
        self.expect("op", "{")
        items = []
        while not self.check("op", "}"):
            if self.accept("op", "["):
                k = self.expr()
                self.expect("op", "]")
                self.expect("op", "=")
                items.append(("keyed", k, self.expr()))
            elif self.check("name") and self.peek(1).kind == "op" and self.peek(1).val == "=":
                k = self.next().val
                self.next()
                items.append(("named", k, self.expr()))
            else:
                items.append(("pos", self.expr()))
            if not (self.accept("op", ",") or self.accept("op", ";")):
                break
        self.expect("op", "}")
        return ("table", items)

    def simpleexp(self):
        t = self.peek()
        if t.kind == "num":
            self.next()
            return ("num", t.val[0], t.val[1])
        if t.kind == "str":
            self.next()
            return ("str", t.val)
        if t.kind == "kw" and t.val in ("nil", "true", "false"):
            self.next()
            return (t.val,)
        if t.kind == "op" and t.val == "...":
            self.next()
            return ("vararg",)
        if t.kind == "op" and t.val == "{":
            return self.table()
        if t.kind == "kw" and t.val == "function":
            self.next()
            return self.funcbody()
        return self.suffixedexp()

    def expr(self, limit=0):
        t = self.peek()
        if (t.kind == "kw" and t.val == "not") or (t.kind == "op" and t.val in ("-", "#")):
            self.next()
            e = ("unop", t.val, self.expr(UNARY_PRI))
        else:
            e = self.simpleexp()
        while True:
            t = self.peek()
            op = t.val if t.kind in ("op", "kw") else None
            if op not in BINPRI or BINPRI[op][0] <= limit:
                return e
            self.next()
            rhs = self.expr(BINPRI[op][1])
            e = ("binop", op, e, rhs)


def parse(src):
    return Parser(tokenize(src)).block()


def parse_expr(src):
    p = Parser(tokenize(src))
    e = p.expr()
    p.expect("eof")
    return e
