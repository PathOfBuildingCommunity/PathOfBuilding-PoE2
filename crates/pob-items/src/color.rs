//! `colorCodes` from `Data/Global.lua`.

const COLOR_CODES: &[(&str, &str)] = &[
    ("NORMAL", "^xC8C8C8"),
    ("MAGIC", "^x8888FF"),
    ("RARE", "^xFFFF77"),
    ("UNIQUE", "^xAF6025"),
    ("RELIC", "^x60C060"),
    ("GEM", "^x74CABF"),
    ("GEMINFO", "^x6F9A98"),
    ("PROPHECY", "^xB54BFF"),
    ("CURRENCY", "^xAA9E82"),
    ("CRAFTED", "^xB8DAF1"),
    ("ENCHANTED", "^xB8DAF1"),
    ("CUSTOM", "^x5CF0BB"),
    ("SOURCE", "^x88FFFF"),
    ("UNSUPPORTED", "^xF05050"),
    ("DISABLED", "^x7F7F7F"),
    ("WARNING", "^xFF9922"),
    ("TIP", "^x80A080"),
    ("FIRE", "^xB97123"),
    ("COLD", "^x3F6DB3"),
    ("LIGHTNING", "^xADAA47"),
    ("CHAOS", "^xD02090"),
    ("POSITIVE", "^x33FF77"),
    ("NEGATIVE", "^xDD0022"),
    ("HIGHLIGHT", "^xFF0000"),
    ("OFFENCE", "^xE07030"),
    ("DEFENCE", "^x8080E0"),
    ("SCION", "^xFFF0F0"),
    ("MARAUDER", "^xE05030"),
    ("WARRIOR", "^xE05030"),
    ("RANGER", "^x70FF70"),
    ("HUNTRESS", "^x70FF70"),
    ("WITCH", "^x7070FF"),
    ("SORCERESS", "^x7070FF"),
    ("DUELIST", "^xE0E070"),
    ("MERCENARY", "^xE0E070"),
    ("TEMPLAR", "^xC040FF"),
    ("DRUID", "^xC040FF"),
    ("SHADOW", "^x30C0D0"),
    ("MONK", "^x30C0D0"),
    ("MAINHAND", "^x50FF50"),
    ("MAINHANDBG", "^x071907"),
    ("OFFHAND", "^xB7B7FF"),
    ("OFFHANDBG", "^x070719"),
    ("SHAPER", "^x55BBFF"),
    ("ELDER", "^xAA77CC"),
    ("FRACTURED", "^xA29160"),
    ("MUTATED", "^xAE2E3B"),
    ("ADJUDICATOR", "^xE9F831"),
    ("BASILISK", "^x00CB3A"),
    ("CRUSADER", "^x2946FC"),
    ("EYRIE", "^xAAB7B8"),
    ("CLEANSING", "^xF24141"),
    ("TANGLE", "^x038C8C"),
    ("CHILLBG", "^x151e26"),
    ("FREEZEBG", "^x0c262b"),
    ("SHOCKBG", "^x191732"),
    ("SCORCHBG", "^x270b00"),
    ("BRITTLEBG", "^x00122b"),
    ("SAPBG", "^x261500"),
    ("SCOURGE", "^xFF6E25"),
    ("CRUCIBLE", "^xFFA500"),
    ("GEMDESCRIPTION", "^xBAAD85"),
    ("SPLITPERSONALITY", "^xFFD62A"),
    ("VESTIGIAL", "^xCBA5F1"),
    ("INTANGIBILITY", "^x9BF4BD"),
    ("MEMORY", "^xBFE2FA"),
    ("SPIRIT", "^xF5D076"),
    ("STRENGTH", "^xE05030"),
    ("DEXTERITY", "^x70FF70"),
    ("INTELLIGENCE", "^x7070FF"),
    ("LIFE", "^xE05030"),
    ("MANA", "^x7070FF"),
    ("ES", "^x88FFFF"),
    ("WARD", "^xFFFF77"),
    ("ARMOUR", "^xC8C8C8"),
    ("EVASION", "^x33FF77"),
    ("RAGE", "^xFF9922"),
    ("PHYS", "^xC8C8C8"),
    ("DESECRATED", "^x60C060"),
];

/// `colorCodes[name]` with the default palette.
pub fn color_code(name: &str) -> Option<&'static str> {
    COLOR_CODES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, c)| *c)
}

pub const DISABLED: &str = "^x7F7F7F";
pub const UNSUPPORTED: &str = "^xF05050";
pub const FRACTURED: &str = "^xA29160";
pub const CRAFTED: &str = "^xB8DAF1";
pub const ENCHANTED: &str = "^xB8DAF1";
pub const MUTATED: &str = "^xAE2E3B";
pub const CUSTOM: &str = "^x5CF0BB";
pub const MAGIC: &str = "^x8888FF";
