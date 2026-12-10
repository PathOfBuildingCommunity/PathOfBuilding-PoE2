//! `CopyAnointsAndAugments`: a new item takes the anoint and socketed augments of the
//! item it would replace.

use std::collections::BTreeMap;

use pob_build::sections::ItemSet;
use pob_items::{Item, ItemContext};

use super::runes::{is_socket_bound_rune, valid_runes_for_item};
use super::slots::set_slot_item;

pub fn is_anointable(item: &Item) -> bool {
    item.can_be_anointed || item.base.is_some_and(|b| b.item_type == "Amulet")
}

fn is_augmentable(item: &Item) -> bool {
    !item.sockets.is_empty() || item.base.and_then(|b| b.socket_limit).is_some_and(|l| l > 0.0)
}

pub fn copy_anoints_and_augments(ctx: &ItemContext, new_item: &mut Item, current: &BTreeMap<i64, Item>, set: &ItemSet, copy_augments: bool, overwrite: bool, source_slot: Option<&str>) {
    let Some(base) = new_item.base else { return };
    let is_weapon = base.tags.contains("onehand") || base.tags.contains("twohand");
    let is_shield = base.tags.contains("shield") || base.tags.contains("focus");
    let slot = source_slot.unwrap_or(if is_weapon {
        "Weapon 1"
    } else if is_shield {
        "Weapon 2"
    } else {
        base.item_type.as_str()
    });
    if new_item.name == "Tabula Rasa, Garment" {
        return;
    }
    let sel = set_slot_item(set, slot);
    if set.slot(slot).is_none() && !super::slots::BASE_SLOTS.contains(&slot) {
        return;
    }
    let Some(current) = current.get(&sel) else { return };
    let modifiable = !(new_item.corrupted || new_item.mirrored || new_item.sanctified);
    if is_anointable(new_item) && (new_item.enchant_mod_lines.is_empty() || overwrite) && sel > 0 && modifiable {
        new_item.enchant_mod_lines = current.enchant_mod_lines.clone();
    }
    let has_empty_sockets = new_item.runes.iter().all(|r| r == "None");
    let change_augments = copy_augments && is_augmentable(new_item) && (new_item.runes.is_empty() || has_empty_sockets || overwrite);
    let current_runes: Vec<&String> = current.runes.iter().filter(|r| *r != "None").collect();
    if change_augments && modifiable && new_item.sockets.len() < current.sockets.len() {
        let limit = base.socket_limit.unwrap_or(0.0) as usize;
        let needed = current.sockets.len().min(limit).saturating_sub(new_item.sockets.len());
        for _ in 0..needed {
            new_item.runes.push("None".into());
            new_item.sockets.push(new_item.sockets.len() + 1);
        }
        new_item.item_socket_count = new_item.sockets.len();
        new_item.update_runes(ctx);
    }
    if change_augments {
        let valid = valid_runes_for_item(new_item);
        let mut skipped = 0;
        for i in 0..new_item.sockets.len() {
            if new_item.runes.len() <= i {
                new_item.runes.push("None".into());
            }
            if is_socket_bound_rune(&new_item.runes[i], &valid) {
                skipped += 1;
                continue;
            }
            new_item.runes[i] = "None".into();
            if let Some(rune) = current_runes.get(i - skipped)
                && valid.iter().any(|v| &&v.name == rune)
            {
                new_item.runes[i] = (*rune).clone();
            }
        }
        new_item.update_runes(ctx);
    }
    new_item.build_and_parse_raw(ctx);
}
