//! The party tab's `actor` and `enemyModList` (`Classes/PartyTab.lua`): every box of the
//! `<Party>` section parsed and handed to the calculation (`build.partyTab.actor` feeds
//! `env.partyMembers`).

pub mod export;
pub mod parse;

use std::rc::Rc;

use pob_build::sections::PartySection;
use pob_calc::model::{CalcBuild, PartyMembers};
use pob_core::Mod;

use self::parse::{BuffKind, BuffList, MemberStats};

const BUFF_BOXES: [(&str, BuffKind); 4] =
    [("Aura", BuffKind::Aura), ("Curse", BuffKind::Curse), ("Warcry Skills", BuffKind::Warcry), ("Link Skills", BuffKind::Link)];

/// The summaries shown in place of the boxes when the advanced info is hidden.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summaries {
    pub aura: String,
    pub curse: String,
    pub warcry: String,
    pub link: String,
    pub enemy_mods: String,
}

impl Summaries {
    pub fn get(&self, kind: BuffKind) -> &str {
        match kind {
            BuffKind::Aura => &self.aura,
            BuffKind::Curse => &self.curse,
            BuffKind::Warcry => &self.warcry,
            BuffKind::Link => &self.link,
        }
    }

    fn set(&mut self, kind: BuffKind, label: String) {
        match kind {
            BuffKind::Aura => self.aura = label,
            BuffKind::Curse => self.curse = label,
            BuffKind::Warcry => self.warcry = label,
            BuffKind::Link => self.link = label,
        }
    }
}

/// Everything the party boxes add to the calculation.
#[derive(Default)]
pub struct PartyEffects {
    pub members: PartyMembers,
    pub enemy_mods: Vec<Mod>,
    pub summaries: Summaries,
}

/// Parses every box of the section ("Rebuild All").
pub fn parse_all(party: &PartySection) -> PartyEffects {
    let text = |name: &str| party.imported_buffs.get(name).map_or("", String::as_str);
    let mut effects = PartyEffects::default();
    let mut stats = MemberStats::default();
    parse::parse_member_stats(text("PartyMemberStats"), &mut stats);
    effects.members.mods = stats.mods.into_iter().map(Rc::new).collect();
    effects.members.output = stats.output;
    for (name, kind) in BUFF_BOXES {
        let mut list = BuffList::default();
        parse::parse_buff_list(text(name), kind, &mut list);
        list.apply(kind, &mut effects.members.buffs);
        effects.summaries.set(kind, parse::buff_label(&list, kind));
    }
    parse::parse_enemy_conditions(text("EnemyConditions"), &mut effects.enemy_mods);
    effects.summaries.enemy_mods = parse::parse_enemy_mods(text("EnemyMods"), &mut effects.enemy_mods);
    effects
}

/// Replaces the party members and enemy modifiers the calculation reads.
pub fn install(calc: &CalcBuild, members: PartyMembers, enemy_mods: Vec<Mod>) {
    *calc.party.borrow_mut() = members;
    calc.party_enemy_mod_list.clear();
    calc.party_enemy_mod_list.add_mods(enemy_mods);
}

/// Parses the document's party boxes into a freshly loaded calculation.
pub fn install_from_doc(calc: &CalcBuild, party: &PartySection) {
    let effects = parse_all(party);
    install(calc, effects.members, effects.enemy_mods);
}

/// Carries the party effects over to rebuilt calculation objects: like Lua's
/// `partyTab.actor`, they persist (including being disabled) until the tab reparses them.
pub fn carry_over(from: &CalcBuild, to: &CalcBuild) {
    *to.party.borrow_mut() = from.party.borrow().clone();
    to.party_enemy_mod_list.clear();
    to.party_enemy_mod_list.add_list(&from.party_enemy_mod_list.mods());
}

#[cfg(test)]
mod tests {
    use pob_core::Value;

    use super::*;

    #[test]
    fn parses_every_box() {
        let mut party = PartySection::default();
        let boxes = [
            ("PartyMemberStats", "Life=1000\nCondition:Onslaught"),
            ("Aura", "Purity of Fire\n50\n10|Skill:PurityOfFire|FireResist|BASE|None|None|type=GlobalEffect/effectType=Aura\n---"),
            ("Curse", "--- Curse Limit ---\n1\nVulnerability\n30\nfalse\n-5|Skill:Vulnerability|PhysicalDamageTaken|INC|None|None|type=GlobalEffect/effectType=Curse\n---"),
            ("EnemyConditions", "Condition:Shocked"),
            ("EnemyMods", "Exposure\n-10|Skill:X|FireResist|BASE|None|None|-"),
        ];
        for (name, text) in boxes {
            party.imported_buffs.insert(name.into(), text.into());
        }
        let effects = parse_all(&party);
        assert_eq!(effects.members.output.get("Life").and_then(Value::as_num), Some(1000.0));
        assert_eq!(effects.members.mods.len(), 1);
        assert!(effects.members.buffs.aura.as_ref().unwrap().contains_key("Purity of Fire"));
        assert_eq!(effects.members.buffs.curse_limit, Some(1.0));
        assert_eq!(effects.enemy_mods.len(), 2);
        assert!(effects.summaries.aura.contains("Purity of Fire: 50%"));
        assert!(effects.summaries.enemy_mods.contains("Exposure"));
    }
}
