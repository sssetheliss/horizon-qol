//! Server-side auto-hotbar refill for depleted blocks/food and broken tools.

/// Snapshot of a main-inventory slot (`9..36`) used for pure refill selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotSnapshot {
    pub item_id: String,
    pub count: u32,
    pub damage: u32,
    pub max_damage: u32,
}

impl SlotSnapshot {
    pub fn remaining_durability(&self) -> u32 {
        self.max_damage.saturating_sub(self.damage)
    }
}

/// Per-player hotbar snapshot and suppression state.
#[derive(Debug, Clone, Default)]
pub struct PlayerRefillState {
    pub last_hotbar: [Option<(String, u32)>; 9],
    pub last_selected_slot: Option<usize>,
    pub container_open: bool,
    pub last_toss_tick: Option<i64>,
}

/// Classifies an item ID into a broad tool/weapon family for fallback broken-tool replacement.
pub fn tool_class(item_id: &str) -> Option<&'static str> {
    let path = item_id.split(':').nth(1).unwrap_or(item_id);
    if path.ends_with("_pickaxe") {
        Some("pickaxe")
    } else if path.ends_with("_axe") {
        Some("axe")
    } else if path.ends_with("_shovel") {
        Some("shovel")
    } else if path.ends_with("_hoe") {
        Some("hoe")
    } else if path.ends_with("_sword") {
        Some("sword")
    } else {
        match path {
            "shears" => Some("shears"),
            "bow" => Some("bow"),
            "crossbow" => Some("crossbow"),
            "fishing_rod" => Some("fishing_rod"),
            "flint_and_steel" => Some("flint_and_steel"),
            "shield" => Some("shield"),
            _ => None,
        }
    }
}

/// Finds the best replacement slot in `main_inv` (slots `9..36`).
///
/// - When `match_tool_class` is `false` (blocks/food): matches exact `item_id`, preferring the
///   largest stack.
/// - When `match_tool_class` is `true` (broken tools): prefers exact `item_id` over same
///   [`tool_class`], breaking ties by highest remaining durability.
pub fn find_refill_slot(
    main_inv: &[(u32, SlotSnapshot)],
    depleted_item_id: &str,
    match_tool_class: bool,
) -> Option<u32> {
    if !match_tool_class {
        return main_inv
            .iter()
            .filter(|(slot, snap)| {
                (9..36).contains(slot) && snap.count > 0 && snap.item_id == depleted_item_id
            })
            .max_by_key(|(_, snap)| snap.count)
            .map(|(slot, _)| *slot);
    }

    let wanted_class = tool_class(depleted_item_id);
    main_inv
        .iter()
        .filter(|(slot, snap)| {
            if !(9..36).contains(slot) || snap.count == 0 {
                return false;
            }
            if snap.item_id == depleted_item_id {
                return true;
            }
            wanted_class.is_some() && tool_class(&snap.item_id) == wanted_class
        })
        .max_by_key(|(_, snap)| {
            let exact = u8::from(snap.item_id == depleted_item_id);
            (exact, snap.remaining_durability(), snap.count)
        })
        .map(|(slot, _)| *slot)
}

/// Detects whether the selected hotbar slot just depleted from count `1` to empty.
///
/// Suppresses refills when a container is open, within 2 ticks of an item toss, or when the
/// player changed their selected slot.
pub fn detect_depleted_item(
    prev: &PlayerRefillState,
    current_hotbar: &[Option<(String, u32)>; 9],
    selected_slot: usize,
    now_tick: i64,
    menu_open: bool,
) -> Option<String> {
    if selected_slot >= 9 || prev.container_open || menu_open {
        return None;
    }
    if let Some(toss_tick) = prev.last_toss_tick
        && now_tick.saturating_sub(toss_tick) <= 2
    {
        return None;
    }
    if prev.last_selected_slot != Some(selected_slot) {
        return None;
    }
    let Some((prev_id, prev_count)) = &prev.last_hotbar[selected_slot] else {
        return None;
    };
    if *prev_count == 1 && current_hotbar[selected_slot].is_none() {
        Some(prev_id.clone())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(item_id: &str, count: u32, damage: u32, max_damage: u32) -> SlotSnapshot {
        SlotSnapshot {
            item_id: item_id.to_owned(),
            count,
            damage,
            max_damage,
        }
    }

    #[test]
    fn picks_largest_exact_stack_for_blocks_and_food() {
        let inv = vec![
            (3, snap("minecraft:cobblestone", 64, 0, 0)), // hotbar ignored
            (10, snap("minecraft:cobblestone", 12, 0, 0)),
            (15, snap("minecraft:cobblestone", 48, 0, 0)),
            (20, snap("minecraft:dirt", 64, 0, 0)),
        ];
        assert_eq!(
            find_refill_slot(&inv, "minecraft:cobblestone", false),
            Some(15)
        );
        assert_eq!(find_refill_slot(&inv, "minecraft:stone", false), None);
    }

    #[test]
    fn picks_exact_tool_then_same_class_by_durability() {
        let inv = vec![
            (9, snap("minecraft:iron_pickaxe", 1, 0, 250)),
            (10, snap("minecraft:diamond_pickaxe", 1, 1000, 1561)),
            (11, snap("minecraft:diamond_pickaxe", 1, 100, 1561)),
        ];
        assert_eq!(
            find_refill_slot(&inv, "minecraft:diamond_pickaxe", true),
            Some(11)
        );
        assert_eq!(
            find_refill_slot(&inv, "minecraft:netherite_pickaxe", true),
            Some(11)
        );
        assert_eq!(find_refill_slot(&inv, "minecraft:diamond_axe", true), None);
    }

    #[test]
    fn detects_depletion_and_respects_suppressions() {
        let mut prev = PlayerRefillState {
            last_selected_slot: Some(0),
            ..Default::default()
        };
        prev.last_hotbar[0] = Some(("minecraft:bread".to_owned(), 1));
        let empty: [Option<(String, u32)>; 9] = Default::default();

        assert_eq!(
            detect_depleted_item(&prev, &empty, 0, 100, false),
            Some("minecraft:bread".to_owned())
        );
        // Changed selected slot -> no refill.
        assert_eq!(detect_depleted_item(&prev, &empty, 1, 100, false), None);
        // Menu open -> no refill.
        assert_eq!(detect_depleted_item(&prev, &empty, 0, 100, true), None);
        // Tracked container open -> no refill.
        prev.container_open = true;
        assert_eq!(detect_depleted_item(&prev, &empty, 0, 100, false), None);
        prev.container_open = false;
        // Recent toss -> no refill.
        prev.last_toss_tick = Some(99);
        assert_eq!(detect_depleted_item(&prev, &empty, 0, 100, false), None);
        assert_eq!(
            detect_depleted_item(&prev, &empty, 0, 103, false),
            Some("minecraft:bread".to_owned())
        );
    }
}
