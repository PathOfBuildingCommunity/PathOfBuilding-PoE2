//! A tree-walking evaluator for the Lua subset PoB's data modules are written in:
//! `local` declarations, assignments, `return`, `do ... end`, table constructors,
//! arithmetic, comparisons, `and`/`or`/`not`, string concatenation, calls, method
//! calls on strings (the `string` library) and tables, and `function ... end` expressions.
//! An interpreter may resolve globals in a host object instead (`setfenv`), which is how
//! the dat browser evaluates its row filter expressions.
//!
//! Statements are executed while they are parsed. A function body is only scanned for its
//! `end` when the function expression is evaluated; it is parsed and run if the function
//! is called, so bodies that are only stored (such as `preDamageFunc`) may use any syntax.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use anyhow::{Result, anyhow, bail};

use super::lexer::{Tok, Token, tokenize};
use super::strlib::StrFn;
use super::value::{Func, Key, Native, Table, Value};

/// A source file: its tokens and the name `debug.getinfo(f).short_src` reports.
#[derive(Debug)]
pub struct Chunk {
    pub name: String,
    tokens: Vec<Token>,
}

impl Chunk {
    pub fn new(name: &str, src: &[u8]) -> Result<Rc<Self>> {
        let tokens = tokenize(src).map_err(|e| anyhow!("{name}: {e}"))?;
        Ok(Rc::new(Self { name: name.to_string(), tokens }))
    }
}

#[derive(Debug)]
pub struct Closure {
    pub chunk: Rc<Chunk>,
    /// The line of the `function` keyword (`linedefined`).
    pub line: u32,
    params: Vec<String>,
    vararg: bool,
    /// Token index of the first token of the body.
    body: usize,
    scope: Scope,
}

type Scope = Rc<Frame>;

/// The locals of one function activation (block scoping is not modelled).
#[derive(Debug, Default)]
struct Frame {
    vars: RefCell<HashMap<String, Value>>,
    parent: Option<Scope>,
}

impl Frame {
    fn lookup(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.vars.borrow().get(name) {
            return Some(v.clone());
        }
        self.parent.as_ref()?.lookup(name)
    }

    /// Assigns an existing local; false when no frame declares `name`.
    fn assign(&self, name: &str, value: &Value) -> bool {
        if let Some(slot) = self.vars.borrow_mut().get_mut(name) {
            *slot = value.clone();
            return true;
        }
        self.parent.as_ref().is_some_and(|p| p.assign(name, value))
    }
}

pub struct Interp {
    globals: RefCell<HashMap<String, Value>>,
    /// When set, global names are looked up by indexing this value.
    env: Option<Value>,
}

impl Interp {
    pub fn new(globals: HashMap<String, Value>) -> Self {
        Self { globals: RefCell::new(globals), env: None }
    }

    /// An interpreter whose global reads index `env`, like a function after `setfenv(f, env)`.
    pub fn with_env(env: Value) -> Self {
        Self { globals: RefCell::default(), env: Some(env) }
    }

    /// Parses a chunk without evaluating it, so syntax errors surface before any run
    /// (as `loadstring` reports them).
    pub fn check_syntax(chunk: &Rc<Chunk>) -> Result<()> {
        let interp = Interp::new(HashMap::new());
        let mut exec = Exec { interp: &interp, chunk, pos: 0, scope: Rc::default(), varargs: Vec::new(), dead: 1 };
        exec.block().map_err(|e| anyhow!("{}:{}: {e}", chunk.name, exec.line()))?;
        if !matches!(exec.peek(), Tok::Eof) {
            bail!("{}:{}: '<eof>' expected near {:?}", chunk.name, exec.line(), exec.peek());
        }
        Ok(())
    }

    /// Runs a chunk (with no arguments) and returns what it returns.
    pub fn run_chunk(&self, chunk: &Rc<Chunk>) -> Result<Vec<Value>> {
        let closure = Closure { chunk: chunk.clone(), line: 0, params: Vec::new(), vararg: true, body: 0, scope: Rc::default() };
        self.call_closure(&closure, Vec::new())
    }

