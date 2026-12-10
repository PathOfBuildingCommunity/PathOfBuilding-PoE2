//! Modifier storage and queries (`Classes/ModStore.lua`, `ModDB.lua`, `ModList.lua`).
//!
//! A store is either a database (mods bucketed by name, `ModDB`) or a flat list
//! (`ModList`). The two differ in a few query details that are kept for parity: only
//! databases share global limits across a query, honour `ignoreSourceInCheckConditions`
//! and accept an exact source match in `Sum`.

mod cfg;
mod env;
mod eval;
mod query;

use std::cell::{Ref, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use pob_core::common::{round_symmetric, round_to};
use pob_core::{Mod, ModType, Value};

pub use cfg::{ModCfg, SkillCond, SkillTypes, skill_types};
pub use env::{ActorEnv, ItemView, get_actor};

pub type StoreRef = Rc<ModStore>;
pub type ModRef = Rc<Mod>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreKind {
    Db,
    List,
}

enum Storage {
    Db(HashMap<String, Vec<ModRef>>),
    List(Vec<ModRef>),
}

pub struct ModStore {
    storage: RefCell<Storage>,
    parent: RefCell<Option<StoreRef>>,
    pub conditions: RefCell<HashMap<String, bool>>,
    pub multipliers: RefCell<HashMap<String, f64>>,
    actor: RefCell<Option<Weak<dyn ActorEnv>>>,
    /// Mods produced by `ConvertMod`, which can't be converted again.
    converted: RefCell<HashSet<*const Mod>>,
}

/// A `Tabulate` result row.
#[derive(Clone, Debug)]
pub struct Tabulated {
    pub value: Value,
    pub m: ModRef,
}

impl ModStore {
    pub fn new_db(parent: Option<StoreRef>) -> StoreRef {
        Rc::new(Self::with_storage(Storage::Db(HashMap::new()), parent))
    }

    pub fn new_list(parent: Option<StoreRef>) -> StoreRef {
        Rc::new(Self::with_storage(Storage::List(Vec::new()), parent))
    }

    fn with_storage(storage: Storage, parent: Option<StoreRef>) -> Self {
        let actor = parent.as_ref().and_then(|p| p.actor.borrow().clone());
        Self {
            storage: RefCell::new(storage),
            parent: RefCell::new(parent),
            conditions: RefCell::new(HashMap::new()),
            multipliers: RefCell::new(HashMap::new()),
            actor: RefCell::new(actor),
            converted: RefCell::new(HashSet::new()),
        }
    }

    pub fn kind(&self) -> StoreKind {
        match &*self.storage.borrow() {
            Storage::Db(_) => StoreKind::Db,
            Storage::List(_) => StoreKind::List,
        }
    }

    pub fn parent(&self) -> Option<StoreRef> {
        self.parent.borrow().clone()
    }

    /// `store.parent = parent`.
    pub fn set_parent(&self, parent: Option<StoreRef>) {
        *self.parent.borrow_mut() = parent;
    }

    pub fn set_actor(&self, actor: Weak<dyn ActorEnv>) {
        *self.actor.borrow_mut() = Some(actor);
    }

    pub fn actor(&self) -> Option<Rc<dyn ActorEnv>> {
        self.actor.borrow().as_ref().and_then(Weak::upgrade)
    }

    pub fn condition(&self, var: &str) -> bool {
        self.conditions.borrow().get(var).copied().unwrap_or(false)
    }

    pub fn set_condition(&self, var: impl Into<String>, value: bool) {
        self.conditions.borrow_mut().insert(var.into(), value);
    }

    pub fn multiplier(&self, var: &str) -> f64 {
        self.multipliers.borrow().get(var).copied().unwrap_or(0.0)
    }

    pub fn set_multiplier(&self, var: impl Into<String>, value: f64) {
        self.multipliers.borrow_mut().insert(var.into(), value);
    }

    /// All mods in insertion order (per name for databases, with names sorted).
    pub fn mods(&self) -> Vec<ModRef> {
        match &*self.storage.borrow() {
            Storage::List(list) => list.clone(),
            Storage::Db(map) => {
                let mut names: Vec<&String> = map.keys().collect();
                names.sort();
                names.into_iter().flat_map(|n| map[n].iter().cloned()).collect()
            }
        }
    }

    /// The mods stored under one name (databases) or with that name (lists).
    pub fn mods_named(&self, name: &str) -> Vec<ModRef> {
        match &*self.storage.borrow() {
            Storage::Db(map) => map.get(name).cloned().unwrap_or_default(),
            Storage::List(list) => list.iter().filter(|m| m.name == name).cloned().collect(),
        }
    }

    pub fn len(&self) -> usize {
        match &*self.storage.borrow() {
            Storage::Db(map) => map.values().map(Vec::len).sum(),
            Storage::List(list) => list.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `wipeTable(store.mods)` / `wipeTable(list)`: removes every mod.
    pub fn clear(&self) {
        match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => map.clear(),
            Storage::List(list) => list.clear(),
        }
    }

    /// Keeps the mods for which `keep` returns true, in order.
    pub fn retain(&self, mut keep: impl FnMut(&ModRef) -> bool) {
        match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => map.values_mut().for_each(|mods| mods.retain(&mut keep)),
            Storage::List(list) => list.retain(keep),
        }
    }

    /// Removes and returns a list's mods from index `at` on (`t_remove` from the end).
    /// Databases have no sequence part in the Lua, so nothing is removed from them.
    pub fn split_off(&self, at: usize) -> Vec<ModRef> {
        match &mut *self.storage.borrow_mut() {
            Storage::List(list) => list.split_off(at.min(list.len())),
            Storage::Db(_) => Vec::new(),
        }
    }

    pub fn add_mod(&self, m: impl Into<ModRef>) {
        let m = m.into();
        match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => map.entry(m.name.clone()).or_default().push(m),
            Storage::List(list) => list.push(m),
        }
    }

    pub fn add_list<'a>(&self, mods: impl IntoIterator<Item = &'a ModRef>) {
        for m in mods {
            self.add_mod(m.clone());
        }
    }

    pub fn add_mods(&self, mods: impl IntoIterator<Item = Mod>) {
        for m in mods {
            self.add_mod(Rc::new(m));
        }
    }

    /// `AddDB`: appends every mod of another store, sharing the mod objects.
    pub fn add_db(&self, other: &ModStore) {
        let mods = match &*other.storage.borrow() {
            Storage::Db(map) => map.values().flatten().cloned().collect::<Vec<_>>(),
            Storage::List(list) => list.clone(),
        };
        for m in mods {
            self.add_mod(m);
        }
    }

    /// `CopyList`.
    pub fn copy_list(&self, mods: &[ModRef]) {
        for m in mods {
            self.add_mod(Rc::new((**m).clone()));
        }
    }

    /// `ReplaceMod`: replaces the first mod with the same name, type, flags and source,
    /// searching parents too; adds the mod if none matches.
    pub fn replace_mod(&self, m: Mod) {
        let m = Rc::new(m);
        if !self.replace_mod_internal(&m) {
            self.add_mod(m);
        }
    }

    fn replace_mod_internal(&self, m: &ModRef) -> bool {
        let same = |cur: &ModRef| {
            m.name == cur.name && m.ty == cur.ty && m.flags == cur.flags && m.keyword_flags == cur.keyword_flags && m.source == cur.source
        };
        let replaced = match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => {
                let list = map.entry(m.name.clone()).or_default();
                list.iter().position(same).map(|i| list[i] = m.clone()).is_some()
            }
            Storage::List(list) => list.iter().position(same).map(|i| list[i] = m.clone()).is_some(),
        };
        if replaced {
            return true;
        }
        self.parent().as_ref().is_some_and(|p| p.replace_mod_internal(m))
    }

    /// Replaces the mod `old` (by identity) with `new`, searching parents too. Stands in
    /// for the Lua's in-place edits of a mod table returned by `Tabulate`.
    pub fn replace_mod_ref(&self, old: &ModRef, new: Mod) -> bool {
        let new = Rc::new(new);
        let replaced = match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => map
                .get_mut(&old.name)
                .and_then(|list| list.iter().position(|m| Rc::ptr_eq(m, old)).map(|i| list[i] = new.clone()))
                .is_some(),
            Storage::List(list) => list.iter().position(|m| Rc::ptr_eq(m, old)).map(|i| list[i] = new.clone()).is_some(),
        };
        replaced || self.parent().as_ref().is_some_and(|p| p.replace_mod_ref(old, (*new).clone()))
    }

    /// `ConvertMod`: renames a matching mod named `old_name`, or adds the new mod.
    pub fn convert_mod(&self, old_name: &str, m: Mod) {
        let m = Rc::new(m);
        if !self.convert_mod_internal(old_name, &m) {
            self.add_mod(m);
        }
    }

    fn convert_mod_internal(&self, old_name: &str, m: &ModRef) -> bool {
        let same = |cur: &ModRef| {
            old_name == cur.name && m.ty == cur.ty && m.flags == cur.flags && m.keyword_flags == cur.keyword_flags && m.source == cur.source
        };
        let already = self.converted.borrow().clone();
        let converted = match &mut *self.storage.borrow_mut() {
            Storage::Db(map) => match map.get_mut(old_name) {
                None => false,
                Some(old) => match old.iter().position(|cur| same(cur) && !already.contains(&Rc::as_ptr(cur))) {
                    None => false,
                    Some(i) => {
                        old.remove(i);
                        self.converted.borrow_mut().insert(Rc::as_ptr(m));
                        map.entry(m.name.clone()).or_default().push(m.clone());
                        true
                    }
                },
            },
            Storage::List(list) => list.iter().position(same).map(|i| list[i] = m.clone()).is_some(),
        };
        if converted {
            return true;
        }
        self.parent().as_ref().is_some_and(|p| p.convert_mod_internal(old_name, m))
    }

    /// `ModList:MergeMod`: adds the value onto an existing additive mod with identical
    /// parameters, otherwise appends (unless `skip_non_additive`).
    pub fn merge_mod(&self, m: Mod, skip_non_additive: bool) {
        if matches!(m.ty, ModType::Base | ModType::Inc | ModType::More) {
            let mut storage = self.storage.borrow_mut();
            let list: &mut Vec<ModRef> = match &mut *storage {
                Storage::List(list) => list,
                Storage::Db(map) => map.entry(m.name.clone()).or_default(),
            };
            if let Some(i) = list.iter().position(|cur| pob_core::modifier::compare_mod_params(cur, &m)) {
                let mut merged = (*list[i]).clone();
                merged.value = Value::Num(merged.value.num_or(0.0) + m.value.num_or(0.0));
                list[i] = Rc::new(merged);
                return;
            }
        }
        if !skip_non_additive {
            self.add_mod(m);
        }
    }

    /// `ScaleAddMod`. `round_to_nearest` is for effects the game rounds rather than truncates.
    pub fn scale_add_mod(&self, m: &ModRef, scale: f64, round_to_nearest: bool) {
        let unscalable = m.tags.iter().any(|t| t.get("unscalable").truthy());
        if scale == 1.0 || unscalable {
            self.add_mod(m.clone());
            return;
        }
        let mut scaled = (**m).clone();
        scale_mod_value(&mut scaled, scale, round_to_nearest);
        self.add_mod(Rc::new(scaled));
    }

    pub fn scale_add_list(&self, mods: &[ModRef], scale: f64, round_to_nearest: bool) {
        for m in mods {
            if scale == 1.0 {
                self.add_mod(m.clone());
            } else {
                self.scale_add_mod(m, scale, round_to_nearest);
            }
        }
    }

    pub fn storage_db(&self) -> Option<Ref<'_, HashMap<String, Vec<ModRef>>>> {
        Ref::filter_map(self.storage.borrow(), |s| match s {
            Storage::Db(map) => Some(map),
            Storage::List(_) => None,
        })
        .ok()
    }
}

