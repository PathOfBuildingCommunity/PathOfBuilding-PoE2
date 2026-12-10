//! Modifier and keyword flag bit masks (`ModFlag` / `KeywordFlag` in `Data/Global.lua`).
//!
//! The Lua implementation emulates 53-bit masks on doubles; all values fit in `u64`
//! exactly, so plain integer bit operations are equivalent.

pub type ModFlags = u64;
pub type KeywordFlags = u64;

#[allow(non_snake_case, non_upper_case_globals)]
pub mod ModFlag {
    use super::ModFlags;
    // Damage modes
    pub const Attack: ModFlags = 0x0000_0000_0000_0001;
    pub const Spell: ModFlags = 0x0000_0000_0000_0002;
    pub const Hit: ModFlags = 0x0000_0000_0000_0004;
    pub const Dot: ModFlags = 0x0000_0000_0000_0008;
    pub const Cast: ModFlags = 0x0000_0000_0000_0010;
    pub const Thorns: ModFlags = 0x0000_0000_0000_0020;
    // Damage sources
    pub const Melee: ModFlags = 0x0000_0000_0000_0100;
    pub const Area: ModFlags = 0x0000_0000_0000_0200;
    pub const Projectile: ModFlags = 0x0000_0000_0000_0400;
    pub const SourceMask: ModFlags = 0x0000_0000_0000_0600;
    pub const Ailment: ModFlags = 0x0000_0000_0000_0800;
    pub const MeleeHit: ModFlags = 0x0000_0000_0000_1000;
    pub const Weapon: ModFlags = 0x0000_0000_0000_2000;
    // Weapon types
    pub const Axe: ModFlags = 0x0000_0000_0001_0000;
    pub const Bow: ModFlags = 0x0000_0000_0002_0000;
    pub const Claw: ModFlags = 0x0000_0000_0004_0000;
    pub const Dagger: ModFlags = 0x0000_0000_0008_0000;
    pub const Mace: ModFlags = 0x0000_0000_0010_0000;
    pub const Staff: ModFlags = 0x0000_0000_0020_0000;
    pub const Sword: ModFlags = 0x0000_0000_0040_0000;
    pub const Wand: ModFlags = 0x0000_0000_0080_0000;
    pub const Unarmed: ModFlags = 0x0000_0000_0100_0000;
    pub const Fishing: ModFlags = 0x0000_0000_0200_0000;
    pub const Crossbow: ModFlags = 0x0000_0000_0400_0000;
    pub const Flail: ModFlags = 0x0000_0000_0800_0000;
    pub const Spear: ModFlags = 0x0000_0000_1000_0000;
    pub const Warstaff: ModFlags = 0x0000_0000_2000_0000;
    pub const Talisman: ModFlags = 0x0000_0000_4000_0000;
    // Weapon classes
    pub const WeaponMelee: ModFlags = 0x0000_0001_0000_0000;
    pub const WeaponRanged: ModFlags = 0x0000_0002_0000_0000;
    pub const Weapon1H: ModFlags = 0x0000_0004_0000_0000;
    pub const Weapon2H: ModFlags = 0x0000_0008_0000_0000;
    pub const WeaponMask: ModFlags = 0x0000_000F_5FFF_0000;

    pub const NAMES: &[(&str, ModFlags)] = &[
        ("Attack", Attack),
        ("Spell", Spell),
        ("Hit", Hit),
        ("Dot", Dot),
        ("Cast", Cast),
        ("Thorns", Thorns),
        ("Melee", Melee),
        ("Area", Area),
        ("Projectile", Projectile),
        ("SourceMask", SourceMask),
        ("Ailment", Ailment),
        ("MeleeHit", MeleeHit),
        ("Weapon", Weapon),
        ("Axe", Axe),
        ("Bow", Bow),
        ("Claw", Claw),
        ("Dagger", Dagger),
        ("Mace", Mace),
        ("Staff", Staff),
        ("Sword", Sword),
        ("Wand", Wand),
        ("Unarmed", Unarmed),
        ("Fishing", Fishing),
        ("Crossbow", Crossbow),
        ("Flail", Flail),
        ("Spear", Spear),
        ("Warstaff", Warstaff),
        ("Talisman", Talisman),
        ("WeaponMelee", WeaponMelee),
        ("WeaponRanged", WeaponRanged),
        ("Weapon1H", Weapon1H),
        ("Weapon2H", Weapon2H),
        ("WeaponMask", WeaponMask),
    ];

