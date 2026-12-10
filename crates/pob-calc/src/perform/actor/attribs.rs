//! Attributes, weapon/shapeshift/exposure conditions and buff radii
//! (`doActorAttribsConditions` and its helpers).

use pob_core::common::round;
use pob_core::{ModType, SkillType, Table, Value, tag};

use super::src_mod;
use crate::breakdown::{BreakdownRef, area, fmt};
use crate::calc_tools::val;
use crate::model::{ActorRef, Env, OutputRef, TableExt, TableRef};
use crate::mod_store::{ModStore, StoreRef};

const ARMOUR_SLOTS: [&str; 4] = ["Helmet", "Body Armour", "Gloves", "Boots"];
const DAMAGE_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

/// `doActorAttribsConditions(env, actor)`: weapon and skill conditions, attributes and
/// their bonuses, and the Presence/Surrounded radii.
pub(crate) fn do_actor_attribs_conditions(env: &Env, actor: &ActorRef) {
    let mod_db = actor.mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();
    let set = |name: &str| mod_db.set_condition(name, true);

    let weapon2 = actor.item("Weapon 2");
    if weapon2.as_ref().is_some_and(|w| w.item_type == "Shield") {
        set("UsingShield");
    } else if weapon2.as_ref().is_some_and(|w| w.item_type == "Focus") {
        set("UsingFocus");
    } else if weapon2.is_none() {
        set("OffHandIsEmpty");
    }
    let wd1 = actor.weapon_data1();
    let wd2 = actor.weapon_data2();
    let type1 = wd1.borrow().opt_str("type").map(str::to_string);
    let type2 = wd2.borrow().opt_str("type").map(str::to_string);
    if type1.as_deref() == Some("None") {
        set("Unarmed");
        if weapon2.is_none() && actor.item("Gloves").is_none() {
            set("Unencumbered");
        }
    } else {
        let info = weapon_type_info(type1.as_deref().unwrap_or(""));
        set_weapon_conditions(&mod_db, &wd1, info);
        let is_weapon = |slot: &str| actor.item(slot).is_some_and(|i| i.base.is_some_and(|b| b.weapon.is_some()));
        if is_weapon("Weapon 1") || is_weapon("Weapon 2") {
            set("UsingMartialWeapon");
        }
        add_weapon_base_stats(actor);
    }
    for slot in ARMOUR_SLOTS {
        if actor.item(slot).is_some() {
            set(&format!("Using{slot}"));
        }
    }
    if let Some(ty) = type2.as_deref().filter(|t| *t != "None") {
        set_weapon_conditions(&mod_db, &wd2, weapon_type_info(ty));
    }
    if let (Some(t1), Some(t2)) = (type1.as_deref(), type2.as_deref()) {
        set("DualWielding");
        let all1 = wd1.borrow().flag("countsAsAll1H");
        let all2 = wd2.borrow().flag("countsAsAll1H");
        if (t1 == "Claw" || all1) && (t2 == "Claw" || all2) {
            set("DualWieldingClaws");
        }
        if (t1 == "Dagger" || all1) && (t2 == "Dagger" || all2) {
            set("DualWieldingDaggers");
        }
        let (info1, info2) = (weapon_type_info(t1), weapon_type_info(t2));
        let label = |info: &Value, ty: &str| info.get("label").as_str().unwrap_or(ty).to_string();
        if label(info1, t1) != label(info2, t2) && info1.get("oneHand").truthy() && info2.get("oneHand").truthy() {
            set("WieldingDifferentWeaponTypes");
        }
    }
    if env.mode_combat.get() {
        if let Some(main_skill) = actor.main_skill() {
            set_main_skill_conditions(env, &mod_db, &main_skill);
        }
        let player_cfg = env.player.main_skill().map(|s| s.skill_cfg().clone());
        let alt_ailments = || mod_db.flag(None, &["CritAlwaysAltAilments"]) && !mod_db.flag(player_cfg.as_ref(), &["NeverCrit"]);
        if mod_db.sum(ModType::Base, None, &["EnemyScorchChance"]) > 0.0 || alt_ailments() || mod_db.flag(None, &["IgniteCanScorch"]) {
            set("CanInflictScorch");
        }
        if mod_db.sum(ModType::Base, None, &["EnemyBrittleChance"]) > 0.0 || alt_ailments() {
            set("CanInflictBrittle");
        }
        if mod_db.sum(ModType::Base, None, &["EnemySapChance"]) > 0.0 || alt_ailments() {
            set("CanInflictSap");
        }
        // Shrine buffs must be applied before the life pool is calculated (Massive Shrine).
        let shrine_effect_mod = 1.0 + mod_db.sum(ModType::Inc, None, &["BuffEffectOnSelf", "ShrineBuffEffect"]) / 100.0;
        let shrine = |base: f64| (base * shrine_effect_mod).floor();
        if mod_db.flag(None, &["LesserMassiveShrine"]) {
            mod_db.add_mod(src_mod("Life", ModType::Inc, shrine(20.0), "Lesser Massive Shrine"));
            mod_db.add_mod(src_mod("AreaOfEffect", ModType::Inc, shrine(20.0), "Lesser Massive Shrine"));
        }
        if mod_db.flag(None, &["LesserBrutalShrine"]) {
            mod_db.add_mod(src_mod("Damage", ModType::Inc, shrine(20.0), "Lesser Brutal Shrine"));
            mod_db.add_mod(src_mod("EnemyStunDuration", ModType::Inc, shrine(20.0), "Lesser Brutal Shrine"));
            mod_db.add_mod(src_mod("EnemyKnockbackChance", ModType::Inc, 100.0, "Lesser Brutal Shrine"));
        }
        if mod_db.flag(None, &["DiamondShrine"]) {
            mod_db.add_mod(src_mod("CritChance", ModType::Override, 100.0, "Diamond Shrine"));
        }
        if mod_db.flag(None, &["MassiveShrine"]) {
            mod_db.add_mod(src_mod("Life", ModType::Inc, shrine(40.0), "Massive Shrine"));
            mod_db.add_mod(src_mod("AreaOfEffect", ModType::Inc, shrine(40.0), "Massive Shrine"));
        }
        if mod_db.flag(None, &["Gigantic"]) {
            mod_db.add_mod(src_mod("Life", ModType::More, 20.0, "Gigantic"));
            mod_db.add_mod(src_mod("Damage", ModType::More, 20.0, "Gigantic"));
        }
    }
    if env.mode_effective.get() {
        for element in ["Fire", "Cold", "Lightning"] {
            if has_exposure_source(&mod_db, env, element) {
                let name = format!("CanApply{element}Exposure");
                set(&name);
                mod_db.add_mod(src_mod(&format!("Condition:{name}"), ModType::Flag, true, "Exposure"));
            }
        }
    }

    calculate_attributes(&mod_db, &output, breakdown.as_ref());
    {
        let total = {
            let out = output.borrow();
            out.num("Str") + out.num("Dex") + out.num("Int")
        };
        output.borrow_mut().set("TotalAttr", total);
        let devotion = mod_db.sum(ModType::Base, None, &["Devotion"]);
        output.borrow_mut().set("Devotion", devotion);
        let tribute = mod_db.sum(ModType::Base, None, &["Tribute"]);
        output.borrow_mut().set("Tribute", tribute);
    }
    add_attribute_bonuses(&mod_db, &output);

    calc_buff_radius(actor, "Presence");
    calc_buff_radius(actor, "Surrounded");
    let enemy_distance = mod_db.sum(ModType::Base, None, &["Multiplier:enemyDistance"]).max(0.0);
    let surrounded_minimum = mod_db.sum(ModType::Base, None, &["SurroundedMinimum"]).max(1.0);
    let out = output.borrow();
    mod_db.set_condition("EnemyInPresence", out.num("PresenceRadius") >= enemy_distance);
    mod_db.set_condition("Surrounded", surrounded_minimum == 1.0 && out.num("SurroundedRadius") >= enemy_distance);
}