    pub fn call(&self, f: &Value, args: Vec<Value>) -> Result<Vec<Value>> {
        let Value::Func(func) = f else { bail!("attempt to call a {} value", f.type_name()) };
        match func.as_ref() {
            Func::Lua(closure) => self.call_closure(closure, args),
            Func::Native(Native::Str(f)) => super::strlib::call(*f, args),
            Func::Native(native) => call_native(*native, args),
        }
    }

    fn call_closure(&self, closure: &Closure, args: Vec<Value>) -> Result<Vec<Value>> {
        let frame = Frame { vars: RefCell::default(), parent: Some(closure.scope.clone()) };
        let mut args = args.into_iter();
        for param in &closure.params {
            frame.vars.borrow_mut().insert(param.clone(), args.next().unwrap_or(Value::Nil));
        }
        let varargs = if closure.vararg { args.collect() } else { Vec::new() };
        let mut exec = Exec { interp: self, chunk: &closure.chunk, pos: closure.body, scope: Rc::new(frame), varargs, dead: 0 };
        let returned = exec.block().map_err(|e| anyhow!("{}:{}: {e}", closure.chunk.name, exec.last_line()))?;
        Ok(returned.unwrap_or_default())
    }
}

/// An expression's result: one value, or all the values of a trailing call or `...`.
enum Multi {
    One(Value),
    Many(Vec<Value>),
}

impl Multi {
    fn one(self) -> Value {
        match self {
            Multi::One(v) => v,
            Multi::Many(vs) => vs.into_iter().next().unwrap_or(Value::Nil),
        }
    }

    fn all(self) -> Vec<Value> {
        match self {
            Multi::One(v) => vec![v],
            Multi::Many(vs) => vs,
        }
    }
}

/// Something a suffixed expression can denote: a plain value or an assignable place.
enum Place {
    Value(Multi),
    Name(String),
    Index(Value, Value),
}

struct Exec<'a> {
    interp: &'a Interp,
    chunk: &'a Rc<Chunk>,
    pos: usize,
    scope: Scope,
    varargs: Vec<Value>,
    /// Nonzero while parsing an operand `and`/`or` short-circuits away: it is parsed but
    /// not evaluated.
    dead: u32,
}

