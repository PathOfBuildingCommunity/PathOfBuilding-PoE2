//! Aggregate queries (`Sum`, `More`, `Flag`, `Override`, `List`, `Tabulate`, ...).
//!
//! Every query walks this store and then its parents, but evaluates tagged mods against
//! the store the query started from (the Lua `context` argument).

use std::collections::HashMap;

use pob_core::common::round_to;
use pob_core::{Mod, ModType, Value, match_keyword_flags};

use super::{ModCfg, ModRef, ModStore, Storage, StoreKind, Tabulated};

type Limits = HashMap<String, f64>;

#[derive(Clone, Copy)]
enum SourceRule {
    /// `mod.source:match("[^:]+") == source`.
    Prefix,
    /// The prefix rule, or an exact match (`ModDB:Sum`).
    PrefixOrExact,
    /// No source restriction (`ignoreSourceInCheckConditions`).
    Ignore,
}

struct Filter<'a> {
    ty: Option<ModType>,
    flags: u64,
    keyword_flags: u64,
    source: Option<&'a str>,
}

impl<'a> Filter<'a> {
    fn new(ty: Option<ModType>, cfg: Option<&'a ModCfg>) -> Self {
        Self {
            ty,
            flags: cfg.map_or(0, |c| c.flags),
            keyword_flags: cfg.map_or(0, |c| c.keyword_flags),
            source: cfg.and_then(|c| c.source.as_deref()),
        }
    }

    fn matches(&self, m: &Mod, rule: SourceRule) -> bool {
        if self.ty.is_some_and(|t| t != m.ty) {
            return false;
        }
        if self.flags & m.flags != m.flags || !match_keyword_flags(self.keyword_flags, m.keyword_flags) {
            return false;
        }
        let Some(source) = self.source else { return true };
        let mod_source = m.source.as_deref();
        match rule {
            SourceRule::Ignore => true,
            SourceRule::Prefix => mod_source.and_then(source_category) == Some(source),
            SourceRule::PrefixOrExact => mod_source.is_some_and(|s| source_category(s) == Some(source) || s == source),
        }
    }
}

/// `source:match("[^:]+")`.
fn source_category(source: &str) -> Option<&str> {
    source.split(':').find(|s| !s.is_empty())
}

impl ModStore {
    /// The mods this level of the store holds for `name`, in query order.
    fn bucket(&self, name: &str) -> Vec<ModRef> {
        match &*self.storage.borrow() {
            Storage::Db(map) => map.get(name).cloned().unwrap_or_default(),
            Storage::List(list) => list.iter().filter(|m| m.name == name).cloned().collect(),
        }
    }

    fn for_each_match(&self, names: &[&str], filter: &Filter, rule: SourceRule, mut f: impl FnMut(&ModRef) -> bool) -> bool {
        for name in names {
            for m in self.bucket(name) {
                if filter.matches(&m, rule) && !f(&m) {
                    return false;
                }
            }
        }
        true
    }

    /// Evaluates a mod for an aggregate query; untagged mods use their raw value.
    fn query_value(&self, m: &Mod, cfg: Option<&ModCfg>, limits: Option<&mut Limits>) -> Value {
        if m.tags.is_empty() {
            return m.value.clone();
        }
        self.eval_mod(m, cfg, limits)
    }

    pub fn sum(&self, ty: ModType, cfg: Option<&ModCfg>, names: &[&str]) -> f64 {
        self.sum_from(self, ty, cfg, names)
    }

    fn sum_from(&self, context: &ModStore, ty: ModType, cfg: Option<&ModCfg>, names: &[&str]) -> f64 {
        let filter = Filter::new(Some(ty), cfg);
        let is_db = self.kind() == StoreKind::Db;
        let rule = if is_db { SourceRule::PrefixOrExact } else { SourceRule::Prefix };
        let mut limits = Limits::new();
        let mut result = 0.0;
        self.for_each_match(names, &filter, rule, |m| {
            let limits = (is_db && !m.tags.is_empty()).then_some(&mut limits);
            result += context.query_value(m, cfg, limits).arith_num().unwrap_or(0.0);
            true
        });
        if let Some(parent) = &self.parent() {
            result += parent.sum_from(context, ty, cfg, names);
        }
        result
    }

    pub fn more(&self, cfg: Option<&ModCfg>, names: &[&str]) -> f64 {
        self.more_from(self, cfg, names)
    }

    fn more_from(&self, context: &ModStore, cfg: Option<&ModCfg>, names: &[&str]) -> f64 {
        let filter = Filter::new(Some(ModType::More), cfg);
        let is_db = self.kind() == StoreKind::Db;
        let data = pob_data::global();
        let mut limits = Limits::new();
        let mut result = 1.0;
        let mut precision: Option<f64> = None;
        for name in names {
            let mut mod_result = 1.0;
            self.for_each_match(&[name], &filter, SourceRule::Prefix, |m| {
                let limits = (is_db && !m.tags.is_empty()).then_some(&mut limits);
                let value = context.query_value(m, cfg, limits).arith_num().unwrap_or(0.0);
                mod_result *= 1.0 + value / 100.0;
                let hp = data.high_precision(&m.name, "MORE");
                precision = match precision {
                    Some(p) => Some(p.max(hp.unwrap_or(p))),
                    None => hp,
                };
                true
            });
            result = match precision {
                Some(p) => {
                    let power = 10f64.powf(p);
                    (result * mod_result * power).floor() / power
                }
                None => result * round_to(mod_result, 2),
            };
        }
        if let Some(parent) = &self.parent() {
            result *= parent.more_from(context, cfg, names);
        }
        result
    }