/// `data.weaponTypeInfo[type]`, or `Nil`.
fn weapon_type_info(ty: &str) -> &'static Value {
    pob_data::global().constant("weaponTypeInfo").get(ty)
}

/// The `Using<weapon>` conditions of one hand, including the all-one-handed-weapons
/// stand-ins (Varunastra) and the `Added<condition>` markers they leave on the weapon data.
fn set_weapon_conditions(mod_db: &StoreRef, weapon_data: &TableRef, info: &Value) {
    let set = |name: &str| mod_db.set_condition(name, true);
    if let Some(flag) = info.get("flag").as_str() {
        set(&format!("Using{flag}"));
    }
    if weapon_data.borrow().flag("countsAsAll1H") {
        let varunastra = weapon_data.borrow().opt_str("name").is_some_and(|n| n.contains("Varunastra"));
        for weapon in ["Axe", "Sword", "Dagger", "Mace", "Claw", "Spear"] {
            let condition = format!("Using{weapon}");
            let added = if weapon == "Sword" && varunastra {
                // `name:match("Varunastra")` stores the matched string; Varunastra is a sword.
                Value::Str("Varunastra".into())
            } else {
                Value::Bool(!mod_db.condition(&condition))
            };
            weapon_data.borrow_mut().set(format!("Added{condition}"), added);
            set(&condition);
        }
        // GGG stated that a single Varunastra satisfies wielding two different weapon types.
        set("WieldingDifferentWeaponTypes");
    }
    if info.get("melee").truthy() {
        set("UsingMeleeWeapon");
    }
    if info.get("oneHand").truthy() {
        set("UsingOneHandedWeapon");
    } else {
        set("UsingTwoHandedWeapon");
    }
}

