//! `BuildModList`: the item's modifiers per slot, with local modifiers applied.

use std::collections::BTreeMap;

use pob_calc::ModStore;
use pob_core::{Mod, ModType, Table, Value};

use super::{BondedState, GrantedSkill, Item, ModLine, Section};
use crate::context::ItemContext;
use crate::lua::{coerce, gsub, match1};
use crate::tools::{apply_range, is_zero_value_line};

const SECTION_ORDER: [Section; 5] = [
    Section::Enchant,
    Section::Rune,
    Section::ClassRequirement,
    Section::Implicit,
    Section::Explicit,
];

/// `calcLocal`: sums (and removes) the mods that are exactly `name`/`ty` with `flags`,
/// no keyword flags, and no tags other than a leading `InSlot`. `MORE` mods combine
/// into a multiplier (50% more = 1.5).
pub fn calc_local(list: &mut Vec<Mod>, name: &str, ty: ModType, flags: u64) -> f64 {
    let mut result = if ty == ModType::More { 1.0 } else { 0.0 };
    list.retain(|m| {
        if !is_local(m, name, ty, flags) {
            return true;
        }
        if ty == ModType::More {
            result *= (100.0 + arith_value(m)) / 100.0;
        } else {
            result += arith_value(m);
        }
        false
    });
    result
}

/// `mod.value` in Lua arithmetic, which coerces numeric strings (parsers pass some
/// pattern captures through unconverted).
fn arith_value(m: &Mod) -> f64 {
    match &m.value {
        Value::Str(s) => coerce(s),
        _ => m.num(),
    }
}

/// `calcLocal` for `FLAG` mods.
pub(crate) fn calc_local_flag(list: &mut Vec<Mod>, name: &str, flags: u64) -> bool {
    let mut result = false;
    list.retain(|m| {
        if !is_local(m, name, ModType::Flag, flags) {
            return true;
        }
        result = result || m.value.truthy();
        false
    });
    result
}

fn is_local(m: &Mod, name: &str, ty: ModType, flags: u64) -> bool {
    m.name == name
        && m.ty == ty
        && m.flags == flags
        && m.keyword_flags == 0
        && m.tags
            .first()
            .is_none_or(|t| t.ty == pob_core::TagType::InSlot)
}

/// `ModList:List(nil, name)` over a plain mod list.
pub(crate) fn list_values(mods: &[Mod], name: &str) -> Vec<Value> {
    store_of(mods).list(None, &[name])
}

/// `ModList:Flag(nil, name)` over a plain mod list.
pub(crate) fn has_flag(mods: &[Mod], name: &str) -> bool {
    store_of(mods).flag(None, &[name])
}

fn store_of(mods: &[Mod]) -> pob_calc::StoreRef {
    let store = ModStore::new_list(None);
    store.add_mods(mods.iter().cloned());
    store
}

/// `getRangedModList`: the mods of a ranged line at its current roll, or `None` when
/// the line has no range or doesn't fully parse. Zero-value lines give no mods.
pub(crate) fn get_ranged_mod_list(ctx: &ItemContext, mod_line: &ModLine) -> Option<Vec<Mod>> {
    let range = mod_line.range?;
    match1(&mod_line.line, "%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)")?;
    let line = apply_range(
        ctx,
        &gsub(&mod_line.line, "\n", " "),
        range,
        mod_line.value_scalar,
        mod_line.corrupted_range,
    );
    let (list, extra) = ctx.parse_mod(&line);
    if is_zero_value_line(&line) {
        return Some(Vec::new());
    }
    if extra.is_some() { None } else { list }
}

