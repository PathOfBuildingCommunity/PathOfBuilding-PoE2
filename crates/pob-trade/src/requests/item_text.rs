//! `FetchResultBlock`'s conversion of a trade listing into PoB item text.

use pob_lua_pattern as lp;
use serde_json::Value as Json;

use super::TradeItem;

/// The listings of an `api/trade2/fetch` response.
pub fn parse_fetch_response(body: &str, transport_error: Option<&str>) -> Result<Vec<TradeItem>, String> {
    let suffix = transport_error.unwrap_or("");
    let json: Json = serde_json::from_str(body).map_err(|_| format!("JSON Parse Error: {suffix}"))?;
    let Some(results) = json.get("result").and_then(Json::as_array) else { return Err(format!("Failed to Get Trade Items: {suffix}")) };
    Ok(results.iter().filter(|r| r.is_object()).map(trade_item).collect())
}

fn trade_item(entry: &Json) -> TradeItem {
    let item = &entry["item"];
    let listing = &entry["listing"];
    let price = &listing["price"];
    let weight = item["pseudoMods"]
        .get(0)
        .map(|m| m.get("description").unwrap_or(m))
        .and_then(Json::as_str)
        .and_then(|line| lp::matches(line, "Sum: (.+)").map(|c| c.str(0).trim().to_string()))
        .and_then(|w| w.parse().ok())
        .unwrap_or(0.0);
    TradeItem {
        amount: price["amount"].as_f64(),
        currency: price["currency"].as_str().map(str::to_string),
        price_type: price["type"].as_str().map(str::to_string),
        item_string: item_text(item),
        whisper: listing["whisper"].as_str().map(str::to_string),
        trader: listing["account"]["name"].as_str().map(str::to_string),
        weight,
        id: entry["id"].as_str().unwrap_or_default().to_string(),
    }
}

/// The raw item text of a listing's `item`.
pub fn item_text(item: &Json) -> String {
    let props = Properties::read(item);
    let mut lines = vec![format!("Rarity: {}", item["rarity"].as_str().unwrap_or(""))];
    // Magic items have an empty name and their full name as the type line.
    if let Some(name) = item["name"].as_str().filter(|n| !n.is_empty()) {
        lines.push(name.to_string());
    }
    lines.push(item["typeLine"].as_str().unwrap_or("").to_string());
    let mut push = |label: &str, value: &Option<String>| {
        if let Some(v) = value {
            lines.push(format!("{label}: {v}"));
        }
    };
    push("Charm Slots", &props.charm_slots);
    push("Spirit", &props.spirit);
    push("Armour", &props.armour);
    push("Evasion", &props.evasion);
    push("Energy Shield", &props.energy_shield);
    push("Item Level", &item["ilvl"].as_f64().map(lua_number));
    push("Quality", &props.quality);
    if let Some(sockets) = item["sockets"].as_array() {
        lines.push(format!("Sockets: {}", vec!["S"; sockets.len()].join(" ")));
    }
    for requirement in item["requirements"].as_array().into_iter().flatten() {
        if requirement["name"].as_str() == Some("Level") {
            lines.push(format!("LevelReq: {}", first_value(requirement).unwrap_or_default()));
        }
    }
    if let Some(radius) = &props.radius {
        lines.push(format!("Radius: {radius}"));
    }
    if let Some(limit) = &props.limit {
        lines.push(format!("Limited to: {limit}"));
    }
    let mods = |key: &str| item[key].as_array().cloned().unwrap_or_default();
    let (enchants, runes, implicits, explicits) = (mods("enchantMods"), mods("runeMods"), mods("implicitMods"), mods("explicitMods"));
    lines.push(format!("Implicits: {}", enchants.len() + runes.len() + implicits.len()));
    lines.extend(enchants.iter().map(|m| format!("{{enchant}}{}", mod_line(m))));
    lines.extend(runes.iter().map(|m| format!("{{enchant}}{{rune}}{}", mod_line(m))));
    lines.extend(implicits.iter().map(mod_line));
    lines.extend(explicits.iter().map(mod_line));
    if item["mirrored"].as_bool() == Some(true) {
        lines.push("Mirrored".into());
    }
    if item["doubleCorrupted"].as_bool() == Some(true) {
        lines.push("Twice Corrupted".into());
    } else if item["corrupted"].as_bool() == Some(true) {
        lines.push("Corrupted".into());
    }
    if item["sanctified"].as_bool() == Some(true) {
        lines.push("Sanctified".into());
    }
    lines.join("\n")
}

#[derive(Default)]
struct Properties {
    armour: Option<String>,
    evasion: Option<String>,
    energy_shield: Option<String>,
    quality: Option<String>,
    spirit: Option<String>,
    charm_slots: Option<String>,
    radius: Option<String>,
    limit: Option<String>,
}

impl Properties {
    fn read(item: &Json) -> Self {
        let mut props = Self::default();
        for property in item["properties"].as_array().into_iter().flatten() {
            let value = first_value(property);
            match escape_ggg_string(property["name"].as_str().unwrap_or("")).as_str() {
                "Armour" => props.armour = value,
                "Evasion Rating" => props.evasion = value,
                "Energy Shield" => props.energy_shield = value,
                // "+20%" -> "20".
                "Quality" => props.quality = value.map(|q| q.chars().skip(1).collect::<String>()).map(|q| q[..q.len().saturating_sub(1)].to_string()),
                "Spirit" => props.spirit = value,
                "Charm Slots" => props.charm_slots = value,
                "Radius" => props.radius = value,
                "Limited to" => props.limit = value,
                _ => {}
            }
        }
        props
    }
}

/// `property.values[1][1]`.
fn first_value(property: &Json) -> Option<String> {
    let v = &property["values"][0][0];
    v.as_str().map(str::to_string).or_else(|| v.as_f64().map(lua_number))
}

/// `processLine`: `{flag}` prefixes for the set flags, then the cleaned description.
fn mod_line(line: &Json) -> String {
    let flags: String = line["flags"].as_object().into_iter().flatten().filter(|(_, v)| v.as_bool() == Some(true)).map(|(k, _)| format!("{{{k}}}")).collect();
    let description = line.get("description").and_then(Json::as_str).or(line.as_str()).unwrap_or("");
    flags + &escape_ggg_string(description)
}

/// `escapeGGGString`: drops the trade site's `<tag>{...}` and `[link|text]` markup.
pub fn escape_ggg_string(text: &str) -> String {
    let text = lp::replace(text, "<[^>]+>{([^}]+)}", "%1");
    let text = lp::replace(&text, "%[([^|%]]+)%]", "%1");
    lp::replace(&text, "%[[^|]+|([^|]+)%]", "%1")
}

fn lua_number(v: f64) -> String {
    pob_core::lua_fmt::num_to_string(v)
}

#[cfg(test)]
mod tests;