/// The "recently" conditions and shapeshift forms of the actor's main skill.
fn set_main_skill_conditions(env: &Env, mod_db: &StoreRef, skill: &crate::model::SkillRef) {
    let set = |name: &str| mod_db.set_condition(name, true);
    let flags = skill.skill_flags(env.is_calcs());
    let flag = |name: &str| flags.has(name);
    if !skill.data_flag("triggered") && !flag("trap") && !flag("mine") && !flag("totem") {
        if flag("attack") {
            set("AttackedRecently");
        } else if flag("spell") {
            set("CastSpellRecently");
        }
        if skill.has_type(SkillType::Movement) {
            set("UsedMovementSkillRecently");
        }
        if flag("minion") && !flag("duration") {
            set("UsedMinionSkillRecently");
        }
        if skill.has_type(SkillType::Vaal) {
            set("UsedVaalSkillRecently");
        }
        if skill.has_type(SkillType::Channel) {
            set("Channelling");
        }
    }
    if skill.has_type(SkillType::Bear) {
        set("Shapeshifted");
        set("BearForm");
        for element in ["Fire", "Cold", "Lightning"] {
            mod_db.add_mod(src_mod(&format!("ArmourAppliesTo{element}DamageTaken"), ModType::Base, 30.0, "Bear Form"));
        }
        mod_db.add_mod(src_mod("Armour", ModType::Base, 10.0, "Bear Form").with_tag(tag!(Multiplier, var = "Level", base = 10.0)));
    }
    if skill.has_type(SkillType::Wolf) {
        set("Shapeshifted");
        set("WolfForm");
        mod_db.add_mod(src_mod("MovementSpeed", ModType::Inc, 30.0, "Wolf Form"));
    }
    if skill.has_type(SkillType::Wyvern) {
        set("Shapeshifted");
        set("WyvernForm");
        mod_db.add_mod(src_mod("EnergyShieldRechargeFaster", ModType::Inc, 50.0, "Wyvern Form"));
        mod_db.add_mod(src_mod("StunThreshold", ModType::Inc, 50.0, "Wyvern Form"));
        mod_db.add_mod(src_mod("AilmentThreshold", ModType::Inc, 50.0, "Wyvern Form"));
    }
    if flag("hit") && !flag("fakeHit") && !flag("trap") && !flag("mine") && !flag("totem") {
        set("HitRecently");
        if flag("spell") {
            set("HitSpellRecently");
        }
    }
    if flag("totem") {
        set("HaveTotem");
        set("SummonedTotemRecently");
        if flag("hit") {
            set("TotemsHitRecently");
            if flag("spell") {
                set("TotemsSpellHitRecently");
            }
        }
    }
    if flag("mine") {
        set("DetonatedMinesRecently");
    }
    if flag("trap") {
        set("TriggeredTrapsRecently");
    }
}