impl Item {
    /// Builds the base mod list and the per-slot lists.
    pub fn build_mod_list(&mut self, ctx: &ItemContext) {
        let Some(base) = self.base else { return };
        if base.weapon.is_some() {
            self.weapon_data = Some(BTreeMap::new());
        } else if base.armour.is_some() {
            self.armour_data.get_or_insert_with(Table::new);
        } else if base.flask.is_some() {
            self.flask_data = Some(Table::new());
            self.buff_mod_list.clear();
        } else if base.charm.is_some() {
            self.charm_data = Some(Table::new());
            self.buff_mod_list.clear();
        } else if self.item_type.as_deref() == Some("Jewel") {
            self.jewel_data = Some(Table::new());
        }
        self.range_line_list.clear();
        self.mod_source = format!("Item:{}:{}", self.id.unwrap_or(-1), self.name);
        for index in 0..self.buff_mod_lines.len() {
            let line = &self.buff_mod_lines[index];
            if line.extra.is_some() || !self.check_mod_line_variant(line) {
                continue;
            }
            for m in self.buff_mod_lines[index].mod_list.iter_mut() {
                m.source = Some(self.mod_source.clone());
            }
            let mods = self.buff_mod_lines[index].mod_list.clone();
            self.buff_mod_list.extend(mods);
        }

        let mut base_list = Vec::new();
        self.socketed_augment_type_override = None;
        self.socketed_soul_core_types.clear();
        for section in SECTION_ORDER {
            for index in 0..self.section(section).len() {
                self.process_mod_line(ctx, section, index, &mut base_list);
            }
        }
        self.socketed_idols_use_bonded_modifiers =
            calc_local_flag(&mut base_list, "SocketedIdolsUseBondedModifiers", 0);
        self.socketed_soul_core_effect_modifier =
            calc_local(&mut base_list, "SocketedSoulCoreEffect", ModType::Inc, 0) / 100.0;
        self.socketed_rune_effect_modifier =
            calc_local(&mut base_list, "SocketedRuneEffect", ModType::Inc, 0) / 100.0;
        self.socketed_augment_item_effect_modifier =
            calc_local(&mut base_list, "SocketedAugmentItemEffect", ModType::Inc, 0) / 100.0;
        if !self.rune_mod_lines.is_empty() {
            self.apply_socketed_rune_display_scalars();
        }
        self.scale_socketed_augments(&mut base_list);
        let skill_variants: BTreeMap<String, Value> = list_values(&base_list, "ExtraSkillVariant")
            .into_iter()
            .filter_map(|variant| Some((variant.get("skillId").as_str()?.to_string(), variant.get("variantId").clone())))
            .collect();
        self.granted_skills = list_values(&base_list, "ExtraSkill")
            .into_iter()
            .filter(|skill| skill.get("name").as_str() != Some("Unknown"))
            .map(|skill| GrantedSkill {
                skill_id: skill
                    .get("skillId")
                    .as_str()
                    .and_then(|id| skill_variants.get(id))
                    .filter(|id| id.truthy())
                    .unwrap_or_else(|| skill.get("skillId"))
                    .clone(),
                level: skill.get("level").clone(),
                no_supports: skill.get("noSupports").clone(),
                no_reservation: base.granted_skills_have_no_reservation.then_some(true),
                source: self.mod_source.clone(),
                triggered: skill.get("triggered").clone(),
                trigger_chance: skill.get("triggerChance").clone(),
            })
            .collect();
        // Sekhema's Resolve
        if has_flag(&base_list, "JewelSocketRestriction") {
            let mut bases = BTreeMap::new();
            for jewel in ["Diamond", "Sapphire", "Emerald", "Ruby"] {
                bases.insert(
                    jewel.to_string(),
                    calc_local_flag(&mut base_list, &format!("CanSocketJewelBase{jewel}"), 0),
                );
            }
            self.can_socket_jewel_base = Some(bases);
        }
        // These uniques have no energy shield or base intelligence requirement.
        if matches!(
            self.name.as_str(),
            "Tabula Rasa, Simple Robe"
                | "Skin of the Loyal, Simple Robe"
                | "Skin of the Lords, Simple Robe"
                | "The Apostate, Cabalist Regalia"
        ) {
            base_list.push(energy_shield_override());
            self.requirements.int = 0.0;
        }
        if self.name == "Geofri's Sanctuary, Revered Vestments" {
            base_list.push(energy_shield_override());
        }
        self.apply_attribute_requirements(&mut base_list);
        if self.item_socket_count > 0 {
            self.sockets = (1..=self.item_socket_count).collect();
        }
        self.socketed_jewel_effect_modifier =
            1.0 + calc_local(&mut base_list, "SocketedJewelEffect", ModType::Inc, 0) / 100.0;
        self.build_mod_lists_for_slots(ctx, &mut base_list);
        self.base_mod_list = base_list;
        self.active_bonded_state = None;
    }

