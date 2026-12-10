//! Port of `Modules/CalcBreakdown.lua`: the breakdown table of an actor (or a hand)
//! and the helpers that generate breakdown lines.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use pob_core::lua_format::lua_format;
use pob_core::{ModType, Table, Value};

use crate::model::actor::Actor;
use crate::mod_store::{ModCfg, StoreRef};

pub(crate) mod leech;

pub type BreakdownRef = Rc<RefCell<Breakdown>>;

/// `breakdown`: stat name -> breakdown entry, plus nested breakdowns (`MainHand`,
/// `OffHand`). Entries are Lua-shaped tables: positional lines plus keyed extras
/// (`slots`, `modList`, `radius`, `rowList`, ...).
pub struct Breakdown {
    mod_db: StoreRef,
    actor: Weak<Actor>,
    entries: BTreeMap<String, Value>,
    children: BTreeMap<String, BreakdownRef>,
}

/// A `multiChain` multiplier: a format string and its value; skipped when the value is 1.
pub struct ChainLink {
    pub fmt: String,
    pub args: Vec<Value>,
}

impl ChainLink {
    pub fn new(fmt: impl Into<String>, value: f64) -> Self {
        Self { fmt: fmt.into(), args: vec![Value::Num(value)] }
    }

    pub fn with_args(fmt: impl Into<String>, args: Vec<Value>) -> Self {
        Self { fmt: fmt.into(), args }
    }

    /// `mult[2]`.
    fn value(&self) -> Option<f64> {
        self.args.first().and_then(Value::as_num)
    }
}

/// The `chain` argument of `breakdown.multiChain`.
#[derive(Default)]
pub struct Chain {
    pub label: Option<String>,
    pub base: Option<ChainLink>,
    pub links: Vec<ChainLink>,
    pub total: Option<String>,
    pub no_total: bool,
}

impl Breakdown {
    /// `LoadModule(calcs.breakdownModule)(modDB, output, actor)`. Hand breakdowns have no actor.
    pub fn new_ref(mod_db: StoreRef, actor: Option<&Rc<Actor>>) -> BreakdownRef {
        Rc::new(RefCell::new(Breakdown {
            mod_db,
            actor: actor.map(Rc::downgrade).unwrap_or_default(),
            entries: BTreeMap::new(),
            children: BTreeMap::new(),
        }))
    }

    pub fn get(&self, stat: &str) -> Option<&Value> {
        self.entries.get(stat)
    }

    pub fn get_mut(&mut self, stat: &str) -> Option<&mut Value> {
        self.entries.get_mut(stat)
    }

    /// `breakdown[stat] = value`; assigning `Nil` removes the entry.
    pub fn set(&mut self, stat: impl Into<String>, value: impl Into<Value>) {
        let stat = stat.into();
        let value = value.into();
        if value.is_nil() {
            self.entries.remove(&stat);
        } else {
            self.entries.insert(stat, value);
        }
    }

    /// `breakdown[stat] = lines`.
    pub fn set_lines(&mut self, stat: impl Into<String>, lines: Vec<String>) {
        self.set(stat, Value::list(lines));
    }

    /// `breakdown[stat] = breakdown[stat] or { }`.
    pub fn entry(&mut self, stat: &str) -> &mut Table {
        let value = self.entries.entry(stat.to_string()).or_insert_with(|| Value::table(Table::new()));
        if !matches!(value, Value::Table(_)) {
            *value = Value::table(Table::new());
        }
        value.as_table_mut().expect("table entry")
    }

    pub fn child(&self, key: &str) -> Option<BreakdownRef> {
        self.children.get(key).cloned()
    }

    pub fn set_child(&mut self, key: impl Into<String>, child: BreakdownRef) {
        self.children.insert(key.into(), child);
    }

    pub fn entries(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.entries.iter()
    }

    /// The sub-breakdowns (`breakdown.MainHand`, `breakdown.OffHand`, ...).
    pub fn children(&self) -> impl Iterator<Item = (&String, &BreakdownRef)> {
        self.children.iter()
    }