/// `addWeaponBaseStats(actor)`: base weapon damage and local accuracy as outputs, for
/// `Stat` tags.
fn add_weapon_base_stats(actor: &ActorRef) {
    let output = actor.output();
    let mut out = output.borrow_mut();
    for i in [1, 2] {
        let slot = format!("Weapon {i}");
        let Some(item) = actor.item(&slot).filter(|item| item.base.is_some_and(|b| b.weapon.is_some())) else { continue };
        let weapon_data = if i == 1 { actor.weapon_data1() } else { actor.weapon_data2() };
        let weapon_data = weapon_data.borrow();
        for damage_type in DAMAGE_TYPES {
            if let Some(min) = weapon_data.opt_num(&format!("{damage_type}Min")) {
                out.set(format!("{damage_type}MinOn{slot}"), min);
            }
            if let Some(max) = weapon_data.opt_num(&format!("{damage_type}Max")) {
                out.set(format!("{damage_type}MaxOn{slot}"), max);
            }
        }
        let base_mods = ModStore::new_list(None);
        base_mods.add_list(&item.base_mod_list);
        out.set(format!("AccuracyOn{slot}"), base_mods.sum(ModType::Base, None, &["Accuracy"]));
    }
}

/// `hasExposureSource(modDB, env, element)`.
fn has_exposure_source(mod_db: &StoreRef, env: &Env, element: &str) -> bool {
    let mod_name = format!("{element}ExposureChance");
    if mod_db.sum(ModType::Base, None, &[&mod_name]) > 0.0 || mod_db.has_mod(ModType::Flag, None, &["InflictExposure"]) {
        return true;
    }
    env.player.active_skills().iter().any(|skill| has_active_skill_exposure_source(skill, &mod_name))
}

/// `hasActiveSkillExposureSource(activeSkill, modName)`.
fn has_active_skill_exposure_source(skill: &crate::model::SkillRef, mod_name: &str) -> bool {
    let from_skill = skill.skill_mod_list.borrow().as_ref().is_some_and(|list| {
        let cfg = skill.skill_cfg();
        list.has_mod(ModType::Base, Some(&cfg), &[mod_name]) || list.has_mod(ModType::Flag, Some(&cfg), &["InflictExposure"])
    });
    from_skill
        || skill
            .base_skill_mod_list()
            .is_some_and(|list| list.has_mod(ModType::Base, None, &[mod_name]) || list.has_mod(ModType::Flag, None, &["InflictExposure"]))
}

/// `calculateAttributes(modDB, output, breakdown, condList)`: Str/Dex/Int and the
/// attribute comparison conditions.
fn calculate_attributes(mod_db: &StoreRef, output: &OutputRef, breakdown: Option<&BreakdownRef>) {
    // Twice, because "X higher than Y" conditions feed back into the attributes.
    for _ in 0..2 {
        for stat in ["Str", "Dex", "Int"] {
            let value = round(val(mod_db, stat, None)).max(0.0);
            output.borrow_mut().set(stat, value);
            if let Some(breakdown) = breakdown {
                let lines = breakdown.borrow().simple(None, None, value, &[stat]);
                breakdown.borrow_mut().set(stat, lines.map_or(Value::Nil, Value::list));
            }
        }
        let out = output.borrow();
        let (str_, dex, int) = (out.num("Str"), out.num("Dex"), out.num("Int"));
        let mut stats = [str_, dex, int];
        stats.sort_by(f64::total_cmp);
        drop(out);
        output.borrow_mut().set("LowestAttribute", stats[0]);
        let set = |name: &str, value: bool| mod_db.set_condition(name, value);
        set("TwoHighestAttributesEqual", stats[1] == stats[2]);
        set("DexHigherThanInt", dex > int);
        set("StrHigherThanInt", str_ > int);
        set("IntHigherThanDex", int > dex);
        set("StrHigherThanDex", str_ > dex);
        set("IntHigherThanStr", int > str_);
        set("DexHigherThanStr", dex > str_);
        set("StrHighestAttribute", str_ >= dex && str_ >= int);
        set("IntHighestAttribute", int >= str_ && int >= dex);
        set("DexHighestAttribute", dex >= str_ && dex >= int);
        set("IntSingleHighestAttribute", int > str_ && int > dex);
        set("DexSingleHighestAttribute", dex > str_ && dex > int);
    }
}