impl Exec<'_> {
    /// Runs statements up to the end of the block; `Some` when a `return` ran.
    fn block(&mut self) -> Result<Option<Vec<Value>>> {
        loop {
            match self.peek() {
                Tok::Eof | Tok::Sym("end" | "else" | "elseif" | "until") => return Ok(None),
                Tok::Sym("return") => {
                    self.pos += 1;
                    let values = if self.block_ends() { Vec::new() } else { self.expr_list()? };
                    self.eat(";");
                    if !self.block_ends() {
                        bail!("`return` must end its block");
                    }
                    return Ok(Some(values));
                }
                _ => self.statement()?,
            }
        }
    }

    fn block_ends(&self) -> bool {
        matches!(self.peek(), Tok::Eof | Tok::Sym("end" | "else" | "elseif" | "until" | ";"))
    }

    fn statement(&mut self) -> Result<()> {
        match self.peek() {
            Tok::Sym(";") => self.pos += 1,
            Tok::Sym("local") => {
                self.pos += 1;
                if self.eat("function") {
                    let line = self.tokens()[self.pos - 1].line;
                    let name = self.name()?;
                    self.declare(&name, Value::Nil);
                    let f = self.function_body(line)?;
                    self.declare(&name, f);
                    return Ok(());
                }
                let mut names = vec![self.name()?];
                while self.eat(",") {
                    names.push(self.name()?);
                }
                let mut values = if self.eat("=") { self.expr_list()? } else { Vec::new() }.into_iter();
                for name in names {
                    self.declare(&name, values.next().unwrap_or(Value::Nil));
                }
            }
            Tok::Sym("do") => {
                self.pos += 1;
                if let Some(values) = self.block()? {
                    bail!("`return` inside `do` is not supported ({} values)", values.len());
                }
                self.expect("end")?;
            }
            Tok::Name(_) | Tok::Sym("(") => self.expression_statement()?,
            other => bail!("unsupported statement starting with {other:?}"),
        }
        Ok(())
    }

    /// An assignment or a call statement.
    fn expression_statement(&mut self) -> Result<()> {
        let first = self.suffixed()?;
        if !matches!(self.peek(), Tok::Sym("=" | ",")) {
            return match first {
                Place::Value(_) => Ok(()),
                _ => bail!("syntax error: expected `=`"),
            };
        }
        let mut targets = vec![first];
        while self.eat(",") {
            targets.push(self.suffixed()?);
        }
        self.expect("=")?;
        let mut values = self.expr_list()?.into_iter();
        for target in targets {
            let value = values.next().unwrap_or(Value::Nil);
            match target {
                Place::Name(name) => self.assign(&name, value),
                Place::Index(table, key) => set_index(&table, &key, value)?,
                Place::Value(_) => bail!("cannot assign to a call"),
            }
        }
        Ok(())
    }

    fn expr_list(&mut self) -> Result<Vec<Value>> {
        let mut values = Vec::new();
        loop {
            let e = self.subexpr(0)?;
            if !self.eat(",") {
                values.extend(e.all());
                return Ok(values);
            }
            values.push(e.one());
        }
    }

    fn expr(&mut self) -> Result<Value> {
        Ok(self.subexpr(0)?.one())
    }

    /// Operator precedence parsing with Lua 5.1's priorities.
    fn subexpr(&mut self, limit: u8) -> Result<Multi> {
        let mut left = match *self.peek() {
            Tok::Sym(op @ ("not" | "-" | "#")) => {
                self.pos += 1;
                let operand = self.subexpr(UNARY_PRIORITY)?.one();
                Multi::One(self.unary(op, operand)?)
            }
            _ => self.simple()?,
        };
        while let Tok::Sym(op) = *self.peek() {
            let Some((lp, rp)) = binary_priority(op) else { break };
            if lp <= limit {
                break;
            }
            self.pos += 1;
            let l = left.one();
            let short_circuit = match op {
                "and" => !l.truthy(),
                "or" => l.truthy(),
                _ => false,
            };
            if short_circuit {
                self.dead += 1;
                let parsed = self.subexpr(rp);
                self.dead -= 1;
                parsed?;
                left = Multi::One(l);
                continue;
            }
            let r = self.subexpr(rp)?.one();
            left = Multi::One(match op {
                "and" | "or" => r,
                _ => self.binary(op, l, r)?,
            });
        }
        Ok(left)
    }

    fn simple(&mut self) -> Result<Multi> {
        let value = match self.peek().clone() {
            Tok::Num(n) => Value::Num(n),
            Tok::Str(s) => Value::Str(s.into()),
            Tok::Sym("nil") => Value::Nil,
            Tok::Sym("true") => Value::Bool(true),
            Tok::Sym("false") => Value::Bool(false),
            Tok::Sym("...") => {
                self.pos += 1;
                return Ok(Multi::Many(self.varargs.clone()));
            }
            Tok::Sym("{") => return Ok(Multi::One(self.table()?)),
            Tok::Sym("function") => {
                let line = self.tokens()[self.pos].line;
                self.pos += 1;
                return Ok(Multi::One(self.function_body(line)?));
            }
            _ => {
                return match self.suffixed()? {
                    Place::Value(v) => Ok(v),
                    Place::Name(name) => Ok(Multi::One(self.lookup(&name)?)),
                    Place::Index(t, k) => Ok(Multi::One(self.index(&t, &k)?)),
                };
            }
        };
        self.pos += 1;
        Ok(Multi::One(value))
    }

    /// `Name` or `( expr )` followed by `.name`, `[expr]` and call suffixes.
    fn suffixed(&mut self) -> Result<Place> {
        let mut place = match self.peek().clone() {
            Tok::Name(name) => {
                self.pos += 1;
                Place::Name(name)
            }
            Tok::Sym("(") => {
                self.pos += 1;
                let v = self.expr()?;
                self.expect(")")?;
                Place::Value(Multi::One(v))
            }
            other => bail!("unexpected {other:?}"),
        };
        loop {
            match self.peek() {
                Tok::Sym(".") => {
                    self.pos += 1;
                    let key = Value::str(&self.name()?);
                    place = Place::Index(self.indexable(place)?, key);
                }
                Tok::Sym("[") => {
                    self.pos += 1;
                    let key = self.expr()?;
                    self.expect("]")?;
                    place = Place::Index(self.indexable(place)?, key);
                }
                Tok::Sym(":") => {
                    self.pos += 1;
                    let method = self.name()?;
                    let object = self.indexable(place)?;
                    let f = self.index(&object, &Value::str(&method))?;
                    let mut args = vec![object];
                    args.extend(self.call_args()?);
                    if self.dead > 0 {
                        place = Place::Value(Multi::Many(Vec::new()));
                        continue;
                    }
                    if matches!(f, Value::Nil) {
                        bail!("attempt to call method '{method}' (a nil value)");
                    }
                    place = Place::Value(Multi::Many(self.interp.call(&f, args)?));
                }
                Tok::Sym("(" | "{") | Tok::Str(_) => {
                    let name = self.describe(&place);
                    let f = self.place_value(place)?;
                    let args = self.call_args()?;
                    if self.dead == 0 && !matches!(f, Value::Func(_)) {
                        bail!("attempt to call {}", operand(name, &f));
                    }
                    let results = if self.dead > 0 { Vec::new() } else { self.interp.call(&f, args)? };
                    place = Place::Value(Multi::Many(results));
                }
                _ => return Ok(place),
            }
        }
    }

    /// The value of `place`, about to be indexed; errors name the variable as LuaJIT does.
    fn indexable(&mut self, place: Place) -> Result<Value> {
        let name = self.describe(&place);
        let value = self.place_value(place)?;
        if self.dead == 0 && !matches!(value, Value::Table(_) | Value::Host(_) | Value::Str(_)) {
            bail!("attempt to index {}", operand(name, &value));
        }
        Ok(value)
    }

    /// How LuaJIT's runtime errors refer to the value at `place`.
    fn describe(&self, place: &Place) -> Option<String> {
        match place {
            Place::Name(name) if self.scope.lookup(name).is_some() => Some(format!("local '{name}'")),
            Place::Name(name) => Some(format!("global '{name}'")),
            Place::Index(_, Value::Str(key)) => Some(format!("field '{}'", String::from_utf8_lossy(key))),
            _ => None,
        }
    }

    fn place_value(&mut self, place: Place) -> Result<Value> {
        match place {
            Place::Value(v) => Ok(v.one()),
            Place::Name(name) => self.lookup(&name),
            Place::Index(t, k) => self.index(&t, &k),
        }
    }

    fn call_args(&mut self) -> Result<Vec<Value>> {
        match self.peek().clone() {
            Tok::Str(s) => {
                self.pos += 1;
                Ok(vec![Value::Str(s.into())])
            }
            Tok::Sym("{") => Ok(vec![self.table()?]),
            _ => {
                self.expect("(")?;
                if self.eat(")") {
                    return Ok(Vec::new());
                }
                let args = self.expr_list()?;
                self.expect(")")?;
                Ok(args)
            }
        }
    }

    fn table(&mut self) -> Result<Value> {
        self.expect("{")?;
        let mut table = Table::default();
        let mut positional = 0usize;
        loop {
            if self.eat("}") {
                break;
            }
            match (self.peek().clone(), self.peek_at(1)) {
                (Tok::Sym("["), _) => {
                    self.pos += 1;
                    let key = self.expr()?;
                    self.expect("]")?;
                    self.expect("=")?;
                    let value = self.expr()?;
                    self.set_field(&mut table, &key, value)?;
                }
                (Tok::Name(name), Tok::Sym("=")) => {
                    self.pos += 2;
                    let value = self.expr()?;
                    table.set(Key::Str(name.as_bytes().into()), value);
                }
                _ => {
                    let e = self.subexpr(0)?;
                    let last = matches!(self.peek(), Tok::Sym("}"));
                    let values = if last { e.all() } else { vec![e.one()] };
                    for value in values {
                        positional += 1;
                        table.set(Key::num(positional as f64), value);
                    }
                }
            }
            if !self.eat(",") && !self.eat(";") {
                self.expect("}")?;
                break;
            }
        }
        table.array_size = positional;
        Ok(Value::table(table))
    }

    fn set_field(&self, table: &mut Table, key: &Value, value: Value) -> Result<()> {
        if self.dead > 0 {
            return Ok(());
        }
        let Some(key) = key.to_key() else { bail!("table index is {}", key.type_name()) };
        table.set(key, value);
        Ok(())
    }

    /// After `function` (on `line`): the parameter list, then the body is skipped up to
    /// its `end`.
    fn function_body(&mut self, line: u32) -> Result<Value> {
        self.expect("(")?;
        let mut params = Vec::new();
        let mut vararg = false;
        if !self.eat(")") {
            loop {
                if self.eat("...") {
                    vararg = true;
                } else {
                    params.push(self.name()?);
                }
                if !self.eat(",") {
                    break;
                }
            }
            self.expect(")")?;
        }
        let body = self.pos;
        self.skip_to_end()?;
        let closure = Closure { chunk: self.chunk.clone(), line, params, vararg, body, scope: self.scope.clone() };
        Ok(Value::Func(Rc::new(Func::Lua(closure))))
    }

    /// Skips a block and its closing `end` by counting the keywords that open and close
    /// blocks (`for` and `while` open theirs with `do`).
    fn skip_to_end(&mut self) -> Result<()> {
        let mut depth = 1u32;
        loop {
            match self.peek() {
                Tok::Eof => bail!("missing `end`"),
                Tok::Sym("function" | "if" | "do" | "repeat") => depth += 1,
                Tok::Sym("end" | "until") => depth -= 1,
                _ => {}
            }
            self.pos += 1;
            if depth == 0 {
                return Ok(());
            }
        }
    }

    fn unary(&self, op: &str, v: Value) -> Result<Value> {
        if self.dead > 0 {
            return Ok(Value::Nil);
        }
        Ok(match (op, &v) {
            ("not", _) => Value::Bool(!v.truthy()),
            ("-", Value::Num(n)) => Value::Num(-n),
            ("#", Value::Str(s)) => Value::Num(s.len() as f64),
            ("#", Value::Table(t)) => Value::Num(t.borrow().border() as f64),
            // Host objects have no array part, like a dat row's `rowCache` table.
            ("#", Value::Host(_)) => Value::Num(0.0),
            _ => bail!("attempt to perform {op} on a {} value", v.type_name()),
        })
    }

    fn binary(&self, op: &str, l: Value, r: Value) -> Result<Value> {
        if self.dead > 0 {
            return Ok(Value::Nil);
        }
        if let (Value::Num(a), Value::Num(b)) = (&l, &r) {
            let (a, b) = (*a, *b);
            return Ok(match op {
                "+" => Value::Num(a + b),
                "-" => Value::Num(a - b),
                "*" => Value::Num(a * b),
                "/" => Value::Num(a / b),
                "%" => Value::Num(a - (a / b).floor() * b),
                "^" => Value::Num(a.powf(b)),
                "==" => Value::Bool(a == b),
                "~=" => Value::Bool(a != b),
                "<" => Value::Bool(a < b),
                "<=" => Value::Bool(a <= b),
                ">" => Value::Bool(a > b),
                ">=" => Value::Bool(a >= b),
                ".." => Value::Str(format!("{}{}", pob_core::lua_fmt::num_to_string(a), pob_core::lua_fmt::num_to_string(b)).as_bytes().into()),
                _ => bail!("unknown operator {op}"),
            });
        }
        match op {
            "==" => Ok(Value::Bool(raw_equal(&l, &r))),
            "~=" => Ok(Value::Bool(!raw_equal(&l, &r))),
            ".." => Ok(Value::Str([concat_part(&l)?, concat_part(&r)?].concat().into())),
            "<" | "<=" | ">" | ">=" => {
                let (Value::Str(a), Value::Str(b)) = (&l, &r) else { bail!("attempt to compare {} with {}", l.type_name(), r.type_name()) };
                Ok(Value::Bool(match op {
                    "<" => a < b,
                    "<=" => a <= b,
                    ">" => a > b,
                    _ => a >= b,
                }))
            }
            _ => bail!("attempt to perform arithmetic on a {} value", if matches!(l, Value::Num(_)) { r.type_name() } else { l.type_name() }),
        }
    }

    fn index(&self, table: &Value, key: &Value) -> Result<Value> {
        if self.dead > 0 {
            return Ok(Value::Nil);
        }
        match table {
            Value::Table(t) => Ok(key.to_key().map_or(Value::Nil, |k| t.borrow().get(&k))),
            Value::Host(h) => h.index(key),
            Value::Str(_) => Ok(match key {
                Value::Str(name) => StrFn::by_name(name).map_or(Value::Nil, |f| Value::Func(Rc::new(Func::Native(Native::Str(f))))),
                _ => Value::Nil,
            }),
            _ => bail!("attempt to index a {} value", table.type_name()),
        }
    }

    fn lookup(&self, name: &str) -> Result<Value> {
        if self.dead > 0 {
            return Ok(Value::Nil);
        }
        if let Some(v) = self.scope.lookup(name) {
            return Ok(v);
        }
        if let Some(env) = &self.interp.env {
            return self.index(env, &Value::str(name));
        }
        Ok(self.interp.globals.borrow().get(name).cloned().unwrap_or(Value::Nil))
    }

    fn declare(&self, name: &str, value: Value) {
        self.scope.vars.borrow_mut().insert(name.to_string(), value);
    }

    fn assign(&self, name: &str, value: Value) {
        if !self.scope.assign(name, &value) {
            self.interp.globals.borrow_mut().insert(name.to_string(), value);
        }
    }

    fn name(&mut self) -> Result<String> {
        match self.peek().clone() {
            Tok::Name(name) => {
                self.pos += 1;
                Ok(name)
            }
            other => bail!("expected a name, found {other:?}"),
        }
    }

    fn expect(&mut self, sym: &str) -> Result<()> {
        if self.eat(sym) { Ok(()) } else { bail!("expected `{sym}`, found {:?}", self.peek()) }
    }

    fn eat(&mut self, sym: &str) -> bool {
        let matches = matches!(self.peek(), Tok::Sym(s) if *s == sym);
        if matches {
            self.pos += 1;
        }
        matches
    }

    fn peek(&self) -> &Tok {
        &self.tokens()[self.pos.min(self.tokens().len() - 1)].tok
    }

    fn peek_at(&self, offset: usize) -> Tok {
        self.tokens().get(self.pos + offset).map_or(Tok::Eof, |t| t.tok.clone())
    }

    fn tokens(&self) -> &[Token] {
        &self.chunk.tokens
    }

    fn line(&self) -> u32 {
        self.tokens().get(self.pos).map_or(0, |t| t.line)
    }

    /// The line of the last token read: where a runtime error is raised.
    fn last_line(&self) -> u32 {
        self.tokens().get(self.pos.saturating_sub(1)).map_or(0, |t| t.line)
    }
}