    fn process_mod_line(
        &mut self,
        ctx: &ItemContext,
        section: Section,
        index: usize,
        base_list: &mut Vec<Mod>,
    ) {
        self.section_mut(section)[index].bonded_mod_list = None;
        let line = &self.section(section)[index];
        if line.disabled {
            return;
        }
        let variant_count = self.get_mod_line_variant_count(line);
        if variant_count == 0 {
            return;
        }
        if line.line.contains("Requires Class") {
            self.class_restriction = match1(
                &gsub(&line.line, "{variant:([%d,]+)}", ""),
                "Requires Class (.+)",
            );
        }
        let line = &self.section(section)[index];
        if let Some(over) = line.socketed_augment_type_override.clone() {
            self.socketed_augment_type_override = Some(over);
        } else if let Some(soul_core) = line.socketed_soul_core_type.clone() {
            self.socketed_soul_core_types.insert(soul_core);
        }
        let line = &self.section(section)[index];
        if line.extra.is_some() {
            return;
        }
        let ranged = get_ranged_mod_list(ctx, line);
        let source = self.mod_source.clone();
        let line = &mut self.section_mut(section)[index];
        if let Some(ranged) = ranged {
            line.mod_list = ranged;
            self.range_line_list.push((section, index));
        }
        let line = &mut self.section_mut(section)[index];
        let mut target = Vec::new();
        for m in line.mod_list.iter_mut() {
            m.set_source(&source);
            for _ in 0..variant_count {
                target.push(m.clone());
            }
        }
        let has_tags = !line.mod_tags.is_empty();
        if line.bonded {
            line.bonded_mod_list = Some(target);
        } else {
            base_list.extend(target);
        }
        if has_tags {
            self.has_mod_tags = true;
        }
    }

    /// Adds the extra value socket effect modifiers give to rune lines.
    fn scale_socketed_augments(&mut self, base_list: &mut Vec<Mod>) {
        let item_effect = self.socketed_augment_item_effect_modifier;
        for index in 0..self.rune_mod_lines.len() {
            let line = &self.rune_mod_lines[index];
            let effect = item_effect
                + match line.augment_type.as_deref() {
                    Some("SoulCore") => self.socketed_soul_core_effect_modifier,
                    Some("Rune") => self.socketed_rune_effect_modifier,
                    _ => 0.0,
                };
            if effect == 0.0
                || !self.check_mod_line_variant(line)
                || line.extra.is_some()
                || line.socketed_rune_effect_already_applied
            {
                continue;
            }
            let store = ModStore::new_list(None);
            for m in &line.mod_list {
                store.scale_add_mod(&std::rc::Rc::new(m.clone()), effect, false);
            }
            let scaled: Vec<Mod> = store.mods().iter().map(|m| (**m).clone()).collect();
            // A bonded line without its own list (disabled or unparsed) scales into the
            // base list, as Lua's `bonded and bondedModList or baseList` does.
            let line = &mut self.rune_mod_lines[index];
            match line.bonded_mod_list.as_mut().filter(|_| line.bonded) {
                Some(bonded) => bonded.extend(scaled),
                None => base_list.extend(scaled),
            }
        }
    }

