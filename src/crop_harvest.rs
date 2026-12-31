//! Right-click crop harvesting and auto-replanting with optional iron+ Hoe 3x3 AoE.

use mod_api::StateProperty;

/// Extracts the maximum integer `age` value from a block's state property definitions.
///
/// Returns `None` if the block has no `age` property, if its values are non-integer, or if the
/// maximum value is `0`.
pub fn max_age_from_properties(props: &[StateProperty]) -> Option<u32> {
    let age_prop = props.iter().find(|prop| prop.name == "age")?;
    let mut max_age = 0u32;
    let mut found = false;
    for value in &age_prop.values {
        if let Ok(parsed) = value.parse::<u32>() {
            max_age = max_age.max(parsed);
            found = true;
        }
    }
    if found && max_age > 0 {
        Some(max_age)
    } else {
        None
    }
}

/// Returns `true` for vanilla blocks that expose an `age` property but are not harvestable crops.
pub fn is_non_crop_age_block(block_id: &str) -> bool {
    let path = block_id.split(':').nth(1).unwrap_or(block_id);
    if matches!(
        block_id,
        "minecraft:fire"
            | "minecraft:soul_fire"
            | "minecraft:cactus"
            | "minecraft:sugar_cane"
            | "minecraft:bamboo"
            | "minecraft:bamboo_sapling"
            | "minecraft:kelp"
            | "minecraft:kelp_plant"
            | "minecraft:twisting_vines"
            | "minecraft:weeping_vines"
            | "minecraft:cave_vines"
            | "minecraft:chorus_flower"
            | "minecraft:frosted_ice"
            | "minecraft:sweet_berry_bush"
            | "minecraft:mangrove_propagule"
            | "minecraft:torchflower_crop"
            | "minecraft:pitcher_crop"
    ) {
        return true;
    }
    path == "stem" || path.ends_with("_stem") || path.ends_with("_sapling")
}

/// Returns `true` if a block at `(age, max_age)` should be harvested on right-click.
pub fn is_harvestable_crop(block_id: &str, in_crops_tag: bool, age: u32, max_age: u32) -> bool {
    if max_age == 0 || age < max_age {
        return false;
    }
    if in_crops_tag || matches!(block_id, "minecraft:nether_wart" | "minecraft:cocoa") {
        return true;
    }
    !is_non_crop_age_block(block_id)
}

/// Returns `true` if `item_id` qualifies for 3x3 AoE crop harvesting (iron, diamond, netherite,
/// or non-wooden/stone/golden modded hoes).
pub fn is_aoe_hoe(item_id: &str) -> bool {
    if matches!(
        item_id,
        "minecraft:iron_hoe" | "minecraft:diamond_hoe" | "minecraft:netherite_hoe"
    ) {
        return true;
    }
    let path = item_id.split(':').nth(1).unwrap_or(item_id);
    if !path.ends_with("_hoe") {
        return false;
    }
    !path.starts_with("wooden_") && !path.starts_with("stone_") && !path.starts_with("golden_")
}

/// Returns the target block positions to harvest: `[center]` for single harvest, or a 3x3
/// horizontal grid with `center` first when `aoe` is `true`.
pub fn harvest_positions(center: [i32; 3], aoe: bool) -> Vec<[i32; 3]> {
    if !aoe {
        return vec![center];
    }
    let mut positions = Vec::with_capacity(9);
    positions.push(center);
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            positions.push([center[0] + dx, center[1], center[2] + dz]);
        }
    }
    positions
}

/// Known seed/replant item IDs for vanilla crops.
pub fn expected_seed_item_id(crop_block_id: &str) -> Option<&'static str> {
    match crop_block_id {
        "minecraft:wheat" => Some("minecraft:wheat_seeds"),
        "minecraft:beetroots" => Some("minecraft:beetroot_seeds"),
        "minecraft:carrots" => Some("minecraft:carrot"),
        "minecraft:potatoes" => Some("minecraft:potato"),
        "minecraft:nether_wart" => Some("minecraft:nether_wart"),
        "minecraft:cocoa" => Some("minecraft:cocoa_beans"),
        _ => None,
    }
}

