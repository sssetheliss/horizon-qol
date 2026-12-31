//! Pure sapling/fungus mapping, trunk-base detection, and valid-soil checks for auto-replanting.

use std::collections::BTreeSet;

/// Maps a vanilla or modded log/stem block ID to its corresponding sapling/propagule/fungus block ID.
pub fn sapling_block_id_for_log(log_id: &str) -> Option<String> {
    let vanilla = match log_id {
        "minecraft:oak_log" => Some("minecraft:oak_sapling"),
        "minecraft:spruce_log" => Some("minecraft:spruce_sapling"),
        "minecraft:birch_log" => Some("minecraft:birch_sapling"),
        "minecraft:jungle_log" => Some("minecraft:jungle_sapling"),
        "minecraft:acacia_log" => Some("minecraft:acacia_sapling"),
        "minecraft:dark_oak_log" => Some("minecraft:dark_oak_sapling"),
        "minecraft:mangrove_log" => Some("minecraft:mangrove_propagule"),
        "minecraft:cherry_log" => Some("minecraft:cherry_sapling"),
        "minecraft:pale_oak_log" => Some("minecraft:pale_oak_sapling"),
        "minecraft:crimson_stem" => Some("minecraft:crimson_fungus"),
        "minecraft:warped_stem" => Some("minecraft:warped_fungus"),
        _ => None,
    };
    if let Some(id) = vanilla {
        return Some(id.to_owned());
    }

    let (ns, path) = log_id.split_once(':')?;
    if path.starts_with("stripped_") {
        return None;
    }
    if let Some(stem) = path.strip_suffix("_log") {
        if stem.is_empty() {
            return None;
        }
        return Some(format!("{ns}:{stem}_sapling"));
    }
    if let Some(stem) = path.strip_suffix("_stem") {
        if stem.is_empty() {
            return None;
        }
        return Some(format!("{ns}:{stem}_fungus"));
    }
    None
}

/// Returns `true` if `item_id` (or its tag membership) is a sapling, propagule, or fungus
/// eligible for despawn-to-plant auto-replanting.
pub fn is_plantable_sapling_id(item_id: &str, in_saplings_tag: bool) -> bool {
    in_saplings_tag
        || item_id.ends_with("_sapling")
        || matches!(
            item_id,
            "minecraft:mangrove_propagule"
                | "minecraft:crimson_fungus"
                | "minecraft:warped_fungus"
                | "minecraft:azalea"
                | "minecraft:flowering_azalea"
        )
}

/// Returns `true` if `soil_id` (plus tag checks) can support planting `sapling_id`.
pub fn is_valid_soil_for_sapling(
    sapling_id: &str,
    soil_id: &str,
    soil_in_dirt_tag: bool,
    soil_in_nylium_tag: bool,
) -> bool {
    if sapling_id.ends_with("_fungus") {
        return soil_in_nylium_tag
            || matches!(
                soil_id,
                "minecraft:crimson_nylium"
                    | "minecraft:warped_nylium"
                    | "minecraft:netherrack"
                    | "minecraft:soul_soil"
                    | "minecraft:mycelium"
                    | "minecraft:podzol"
            );
    }
    if sapling_id == "minecraft:mangrove_propagule" {
        return soil_in_dirt_tag
            || matches!(
                soil_id,
                "minecraft:moss_block" | "minecraft:mud" | "minecraft:clay"
            );
    }
    soil_in_dirt_tag
        || matches!(
            soil_id,
            "minecraft:moss_block"
                | "minecraft:grass_block"
                | "minecraft:dirt"
                | "minecraft:coarse_dirt"
                | "minecraft:podzol"
                | "minecraft:rooted_dirt"
                | "minecraft:mycelium"
                | "minecraft:mud"
        )
}

/// Returns sorted, unique felled trunk base positions matching `origin_y`.
///
/// Supports both 1x1 trees (single position) and 2x2 mega-trees (up to 4 positions).
pub fn find_base_positions(broken_logs: &[[i32; 3]], origin_y: i32) -> Vec<[i32; 3]> {
    let mut bases = BTreeSet::new();
    for &pos in broken_logs {
        if pos[1] == origin_y {
            bases.insert(pos);
        }
    }
    bases.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_vanilla_and_modded_logs_to_saplings() {
        assert_eq!(
            sapling_block_id_for_log("minecraft:oak_log").as_deref(),
            Some("minecraft:oak_sapling")
        );
        assert_eq!(
            sapling_block_id_for_log("minecraft:mangrove_log").as_deref(),
            Some("minecraft:mangrove_propagule")
        );
        assert_eq!(
            sapling_block_id_for_log("minecraft:crimson_stem").as_deref(),
            Some("minecraft:crimson_fungus")
        );
        assert_eq!(
            sapling_block_id_for_log("regions_unexplored:redwood_log").as_deref(),
            Some("regions_unexplored:redwood_sapling")
        );
        assert_eq!(
            sapling_block_id_for_log("mymod:glow_stem").as_deref(),
            Some("mymod:glow_fungus")
        );
        assert_eq!(sapling_block_id_for_log("mymod:stripped_redwood_log"), None);
        assert_eq!(sapling_block_id_for_log("minecraft:oak_planks"), None);
    }

    #[test]
    fn validates_soil_by_sapling_type() {
        assert!(is_valid_soil_for_sapling(
            "minecraft:oak_sapling",
            "minecraft:grass_block",
            true,
            false
        ));
        assert!(!is_valid_soil_for_sapling(
            "minecraft:oak_sapling",
            "minecraft:stone",
            false,
            false
        ));
        assert!(is_valid_soil_for_sapling(
            "minecraft:mangrove_propagule",
            "minecraft:mud",
            false,
            false
        ));
        assert!(is_valid_soil_for_sapling(
            "minecraft:crimson_fungus",
            "minecraft:crimson_nylium",
            false,
            true
        ));
        assert!(is_valid_soil_for_sapling(
            "minecraft:warped_fungus",
            "minecraft:netherrack",
            false,
            false
        ));
        assert!(!is_valid_soil_for_sapling(
            "minecraft:crimson_fungus",
            "minecraft:sand",
            false,
            false
        ));
    }

    #[test]
    fn detects_1x1_and_2x2_bases_uniquely() {
        let broken = [
            [1, 64, 0],
            [0, 64, 0],
            [0, 65, 0],
            [1, 64, 1],
            [0, 64, 1],
            [0, 64, 0],
        ];
        assert_eq!(
            find_base_positions(&broken, 64),
            vec![[0, 64, 0], [0, 64, 1], [1, 64, 0], [1, 64, 1]]
        );
    }

    #[test]
    fn identifies_plantable_saplings() {
        assert!(is_plantable_sapling_id("minecraft:oak_sapling", true));
        assert!(is_plantable_sapling_id("mod:pine_sapling", false));
        assert!(is_plantable_sapling_id(
            "minecraft:mangrove_propagule",
            false
        ));
        assert!(is_plantable_sapling_id("minecraft:crimson_fungus", false));
        assert!(!is_plantable_sapling_id("minecraft:stick", false));
    }
}
