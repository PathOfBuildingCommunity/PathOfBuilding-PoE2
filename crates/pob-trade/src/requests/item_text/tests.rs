use super::*;

const FETCH: &str = include_str!("../../../tests/fixtures/fetch_response.json");

#[test]
fn rare_listing() {
    let items = parse_fetch_response(FETCH, None).unwrap();
    assert_eq!(items.len(), 2);
    let ring = &items[0];
    assert_eq!(ring.id, "8f3c1b2a");
    assert_eq!(ring.amount, Some(5.0));
    assert_eq!(ring.currency.as_deref(), Some("exalted"));
    assert_eq!(ring.price_type.as_deref(), Some("~price"));
    assert_eq!(ring.trader.as_deref(), Some("Seller#1234"));
    assert_eq!(ring.weight, 172.3);
    assert_eq!(
        ring.item_string,
        "Rarity: Rare\nBehemoth Hold\nGold Ring\nItem Level: 79\nLevelReq: 40\nImplicits: 1\n+12% to Rarity of Items found\n+45 to maximum Life\n{fractured}+30% to Fire Resistance\n+20 to Strength"
    );
}

#[test]
fn magic_listing_with_properties() {
    let items = parse_fetch_response(FETCH, None).unwrap();
    let chest = &items[1];
    assert_eq!(chest.weight, 95.0);
    assert_eq!(chest.price_type.as_deref(), Some("~b/o"));
    assert_eq!(
        chest.item_string,
        "Rarity: Magic\nGlimmering Breastplate of the Whale\nSpirit: 30\nArmour: 512\nEnergy Shield: 88\nItem Level: 82\nQuality: 20\nSockets: S S\nImplicits: 2\n{enchant}Allocates Abasement\n{enchant}{rune}+10% to Cold Resistance\n+60 to maximum Life\nMirrored\nCorrupted"
    );
}

#[test]
fn malformed_responses() {
    assert_eq!(parse_fetch_response("not json", Some("x")), Err("JSON Parse Error: x".to_string()));
    assert_eq!(parse_fetch_response("{}", None), Err("Failed to Get Trade Items: ".to_string()));
}

#[test]
fn ggg_markup() {
    assert_eq!(escape_ggg_string("+30% to [Resistances|Fire Resistance]"), "+30% to Fire Resistance");
    assert_eq!(escape_ggg_string("[Armour] and <unique>{Name}"), "Armour and Name");
}
