//! `spec.lua` as the spec editor holds it (`main.datSpecs`): every table's column list
//! with all of its fields, saved back with `writeLuaTable` exactly as `Main.lua` writes it.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};

use super::spec::{ColSpec, DataType, Specs};
use crate::lua_lit::{Lit, LitTable, parse_return};
use crate::lua_util::write_lua_table;

/// One column of a table's spec. Fields the file leaves out stay out when saved.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecCol {
    pub name: String,
    pub ty: DataType,
    pub list: bool,
    pub ref_to: Option<String>,
    pub width: f64,
    pub enum_base: Option<f64>,
    /// Fields the editor doesn't know, kept as they are.
    pub extra: Vec<(Lit, Lit)>,
}

impl SpecCol {
    /// The column `AddSpecCol` appends.
    pub fn new_int() -> Self {
        Self { name: String::new(), ty: DataType::Int, list: false, ref_to: Some(String::new()), width: 150.0, enum_base: None, extra: Vec::new() }
    }

    pub fn ref_to(&self) -> &str {
        self.ref_to.as_deref().unwrap_or("")
    }

    pub fn to_col_spec(&self) -> ColSpec {
        ColSpec {
            name: self.name.clone(),
            ty: self.ty,
            list: self.list,
            ref_to: self.ref_to().to_lowercase(),
            enum_base: self.enum_base.unwrap_or(0.0) as i64,
        }
    }

    fn parse(lit: &Lit) -> Result<Self> {
        let Some(t) = lit.as_table() else { bail!("column is not a table") };
        let mut col = Self { name: String::new(), ty: DataType::Int, list: false, ref_to: None, width: 150.0, enum_base: None, extra: Vec::new() };
        let mut has_type = false;
        for (k, v) in &t.entries {
            match (k.as_str(), v) {
                (Some("name"), Lit::Str(s)) => col.name = s.clone(),
                (Some("type"), Lit::Str(s)) => {
                    col.ty = DataType::parse(s).with_context(|| format!("unknown column type {s:?}"))?;
                    has_type = true;
                }
                (Some("list"), Lit::Bool(b)) => col.list = *b,
                (Some("refTo"), Lit::Str(s)) => col.ref_to = Some(s.clone()),
                (Some("width"), Lit::Num(n)) => col.width = *n,
                (Some("enumBase"), Lit::Num(n)) => col.enum_base = Some(*n),
                _ => col.extra.push((k.clone(), v.clone())),
            }
        }
        if !has_type {
            bail!("column has no type");
        }
        Ok(col)
    }

    fn to_lit(&self) -> Lit {
        let s = |v: &str| Lit::Str(v.to_string());
        let mut entries = vec![(s("list"), Lit::Bool(self.list)), (s("name"), s(&self.name)), (s("type"), s(self.ty.name())), (s("width"), Lit::Num(self.width))];
        if let Some(r) = &self.ref_to {
            entries.push((s("refTo"), s(r)));
        }
        if let Some(e) = self.enum_base {
            entries.push((s("enumBase"), Lit::Num(e)));
        }
        entries.extend(self.extra.iter().cloned());
        Lit::Table(LitTable { entries })
    }
}

/// Every table's spec, keyed by lower-case table name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpecDoc {
    pub tables: BTreeMap<String, Vec<SpecCol>>,
}

impl SpecDoc {
    pub fn load(path: &Path) -> Result<Self> {
        let src = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&src).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn parse(src: &str) -> Result<Self> {
        let Lit::Table(root) = parse_return(src)? else { bail!("the spec does not return a table") };
        let mut tables = BTreeMap::new();
        for (name, cols) in root.entries {
            let (Lit::Str(name), Lit::Table(cols)) = (name, cols) else { continue };
            let cols = cols.array().into_iter().map(SpecCol::parse).collect::<Result<Vec<_>>>().with_context(|| format!("spec for {name}"))?;
            tables.insert(name, cols);
        }
        Ok(Self { tables })
    }

    /// `main.datSpecs[name]`, created empty the way `Dat64File` does for a table the spec lacks.
    pub fn table_mut(&mut self, name: &str) -> &mut Vec<SpecCol> {
        self.tables.entry(name.to_lowercase()).or_default()
    }

    pub fn columns(&self, name: &str) -> &[SpecCol] {
        self.tables.get(&name.to_lowercase()).map_or(&[], Vec::as_slice)
    }

    /// The parsed schema the table reader uses.
    pub fn to_specs(&self) -> Specs {
        self.tables.iter().map(|(name, cols)| (name.to_lowercase(), cols.iter().map(SpecCol::to_col_spec).collect())).collect()
    }

    /// `'return ' .. writeLuaTable(datSpecs, 1)`, with `\n` line ends.
    pub fn to_lua(&self) -> String {
        let entries = self
            .tables
            .iter()
            .map(|(name, cols)| {
                let cols = cols.iter().enumerate().map(|(i, c)| (Lit::Num((i + 1) as f64), c.to_lit())).collect();
                (Lit::Str(name.clone()), Lit::Table(LitTable { entries: cols }))
            })
            .collect();
        let mut out = String::from("return ");
        write_lua_table(&mut out, &LitTable { entries }, Some(1));
        out
    }

    /// Writes the spec in text mode, as Lua's `io.open(path, "w")` does.
    pub fn save(&self, path: &Path) -> Result<()> {
        let text = self.to_lua();
        #[cfg(windows)]
        let text = text.replace('\n', "\r\n");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
    }
}

/// `ListControl`'s drag reorder: the item at `from` moves to `to` (both 0-based).
pub fn move_col(cols: &mut Vec<SpecCol>, from: usize, to: usize) {
    if from >= cols.len() {
        return;
    }
    let col = cols.remove(from);
    cols.insert(to.min(cols.len()), col);
}