    /// `breakdown.simple(extraBase, cfg, total, ...)`.
    pub fn simple(&self, extra_base: Option<f64>, cfg: Option<&ModCfg>, total: f64, names: &[&str]) -> Option<Vec<String>> {
        let extra_base = extra_base.unwrap_or(0.0);
        let base = self.mod_db.sum(ModType::Base, cfg, &names[..1.min(names.len())]);
        if base + extra_base == 0.0 {
            return None;
        }
        let inc = self.mod_db.sum(ModType::Inc, cfg, names);
        let more = self.mod_db.more(cfg, names);
        if inc == 0.0 && more == 1.0 && !(base != 0.0 && extra_base != 0.0) {
            return None;
        }
        let mut out = Vec::new();
        if base != 0.0 && extra_base != 0.0 {
            out.push(fmt("(%g + %g) ^8(base)", &[extra_base.into(), base.into()]));
        } else {
            out.push(fmt("%g ^8(base)", &[(base + extra_base).into()]));
        }
        if inc != 0.0 {
            out.push(fmt("x %.2f ^8(increased/reduced)", &[(1.0 + inc / 100.0).into()]));
        }
        if more != 1.0 {
            out.push(fmt("x %.2f ^8(more/less)", &[more.into()]));
        }
        out.push(fmt("= %g", &[total.into()]));
        Some(out)
    }

    /// `breakdown.slot(source, sourceName, cfg, base, total, ...)`: appends to
    /// `breakdown[names[1]].slots`. `item` is stored as the item's name.
    pub fn slot(&mut self, source: &str, source_name: Option<&str>, cfg: Option<&ModCfg>, base: f64, total: Option<f64>, names: &[&str]) {
        let inc = self.mod_db.sum(ModType::Inc, cfg, names);
        let more = self.mod_db.more(cfg, names);
        let mut row = Table::new();
        row.set("base", base);
        if inc != 0.0 {
            row.set("inc", fmt(" x %.2f", &[(1.0 + inc / 100.0).into()]));
        }
        if more != 1.0 {
            row.set("more", fmt(" x %.2f", &[more.into()]));
        }
        row.set("total", fmt("%.2f", &[total.unwrap_or(base * (1.0 + inc / 100.0) * more).into()]));
        row.set("source", source);
        if let Some(name) = source_name {
            row.set("sourceName", name);
        } else if let Some(item) = self.actor.upgrade().and_then(|a| a.item(source)) {
            row.set("item", item.name.clone());
        }
        let Some(first) = names.first() else { return };
        let entry = self.entry(first);
        let slots = entry.map.entry("slots".to_string()).or_insert_with(|| Value::table(Table::new()));
        if let Some(slots) = slots.as_table_mut() {
            slots.push(row);
        }
    }
}

/// `breakdown.multiChain(out, chain)`: returns the number of multipliers shown.
pub fn multi_chain(out: &mut Vec<String>, chain: &Chain) -> usize {
    let base = chain.base.as_ref().and_then(ChainLink::value);
    let mut multiplier = 1.0;
    let mut lines = 0;
    if let Some(label) = &chain.label {
        out.push(label.clone());
    }
    if let Some(base_link) = chain.base.as_ref().filter(|_| base.is_some()) {
        out.push(fmt(&base_link.fmt, &base_link.args));
    }
    if base != Some(0.0) {
        for link in &chain.links {
            let Some(value) = link.value().filter(|v| *v != 1.0) else { continue };
            multiplier *= value;
            out.push(format!("x {}", fmt(&link.fmt, &link.args)));
            lines += 1;
        }
    }
    if let Some(total) = &chain.total {
        out.push(total.clone());
    } else if !chain.no_total && (lines > 0 && base.is_some()) || (lines > 1 && base.is_none()) {
        out.push(fmt("= %.2f", &[(multiplier * base.unwrap_or(1.0)).into()]));
    }
    lines
}

/// `breakdown.mod(modList, cfg, ...)`.
pub fn mod_breakdown(mod_list: &StoreRef, cfg: Option<&ModCfg>, names: &[&str]) -> Option<Vec<String>> {
    let inc = mod_list.sum(ModType::Inc, cfg, names);
    let more = mod_list.more(cfg, names);
    if inc == 0.0 || more == 1.0 {
        return None;
    }
    Some(vec![
        fmt("%.2f ^8(increased/reduced)", &[(1.0 + inc / 100.0).into()]),
        fmt("x %.2f ^8(more/less)", &[more.into()]),
        fmt("= %.2f", &[((1.0 + inc / 100.0) * more).into()]),
    ])
}