const UNARY_PRIORITY: u8 = 8;

/// Left and right priorities of a binary operator (`lparser.c`).
fn binary_priority(op: &str) -> Option<(u8, u8)> {
    Some(match op {
        "or" => (1, 1),
        "and" => (2, 2),
        "<" | ">" | "<=" | ">=" | "~=" | "==" => (3, 3),
        ".." => (5, 4),
        "+" | "-" => (6, 6),
        "*" | "/" | "%" => (7, 7),
        "^" => (10, 9),
        _ => return None,
    })
}

fn set_index(table: &Value, key: &Value, value: Value) -> Result<()> {
    let Value::Table(t) = table else { bail!("attempt to index a {} value", table.type_name()) };
    let Some(key) = key.to_key() else { bail!("table index is {}", key.type_name()) };
    t.borrow_mut().set(key, value);
    Ok(())
}

fn raw_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Nil, Value::Nil) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Table(x), Value::Table(y)) => Rc::ptr_eq(x, y),
        (Value::Func(x), Value::Func(y)) => Rc::ptr_eq(x, y),
        (Value::Host(x), Value::Host(y)) => x.id() == y.id(),
        _ => false,
    }
}

fn concat_part(v: &Value) -> Result<Vec<u8>> {
    match v {
        Value::Str(s) => Ok(s.to_vec()),
        Value::Num(n) => Ok(pob_core::lua_fmt::num_to_string(*n).into_bytes()),
        _ => bail!("attempt to concatenate a {} value", v.type_name()),
    }
}