    pub fn flag(&self, cfg: Option<&ModCfg>, names: &[&str]) -> bool {
        self.flag_from(self, cfg, names)
    }

    fn flag_from(&self, context: &ModStore, cfg: Option<&ModCfg>, names: &[&str]) -> bool {
        let filter = Filter::new(Some(ModType::Flag), cfg);
        let ignore_source = self.kind() == StoreKind::Db && cfg.is_some_and(|c| c.ignore_source_in_check_conditions);
        let rule = if ignore_source { SourceRule::Ignore } else { SourceRule::Prefix };
        let mut found = false;
        self.for_each_match(names, &filter, rule, |m| {
            found = context.query_value(m, cfg, None).truthy();
            !found
        });
        if found {
            return true;
        }
        self.parent().as_ref().is_some_and(|p| p.flag_from(context, cfg, names))
    }

    /// The first applicable override, or `Nil`.
    pub fn override_value(&self, cfg: Option<&ModCfg>, names: &[&str]) -> Value {
        self.override_from(self, cfg, names)
    }

    fn override_from(&self, context: &ModStore, cfg: Option<&ModCfg>, names: &[&str]) -> Value {
        let filter = Filter::new(Some(ModType::Override), cfg);
        let mut found = Value::Nil;
        self.for_each_match(names, &filter, SourceRule::Prefix, |m| {
            let value = context.query_value(m, cfg, None);
            if value.truthy() {
                found = value;
                return false;
            }
            true
        });
        if found.truthy() {
            return found;
        }
        match &self.parent() {
            Some(parent) => parent.override_from(context, cfg, names),
            None => Value::Nil,
        }
    }

    /// `Override` for numeric overrides.
    pub fn override_num(&self, cfg: Option<&ModCfg>, names: &[&str]) -> Option<f64> {
        self.override_value(cfg, names).as_num()
    }

    pub fn list(&self, cfg: Option<&ModCfg>, names: &[&str]) -> Vec<Value> {
        let mut result = Vec::new();
        self.list_from(self, &mut result, cfg, names);
        result
    }

    fn list_from(&self, context: &ModStore, result: &mut Vec<Value>, cfg: Option<&ModCfg>, names: &[&str]) {
        let filter = Filter::new(Some(ModType::List), cfg);
        self.for_each_match(names, &filter, SourceRule::Prefix, |m| {
            let value = context.query_value(m, cfg, None);
            if value.truthy() {
                result.push(value);
            }
            true
        });
        if let Some(parent) = &self.parent() {
            parent.list_from(context, result, cfg, names);
        }
    }

    /// Every applicable mod with its evaluated value; `ty: None` matches all types.
    pub fn tabulate(&self, ty: Option<ModType>, cfg: Option<&ModCfg>, names: &[&str]) -> Vec<Tabulated> {
        let mut result = Vec::new();
        self.tabulate_from(self, &mut result, ty, cfg, names);
        result
    }

    fn tabulate_from(&self, context: &ModStore, result: &mut Vec<Tabulated>, ty: Option<ModType>, cfg: Option<&ModCfg>, names: &[&str]) {
        let filter = Filter::new(ty, cfg);
        let is_db = self.kind() == StoreKind::Db;
        let mut limits = Limits::new();
        self.for_each_match(names, &filter, SourceRule::Prefix, |m| {
            let limits = (is_db && !m.tags.is_empty()).then_some(&mut limits);
            let value = context.query_value(m, cfg, limits);
            let nonzero = value.as_num() != Some(0.0) || m.ty == ModType::Override;
            if value.truthy() && nonzero {
                result.push(Tabulated { value, m: m.clone() });
            }
            true
        });
        if let Some(parent) = &self.parent() {
            parent.tabulate_from(context, result, ty, cfg, names);
        }
    }

    /// The largest positive `MAX` value, if any.
    pub fn max(&self, cfg: Option<&ModCfg>, names: &[&str]) -> Option<f64> {
        let mut max: Option<f64> = None;
        for row in self.tabulate(Some(ModType::Max), cfg, names) {
            let value = self.eval_mod(&row.m, cfg, None).num_or(0.0);
            if value > max.unwrap_or(0.0) {
                max = Some(value);
            }
        }
        max
    }

    pub fn has_mod(&self, ty: ModType, cfg: Option<&ModCfg>, names: &[&str]) -> bool {
        let filter = Filter::new(Some(ty), cfg);
        let found = !self.for_each_match(names, &filter, SourceRule::Prefix, |_| false);
        found || self.parent().as_ref().is_some_and(|p| p.has_mod(ty, cfg, names))
    }

    pub fn sum_positive_values(&self, ty: ModType, cfg: Option<&ModCfg>, name: &str) -> f64 {
        self.tabulate(Some(ty), cfg, &[name]).iter().filter_map(|r| r.value.as_num()).filter(|v| *v > 0.0).sum()
    }

    pub fn sum_negative_values(&self, ty: ModType, cfg: Option<&ModCfg>, name: &str) -> f64 {
        self.tabulate(Some(ty), cfg, &[name]).iter().filter_map(|r| r.value.as_num()).filter(|v| *v < 0.0).sum()
    }

    /// `Combine`: the aggregate matching the mod type.
    pub fn combine(&self, ty: ModType, cfg: Option<&ModCfg>, names: &[&str]) -> Value {
        match ty {
            ModType::More => Value::Num(self.more(cfg, names)),
            ModType::Flag => Value::Bool(self.flag(cfg, names)),
            ModType::Override => self.override_value(cfg, names),
            ModType::List => Value::list(self.list(cfg, names)),
            ModType::Max => self.max(cfg, names).map_or(Value::Nil, Value::Num),
            _ => Value::Num(self.sum(ty, cfg, names)),
        }
    }
}