/// `breakdown.area(...)`. The radius is returned alongside the lines (`out.radius`).
#[allow(clippy::too_many_arguments)]
pub fn area(
    base: f64,
    area_mod: f64,
    total: f64,
    breakpoints: Option<(f64, f64, f64, f64)>,
    label: Option<&str>,
    radius_mod: Option<f64>,
) -> (Vec<String>, f64) {
    let mut out = Vec::new();
    if let Some(label) = label {
        out.push(label.to_string());
    }
    if base != total {
        out.push(fmt("%.1fm ^8(base radius)", &[(base / 10.0).into()]));
        out.push(fmt(
            "x %.2f ^8(square root of area of effect modifier)",
            &[((100.0 * area_mod.sqrt()).floor() / 100.0).into()],
        ));
        if let Some(radius_mod) = radius_mod.filter(|r| *r != 1.0) {
            out.push(fmt("x %.2f ^8(final radius modifier)", &[radius_mod.into()]));
        }
        out.push(fmt("= %.1fm", &[(total / 10.0).into()]));
    }
    if let Some((inc, more, red, less)) = breakpoints {
        out.push(fmt(
            "^8Next 0.1m breakpoint: %d%% increased AoE / a %d%% more AoE multiplier",
            &[inc.into(), more.into()],
        ));
        out.push(fmt(
            "^8Previous 0.1m breakpoint: %d%% reduced AoE / a %d%% less AoE multiplier",
            &[red.into(), less.into()],
        ));
    }
    (out, total)
}

/// Optional arguments of `breakdown.effMult` after `sourceRes`.
#[derive(Clone, Copy, Default)]
pub struct EffMultExtra {
    pub invert_chance: Option<f64>,
    pub min_pen: Option<f64>,
    pub effective_resist: Option<f64>,
    pub normal_hit_resist: Option<f64>,
    pub inverted_hit_resist: Option<f64>,
}

/// `breakdown.effMult(...)`.
#[allow(clippy::too_many_arguments)]
pub fn eff_mult(
    damage_type: &str,
    resist: f64,
    pen: f64,
    taken: f64,
    mult: f64,
    taken_more: f64,
    source_res: Option<&str>,
    use_res: bool,
    extra: EffMultExtra,
) -> Vec<String> {
    let mut out = Vec::new();
    let resist_form = if damage_type == "Physical" { "physical damage reduction" } else { "resistance" };
    let min_pen = extra.min_pen.unwrap_or(0.0);
    let calc_pen_resist = |resist: f64| if resist > min_pen { (resist - pen).max(min_pen) } else { resist };
    let effective_resist = extra.effective_resist.unwrap_or_else(|| calc_pen_resist(resist));

    if let Some(source_res) = source_res.filter(|s| *s != damage_type) {
        out.push(fmt("Enemy %s: %d%% ^8(%s)", &[resist_form.into(), resist.into(), source_res.into()]));
    } else if resist != 0.0 {
        out.push(fmt("Enemy %s: %d%%", &[resist_form.into(), resist.into()]));
    }
    let invert_chance = extra.invert_chance.filter(|c| *c != 0.0);
    if let (Some(invert_chance), true) = (invert_chance, use_res) {
        let normal = extra.normal_hit_resist.unwrap_or_else(|| calc_pen_resist(resist));
        let inverted = extra.inverted_hit_resist.unwrap_or_else(|| calc_pen_resist(-resist));
        out.push("Effective resistance:".into());
        out.push(fmt("%g%% ^8(non-inverted hit after penetration)", &[normal.into()]));
        out.push(fmt("%g%% ^8(inverted hit after penetration)", &[inverted.into()]));
        out.push(fmt(
            "= %g%% ^8(weighted average from %.0f%% inversion chance)",
            &[effective_resist.into(), (invert_chance * 100.0).into()],
        ));
    } else if pen != 0.0 || !use_res {
        out.push("Effective resistance:".into());
        out.push(fmt("%d%% ^8(resistance)", &[resist.into()]));
        if pen < 0.0 {
            out.push(fmt("+ %d%% ^8(penetration)", &[(-pen).into()]));
        } else if pen > 0.0 {
            out.push(fmt("- %d%% ^8(penetration)", &[pen.into()]));
        }
        if !use_res {
            out.push(fmt("x %d%% ^8(resistance ignored)", &[0.0.into()]));
            out.push(fmt("= %d%%", &[0.0.into()]));
        } else if resist <= min_pen {
            out.push(fmt("= %d%% ^8(negative resistance unaffected by penetration)", &[resist.into()]));
        } else if resist - pen < min_pen {
            out.push(fmt(
                "= %d%% ^8(penetration cannot bring resistances below %d%%)",
                &[(resist - pen).max(min_pen).into(), min_pen.into()],
            ));
        } else {
            out.push(fmt("= %d%%", &[(resist - pen).into()]));
        }
    }
    if use_res {
        multi_chain(
            &mut out,
            &Chain {
                label: Some("Effective DPS modifier:".into()),
                links: vec![
                    ChainLink::with_args("%.2f ^8(%s)", vec![(1.0 - effective_resist / 100.0).into(), resist_form.into()]),
                    ChainLink::new("%.2f ^8(increased/reduced damage taken)", 1.0 + taken / 100.0),
                    ChainLink::new("%.2f ^8(more/less damage taken)", taken_more),
                ],
                total: Some(fmt("= %.3f", &[mult.into()])),
                ..Default::default()
            },
        );
    } else {
        out.push("Effective DPS modifier:".into());
        out.push(fmt("= %.3f ^8(increased/reduced damage taken)", &[mult.into()]));
    }
    out
}