fn call_native(native: Native, args: Vec<Value>) -> Result<Vec<Value>> {
    let mut args = args.into_iter();
    let mut arg = || args.next().unwrap_or(Value::Nil);
    let result = match native {
        Native::SkillMod => {
            let (name, ty, value, flags, keyword_flags) = (arg(), arg(), arg(), arg(), arg());
            skill_mod(name, ty, value, flags, keyword_flags, args.collect())
        }
        Native::FlagMod => {
            let name = arg();
            skill_mod(name, Value::str("FLAG"), Value::Bool(true), Value::Num(0.0), Value::Num(0.0), args.collect())
        }
        Native::SkillDataMod => {
            let (key, value) = (arg(), arg());
            let mut data = Table::default();
            data.set(Key::Str(b"key".as_slice().into()), key);
            data.set(Key::Str(b"value".as_slice().into()), value);
            skill_mod(Value::str("SkillData"), Value::str("LIST"), Value::table(data), Value::Num(0.0), Value::Num(0.0), args.collect())
        }
        Native::BitOr => {
            let mut acc = 0i32;
            for v in args {
                let Value::Num(n) = v else { bail!("bad argument to bit.bor ({})", v.type_name()) };
                acc |= tobit(n);
            }
            Value::Num(f64::from(acc))
        }
        Native::Str(_) => unreachable!("string functions are dispatched in Interp::call"),
        Native::Or64 => {
            let mut acc = 0u64;
            for v in args.take_while(|v| !matches!(v, Value::Nil)) {
                let Value::Num(n) = v else { bail!("bad argument to OR64 ({})", v.type_name()) };
                acc |= n as u64;
            }
            Value::Num((acc & ((1 << 53) - 1)) as f64)
        }
    };
    Ok(vec![result])
}