    fn apply_attribute_requirements(&mut self, base_list: &mut Vec<Mod>) {
        let req = &mut self.requirements;
        if calc_local_flag(base_list, "NoAttributeRequirements", 0) {
            req.str_mod = Some(0.0);
            req.dex_mod = Some(0.0);
            req.int_mod = Some(0.0);
            return;
        }
        let (s, d, i) = (req.str, req.dex, req.int);
        if calc_local_flag(base_list, "AttributeRequirementsConverted", 0) {
            let str_conv = calc_local(
                base_list,
                "AttributeRequirementsConvertedToStrength",
                ModType::Base,
                0,
            ) / 100.0;
            let dex_conv = calc_local(
                base_list,
                "AttributeRequirementsConvertedToDexterity",
                ModType::Base,
                0,
            ) / 100.0;
            let int_conv = calc_local(
                base_list,
                "AttributeRequirementsConvertedToIntelligence",
                ModType::Base,
                0,
            ) / 100.0;
            let int_base = int_conv * (s + d)
                + (i + calc_local(base_list, "IntRequirement", ModType::Base, 0))
                - i * (str_conv + dex_conv);
            req.int_base = Some(int_base);
            req.int_mod = Some(
                (int_base
                    * (1.0 + calc_local(base_list, "IntRequirement", ModType::Inc, 0) / 100.0))
                    .floor(),
            );
            let dex_base = dex_conv * (s + i)
                + (d + calc_local(base_list, "DexRequirement", ModType::Base, 0))
                - d * (str_conv + int_conv);
            req.dex_base = Some(dex_base);
            req.dex_mod = Some(
                (dex_base
                    * (1.0 + calc_local(base_list, "DexRequirement", ModType::Inc, 0) / 100.0))
                    .floor(),
            );
            let str_base = str_conv * (i + d)
                + (s + calc_local(base_list, "StrRequirement", ModType::Base, 0))
                - s * (dex_conv + int_conv);
            req.str_base = Some(str_base);
            req.str_mod = Some(
                (str_base
                    * (1.0 + calc_local(base_list, "StrRequirement", ModType::Inc, 0) / 100.0))
                    .floor(),
            );
            return;
        }
        let mut modded = |value: f64, name: &str| {
            let base = value + calc_local(base_list, name, ModType::Base, 0);
            (base * (1.0 + calc_local(base_list, name, ModType::Inc, 0) / 100.0)).floor()
        };
        req.str_mod = Some(modded(s, "StrRequirement"));
        req.dex_mod = Some(modded(d, "DexRequirement"));
        req.int_mod = Some(modded(i, "IntRequirement"));
    }

    pub(crate) fn build_mod_lists_for_slots(
        &mut self,
        ctx: &ItemContext,
        base_list: &mut Vec<Mod>,
    ) {
        let base = self.base.expect("item base");
        let ring = self.item_type.as_deref() == Some("Ring");
        if base.weapon.is_some()
            || matches!(base.item_type.as_str(), "Wand" | "Sceptre" | "Staff")
            || ring
        {
            let slots = if ring { 3 } else { 2 };
            let mut lists = Vec::new();
            for slot in 1..=slots {
                lists.push(self.build_mod_list_for_slot_num(ctx, base_list, Some(slot)));
            }
            self.slot_mod_list = Some(lists);
        } else {
            self.mod_list = Some(self.build_mod_list_for_slot_num(ctx, base_list, None));
        }
    }

    /// The mods for a slot, including the Bonded mods enabled by the global Rune/Idol
    /// unlock (`can_use_bonded`) or this item's Idol-only unlock.
    pub fn get_active_mod_list_for_slot_num(
        &mut self,
        ctx: &ItemContext,
        slot_num: usize,
        can_use_bonded: bool,
    ) -> &[Mod] {
        let state = if can_use_bonded {
            Some(BondedState::All)
        } else if self.socketed_idols_use_bonded_modifiers {
            Some(BondedState::Idol)
        } else {
            None
        };
        if self.active_bonded_state != state {
            let mut active: Option<Vec<Mod>> = None;
            if let Some(state) = state {
                for line in &self.rune_mod_lines {
                    let usable = line.bonded
                        && (state == BondedState::All
                            || line.augment_type.as_deref() == Some("Idol"));
                    if let Some(bonded) = line
                        .bonded_mod_list
                        .as_ref()
                        .filter(|b| usable && !b.is_empty())
                    {
                        active
                            .get_or_insert_with(Vec::new)
                            .extend(bonded.iter().cloned());
                    }
                }
            }
            match active {
                Some(mut list) => {
                    list.extend(self.base_mod_list.iter().cloned());
                    self.build_mod_lists_for_slots(ctx, &mut list);
                }
                None => {
                    let mut list = std::mem::take(&mut self.base_mod_list);
                    self.build_mod_lists_for_slots(ctx, &mut list);
                    self.base_mod_list = list;
                }
            }
            self.active_bonded_state = state;
        }
        match (&self.mod_list, &self.slot_mod_list) {
            (Some(list), _) => list,
            (None, Some(slots)) => slots
                .get(slot_num.wrapping_sub(1))
                .map_or(&[], Vec::as_slice),
            _ => &[],
        }
    }
}

fn energy_shield_override() -> Mod {
    Mod::new(
        "ArmourData",
        ModType::List,
        Table::new().with("key", "EnergyShield").with("value", 0.0),
    )
}