    pub fn from_name(name: &str) -> Option<ModFlags> {
        NAMES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

#[allow(non_snake_case, non_upper_case_globals)]
pub mod KeywordFlag {
    use super::KeywordFlags;
    // Skill keywords
    pub const Aura: KeywordFlags = 0x0000_0001;
    pub const Curse: KeywordFlags = 0x0000_0002;
    pub const Warcry: KeywordFlags = 0x0000_0004;
    pub const Movement: KeywordFlags = 0x0000_0008;
    pub const Physical: KeywordFlags = 0x0000_0010;
    pub const Fire: KeywordFlags = 0x0000_0020;
    pub const Cold: KeywordFlags = 0x0000_0040;
    pub const Lightning: KeywordFlags = 0x0000_0080;
    pub const Chaos: KeywordFlags = 0x0000_0100;
    pub const Vaal: KeywordFlags = 0x0000_0200;
    pub const Bow: KeywordFlags = 0x0000_0400;
    pub const Arrow: KeywordFlags = 0x0000_0800;
    // Skill types
    pub const Trap: KeywordFlags = 0x0000_1000;
    pub const Mine: KeywordFlags = 0x0000_2000;
    pub const Totem: KeywordFlags = 0x0000_4000;
    pub const Minion: KeywordFlags = 0x0000_8000;
    pub const Attack: KeywordFlags = 0x0001_0000;
    pub const Spell: KeywordFlags = 0x0002_0000;
    pub const Hit: KeywordFlags = 0x0004_0000;
    pub const Ailment: KeywordFlags = 0x0008_0000;
    pub const Brand: KeywordFlags = 0x0010_0000;
    // Other effects
    pub const Poison: KeywordFlags = 0x0020_0000;
    pub const Bleed: KeywordFlags = 0x0040_0000;
    pub const Ignite: KeywordFlags = 0x0080_0000;
    // Damage over Time types
    pub const PhysicalDot: KeywordFlags = 0x0100_0000;
    pub const LightningDot: KeywordFlags = 0x0200_0000;
    pub const ColdDot: KeywordFlags = 0x0400_0000;
    pub const FireDot: KeywordFlags = 0x0800_0000;
    pub const ChaosDot: KeywordFlags = 0x1000_0000;
    /// By default a mod's keyword flags match if *any* flag matches; with `MatchAll`
    /// every flag must match.
    pub const MatchAll: KeywordFlags = 0x4000_0000;

    pub const NAMES: &[(&str, KeywordFlags)] = &[
        ("Aura", Aura),
        ("Curse", Curse),
        ("Warcry", Warcry),
        ("Movement", Movement),
        ("Physical", Physical),
        ("Fire", Fire),
        ("Cold", Cold),
        ("Lightning", Lightning),
        ("Chaos", Chaos),
        ("Vaal", Vaal),
        ("Bow", Bow),
        ("Arrow", Arrow),
        ("Trap", Trap),
        ("Mine", Mine),
        ("Totem", Totem),
        ("Minion", Minion),
        ("Attack", Attack),
        ("Spell", Spell),
        ("Hit", Hit),
        ("Ailment", Ailment),
        ("Brand", Brand),
        ("Poison", Poison),
        ("Bleed", Bleed),
        ("Ignite", Ignite),
        ("PhysicalDot", PhysicalDot),
        ("LightningDot", LightningDot),
        ("ColdDot", ColdDot),
        ("FireDot", FireDot),
        ("ChaosDot", ChaosDot),
        ("MatchAll", MatchAll),
    ];

    pub fn from_name(name: &str) -> Option<KeywordFlags> {
        NAMES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

/// `MatchKeywordFlags`: whether a mod's keyword flags are satisfied by `keyword_flags`.
pub fn match_keyword_flags(keyword_flags: KeywordFlags, mod_keyword_flags: KeywordFlags) -> bool {
    let mask = !KeywordFlag::MatchAll;
    let mod_masked = mod_keyword_flags & mask;
    let keyword_masked = keyword_flags & mask;
    if mod_keyword_flags & KeywordFlag::MatchAll != 0 {
        keyword_masked & mod_masked == mod_masked
    } else {
        mod_masked == 0 || keyword_masked & mod_masked != 0
    }
}

/// `modLib.formatFlags`: sorted names of every flag fully contained in `flags`, comma
/// separated, or `-` when none.
pub fn format_flags(flags: u64, names: &[(&str, u64)]) -> String {
    let mut matched: Vec<&str> = names.iter().filter(|(_, v)| flags & v == *v).map(|(n, _)| *n).collect();
    if matched.is_empty() {
        return "-".to_string();
    }
    matched.sort_unstable();
    matched.join(",")
}