/// `{ name = modName, type = modType, value = modVal, flags = flags or 0, keywordFlags = keywordFlags or 0, ... }`.
fn skill_mod(name: Value, ty: Value, value: Value, flags: Value, keyword_flags: Value, extra: Vec<Value>) -> Value {
    let or_zero = |v: Value| if v.truthy() { v } else { Value::Num(0.0) };
    let mut t = Table::default();
    t.set(Key::Str(b"name".as_slice().into()), name);
    t.set(Key::Str(b"type".as_slice().into()), ty);
    t.set(Key::Str(b"value".as_slice().into()), value);
    t.set(Key::Str(b"flags".as_slice().into()), or_zero(flags));
    t.set(Key::Str(b"keywordFlags".as_slice().into()), or_zero(keyword_flags));
    t.array_size = extra.len();
    for (i, v) in extra.into_iter().enumerate() {
        t.set(Key::num((i + 1) as f64), v);
    }
    Value::table(t)
}

/// LuaJIT's `tobit`: the number rounded to an integer, wrapped to a signed 32-bit value.
fn tobit(n: f64) -> i32 {
    n.round_ties_even().rem_euclid(4_294_967_296.0) as u32 as i32
}

/// `global 'x' (a nil value)`, or `a nil value` for an unnamed one.
fn operand(name: Option<String>, value: &Value) -> String {
    match name {
        Some(name) => format!("{name} (a {} value)", value.type_name()),
        None => format!("a {} value", value.type_name()),
    }
}