/// Life from Strength, Accuracy from Dexterity and Mana from Intelligence.
fn add_attribute_bonuses(mod_db: &StoreRef, output: &OutputRef) {
    if mod_db.flag(None, &["NoAttributeBonuses"]) {
        return;
    }
    let (str_, dex, int) = {
        let out = output.borrow();
        (out.num("Str"), out.num("Dex"), out.num("Int"))
    };
    let multiplier = if mod_db.flag(None, &["DoubledInherentAttributeBonuses"]) { 2.0 } else { 1.0 };
    if !mod_db.flag(None, &["NoStrengthAttributeBonuses"]) && !mod_db.flag(None, &["NoStrBonusToLife"]) {
        let per_str = if mod_db.flag(None, &["HalvesLifeFromStrength"]) { 1.0 } else { 2.0 };
        mod_db.add_mod(src_mod("Life", ModType::Base, str_ * per_str * multiplier, "Strength"));
    }
    if !mod_db.flag(None, &["NoDexterityAttributeBonuses"]) && !mod_db.flag(None, &["NoDexBonusToAccuracy"]) {
        let per_dex = mod_db.override_num(None, &["DexAccBonusOverride"]).unwrap_or_else(|| pob_data::global().misc_num("AccuracyPerDexBase"));
        mod_db.add_mod(src_mod("Accuracy", ModType::Base, dex * per_dex * multiplier, "Dexterity"));
    }
    if !mod_db.flag(None, &["NoIntelligenceAttributeBonuses"]) && !mod_db.flag(None, &["NoIntBonusToMana"]) {
        mod_db.add_mod(src_mod("Mana", ModType::Base, int * 2.0 * multiplier, "Intelligence"));
    }
}

/// `calcBuffRadius(actor, key)`: the radius of a buff area (`Presence`, `Surrounded`),
/// scaling the radius first and then the area.
fn calc_buff_radius(actor: &ActorRef, key: &str) {
    let mod_db = actor.mod_db();
    let (radius_key, area_key, mod_key) = (format!("{key}Radius"), format!("{key}Area"), format!("{key}Mod"));
    let base_radius = mod_db.sum(ModType::Base, None, &[&radius_key]);
    let inc_radius = mod_db.sum(ModType::Inc, None, &[&radius_key]);
    let more_radius = mod_db.more(None, &[&radius_key]);
    let scaled_radius =
        mod_db.override_num(None, &[&radius_key]).unwrap_or(base_radius * (1.0 + inc_radius / 100.0) * more_radius);
    let base_area = std::f64::consts::PI * (scaled_radius * scaled_radius);
    let inc_area = mod_db.sum(ModType::Inc, None, &[&area_key]);
    let more_area = mod_db.more(None, &[&area_key]);
    let scaled_area = mod_db.override_num(None, &[&area_key]).unwrap_or(base_area * (1.0 + inc_area / 100.0) * more_area);
    let final_radius = (scaled_area / std::f64::consts::PI).sqrt().floor();
    {
        let output = actor.output();
        let mut out = output.borrow_mut();
        out.set(radius_key.clone(), final_radius);
        out.set(format!("{radius_key}Metres"), final_radius / 10.0);
        if scaled_radius / base_radius != 1.0 {
            out.set(mod_key.clone(), scaled_radius / base_radius);
        }
    }
    let Some(breakdown) = actor.breakdown() else { return };
    let (lines, radius) = area(scaled_radius, (1.0 + inc_area / 100.0) * more_area, final_radius, None, None, None);
    let mut entry = Table { seq: lines.into_iter().map(Value::Str).collect(), ..Default::default() };
    entry.set("radius", radius);
    let mut breakdown = breakdown.borrow_mut();
    breakdown.set(radius_key, Value::table(entry));
    if base_radius != scaled_radius {
        breakdown.set_lines(
            mod_key,
            vec![
                fmt("%.1fm ^8(base radius)", &[(base_radius / 10.0).into()]),
                fmt(" x %.2f  ^8(inc)", &[(1.0 + inc_radius / 100.0).into()]),
                fmt(" x %.2f  ^8(more)", &[more_radius.into()]),
                fmt(" = %.1fm", &[(scaled_radius / 10.0).into()]),
            ],
        );
    }
}