/// `breakdown.dot(out, baseVal, inc, more, mult, rate, aura, effMult, total)`.
#[allow(clippy::too_many_arguments)]
pub fn dot(out: &mut Vec<String>, base_val: f64, inc: f64, more: f64, mult: Option<f64>, rate: f64, aura: f64, eff_mult: f64, total: f64) {
    multi_chain(
        out,
        &Chain {
            base: Some(ChainLink::new("%.1f ^8(base damage per second)", base_val)),
            links: vec![
                ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc / 100.0),
                ChainLink::new("%.2f ^8(more/less)", more),
                ChainLink::new("%.2f ^8(multiplier)", 1.0 + mult.unwrap_or(0.0) / 100.0),
                ChainLink::new("%.2f ^8(rate modifier)", rate),
                ChainLink::new("%.3f ^8(aura effect modifier)", aura),
                ChainLink::new("%.3f ^8(effective DPS modifier)", eff_mult),
            ],
            total: Some(fmt("= %.1f ^8per second", &[total.into()])),
            ..Default::default()
        },
    );
}

/// `breakdown.critDot(dotMulti, critMulti, dotChance, critChance)`.
pub fn crit_dot(dot_multi: f64, crit_multi: f64, dot_chance: f64, crit_chance: f64) -> Vec<String> {
    let combined = dot_multi * dot_chance + crit_multi * crit_chance;
    let mut out = Vec::new();
    if dot_chance > 0.0 {
        out.push("Contribution from Non-crits:".into());
        out.push(fmt("%.2f ^8(dot multiplier for non-crits)", &[dot_multi.into()]));
        out.push(fmt("x %.4f ^8(portion of instances created by non-crits)", &[dot_chance.into()]));
        out.push(fmt("= %.2f", &[(dot_multi * dot_chance).into()]));
    }
    if crit_chance > 0.0 {
        out.push("Contribution from Crits:".into());
        out.push(fmt("%.2f ^8(dot multiplier for crits)", &[crit_multi.into()]));
        out.push(fmt("x %.4f ^8(portion of instances created by crits)", &[crit_chance.into()]));
        out.push(fmt("= %.2f", &[(crit_multi * crit_chance).into()]));
    }
    if dot_chance > 0.0 && crit_chance > 0.0 && dot_multi != crit_multi {
        out.push("Effective DoT Multiplier:".into());
        out.push(fmt("%.2f + %.2f", &[(dot_multi * dot_chance).into(), (crit_multi * crit_chance).into()]));
        out.push(fmt("= %.2f", &[combined.into()]));
    }
    out
}

/// `string.format` for breakdown lines; the format strings are fixed, so a failure is a bug.
pub fn fmt(format: &str, args: &[Value]) -> String {
    lua_format(format, args).unwrap_or_else(|e| panic!("bad breakdown format {format:?}: {e}"))
}