fn scale_mod_value(scaled: &mut Mod, scale: f64, round_to_nearest: bool) {
    if let Value::Table(t) = &mut scaled.value {
        if let Some(Value::Mod(inner)) = t.map.get_mut("mod") {
            scale_number(inner, scale, round_to_nearest);
            return;
        }
        if let Some(key) = t.get("keyOfScaledMod").and_then(|v| v.as_str()).map(str::to_string) {
            let is_level = t.get("key").and_then(Value::as_str) == Some("level");
            let v = t.get(&key).and_then(Value::as_num).unwrap_or(0.0) * scale;
            t.set(key, if is_level { v.floor() } else { round_to(v, 2) });
        }
        return;
    }
    scale_number(scaled, scale, round_to_nearest);
}

fn scale_number(m: &mut Mod, scale: f64, round_to_nearest: bool) {
    let Value::Num(v) = m.value else { return };
    let data = pob_data::global();
    let precision = data
        .high_precision(&m.name, m.ty.as_str())
        .or_else(|| (v.floor() != v).then(|| data.default_high_precision()));
    m.value = Value::Num(match precision {
        Some(p) => {
            let power = 10f64.powf(p);
            (v * scale * power).floor() / power
        }
        None if round_to_nearest => round_symmetric(v * scale),
        None => round_to(v * scale, 2).trunc(),
    });
}