/// Finds the drop entry index containing a seed/item to deduct for replanting `crop_block_id`.
///
/// Matches the known vanilla seed item ID first, otherwise looks for a modded drop whose path
/// contains `seed` or equals the crop's block path.
pub fn deduct_seed_index(drops: &[(usize, &str, u32)], crop_block_id: &str) -> Option<usize> {
    if let Some(expected) = expected_seed_item_id(crop_block_id) {
        return drops
            .iter()
            .find(|(_, id, count)| *count > 0 && *id == expected)
            .map(|(idx, _, _)| *idx);
    }
    let crop_path = crop_block_id.split(':').nth(1).unwrap_or(crop_block_id);
    drops
        .iter()
        .find(|(_, id, count)| *count > 0 && id.split(':').nth(1).unwrap_or(id).contains("seed"))
        .or_else(|| {
            drops.iter().find(|(_, id, count)| {
                *count > 0 && id.split(':').nth(1).unwrap_or(id) == crop_path
            })
        })
        .map(|(idx, _, _)| *idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_max_age_from_state_properties() {
        let wheat = vec![StateProperty::new(
            "age".to_owned(),
            (0..=7).map(|v| v.to_string()).collect(),
        )];
        assert_eq!(max_age_from_properties(&wheat), Some(7));

        let no_age = vec![StateProperty::new(
            "lit".to_owned(),
            vec!["true".to_owned()],
        )];
        assert_eq!(max_age_from_properties(&no_age), None);
    }

    #[test]
    fn filters_crops_and_excludes_non_crops() {
        assert!(is_harvestable_crop("minecraft:wheat", true, 7, 7));
        assert!(!is_harvestable_crop("minecraft:wheat", true, 6, 7));
        assert!(is_harvestable_crop("minecraft:nether_wart", false, 3, 3));
        assert!(is_harvestable_crop("minecraft:cocoa", false, 2, 2));
        assert!(is_harvestable_crop("farmersdelight:tomatoes", false, 3, 3));
        assert!(!is_harvestable_crop("minecraft:fire", false, 15, 15));
        assert!(!is_harvestable_crop("minecraft:sugar_cane", false, 15, 15));
        assert!(!is_harvestable_crop("minecraft:oak_sapling", false, 1, 1));
        assert!(!is_harvestable_crop("minecraft:melon_stem", false, 7, 7));
        assert!(!is_harvestable_crop(
            "minecraft:torchflower_crop",
            false,
            2,
            2
        ));
    }

    #[test]
    fn identifies_aoe_hoes_and_positions() {
        assert!(!is_aoe_hoe("minecraft:wooden_hoe"));
        assert!(!is_aoe_hoe("minecraft:stone_hoe"));
        assert!(!is_aoe_hoe("minecraft:golden_hoe"));
        assert!(is_aoe_hoe("minecraft:iron_hoe"));
        assert!(is_aoe_hoe("minecraft:diamond_hoe"));
        assert!(is_aoe_hoe("minecraft:netherite_hoe"));
        assert!(is_aoe_hoe("mymod:mythril_hoe"));
        assert!(!is_aoe_hoe("minecraft:iron_shovel"));

        assert_eq!(harvest_positions([5, 64, 5], false), vec![[5, 64, 5]]);
        let aoe = harvest_positions([5, 64, 5], true);
        assert_eq!(aoe.len(), 9);
        assert_eq!(aoe[0], [5, 64, 5]);
    }

    #[test]
    fn selects_seed_drop_index_for_replant() {
        let wheat_drops = vec![(0, "minecraft:wheat", 1), (1, "minecraft:wheat_seeds", 2)];
        assert_eq!(deduct_seed_index(&wheat_drops, "minecraft:wheat"), Some(1));

        let modded_drops = vec![(0, "mod:rice", 3), (1, "mod:rice_seeds", 1)];
        assert_eq!(deduct_seed_index(&modded_drops, "mod:rice"), Some(1));

        let empty_seed = vec![(0, "minecraft:wheat", 1)];
        assert_eq!(deduct_seed_index(&empty_seed, "minecraft:wheat"), None);
    }
}
