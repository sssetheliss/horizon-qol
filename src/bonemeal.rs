//! Expanded bonemeal parity helpers (sugar cane, cactus, nether wart, small flowers, lily pad).

use mod_api::ItemStack;

/// Target categories supported by Expanded Bonemeal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonemealTarget {
    /// Vertical column plants (`minecraft:sugar_cane`, `minecraft:cactus`).
    ColumnPlant,
    /// `minecraft:nether_wart` (`age` 0..=3).
    NetherWart,
    /// Small flowers (`#minecraft:small_flowers`) or `minecraft:lily_pad`.
    ReplicableFlower,
}

/// Toggles controlling which extra bonemeal targets are enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BonemealPolicy {
    pub enabled: bool,
    pub sugar_cane: bool,
    pub cactus: bool,
    pub nether_wart: bool,
    pub replicate_flowers: bool,
    pub max_column_height: u32,
}

/// Classifies a block ID into an expanded bonemeal target when enabled.
pub fn classify_bonemeal_target(
    block_id: &str,
    in_small_flowers_tag: bool,
    policy: BonemealPolicy,
) -> Option<BonemealTarget> {
    if !policy.enabled {
        return None;
    }
    match block_id {
        "minecraft:sugar_cane" if policy.sugar_cane => Some(BonemealTarget::ColumnPlant),
        "minecraft:cactus" if policy.cactus => Some(BonemealTarget::ColumnPlant),
        "minecraft:nether_wart" if policy.nether_wart => Some(BonemealTarget::NetherWart),
        "minecraft:lily_pad" if policy.replicate_flowers => Some(BonemealTarget::ReplicableFlower),
        _ if policy.replicate_flowers && in_small_flowers_tag => {
            Some(BonemealTarget::ReplicableFlower)
        }
        _ => None,
    }
}

/// Returns whether a column plant may grow one block taller above its current top.
pub fn can_grow_column(current_height: u32, max_height: u32, above_is_air: bool) -> bool {
    above_is_air && current_height > 0 && current_height < max_height
}

/// Returns the next `age` value for Nether Wart (`0..=3`), or `None` if already mature.
pub fn next_nether_wart_age(current_age: u32) -> Option<u32> {
    if current_age >= 3 {
        None
    } else {
        Some(current_age + 1)
    }
}

/// Consumes one bonemeal from `stack` unless the user is in Creative mode.
pub fn consume_bonemeal(stack: &mut Option<ItemStack>, is_creative: bool) {
    if is_creative {
        return;
    }
    let Some(current) = stack.as_mut() else {
        return;
    };
    let count = current.count();
    if count <= 1 {
        *stack = None;
    } else {
        let _ = current.set_count(count - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_policy() -> BonemealPolicy {
        BonemealPolicy {
            enabled: true,
            sugar_cane: true,
            cactus: true,
            nether_wart: true,
            replicate_flowers: true,
            max_column_height: 3,
        }
    }

    #[test]
    fn classifies_enabled_and_disabled_targets() {
        let p = default_policy();
        assert_eq!(
            classify_bonemeal_target("minecraft:sugar_cane", false, p),
            Some(BonemealTarget::ColumnPlant)
        );
        assert_eq!(
            classify_bonemeal_target("minecraft:cactus", false, p),
            Some(BonemealTarget::ColumnPlant)
        );
        assert_eq!(
            classify_bonemeal_target("minecraft:nether_wart", false, p),
            Some(BonemealTarget::NetherWart)
        );
        assert_eq!(
            classify_bonemeal_target("minecraft:lily_pad", false, p),
            Some(BonemealTarget::ReplicableFlower)
        );
        assert_eq!(
            classify_bonemeal_target("minecraft:poppy", true, p),
            Some(BonemealTarget::ReplicableFlower)
        );
        assert_eq!(classify_bonemeal_target("minecraft:stone", false, p), None);

        let disabled = BonemealPolicy {
            enabled: false,
            ..p
        };
        assert_eq!(
            classify_bonemeal_target("minecraft:sugar_cane", false, disabled),
            None
        );

        let no_flowers = BonemealPolicy {
            replicate_flowers: false,
            ..p
        };
        assert_eq!(
            classify_bonemeal_target("minecraft:poppy", true, no_flowers),
            None
        );
    }

    #[test]
    fn validates_column_growth_and_nether_wart_age() {
        assert!(can_grow_column(1, 3, true));
        assert!(can_grow_column(2, 3, true));
        assert!(!can_grow_column(3, 3, true));
        assert!(!can_grow_column(1, 3, false));
        assert!(!can_grow_column(0, 3, true));

        assert_eq!(next_nether_wart_age(0), Some(1));
        assert_eq!(next_nether_wart_age(2), Some(3));
        assert_eq!(next_nether_wart_age(3), None);
    }
}
