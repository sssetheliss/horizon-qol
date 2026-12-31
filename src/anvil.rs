//! Anvil QoL: cap "Too Expensive!" cost, keep pure renames cheap, and cap prior-work penalty.

use mod_api::{Compound, ItemStack, Tag};

/// Vanilla component storing an item's prior-work repair cost penalty.
pub const COMP_REPAIR_COST: &str = "minecraft:repair_cost";

/// Returns `true` when an anvil operation is a pure rename (empty right input slot with a result).
pub fn is_pure_rename(right_is_empty: bool, has_output: bool, vanilla_xp_cost: i32) -> bool {
    right_is_empty && has_output && vanilla_xp_cost > 0
}

/// Computes the adjusted anvil XP level cost.
///
/// Always returns at least `1` because Horizon refuses taking anvil outputs when `xp_cost <= 0`.
pub fn adjust_anvil_cost(
    vanilla_cost: i32,
    pure_rename: bool,
    max_cost: i32,
    cheap_rename: bool,
) -> i32 {
    if pure_rename && cheap_rename {
        return 1;
    }
    let cap = max_cost.max(1);
    vanilla_cost.clamp(1, cap)
}

/// Reads `minecraft:repair_cost` from `stack` if explicitly overridden.
pub fn read_repair_cost(stack: &ItemStack) -> Option<i32> {
    let key = COMP_REPAIR_COST.into();
    match stack.components()?.as_nbt().get(&key) {
        Some(Tag::Int(cost)) => Some(*cost),
        _ => None,
    }
}

/// Caps `stack`'s `minecraft:repair_cost` component at `max_penalty`.
///
/// Removes the component override if `max_penalty <= 0`. Returns `true` if modified.
pub fn cap_repair_cost(stack: &mut ItemStack, max_penalty: i32) -> bool {
    let Some(current) = read_repair_cost(stack) else {
        return false;
    };
    let cap = max_penalty.max(0);
    if current <= cap {
        return false;
    }
    let mut patch = Compound::new();
    if cap == 0 {
        let removal = format!("!{COMP_REPAIR_COST}");
        patch.insert(removal.as_str().into(), Tag::Compound(Compound::new()));
    } else {
        patch.insert(COMP_REPAIR_COST.into(), Tag::Int(cap));
    }
    stack.apply_components(&patch).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_pure_rename() {
        assert!(is_pure_rename(true, true, 5));
        assert!(!is_pure_rename(false, true, 5));
        assert!(!is_pure_rename(true, false, 5));
        assert!(!is_pure_rename(true, true, 0));
    }

    #[test]
    fn adjusts_anvil_cost_with_floor_and_cap() {
        assert_eq!(adjust_anvil_cost(45, false, 39, true), 39);
        assert_eq!(adjust_anvil_cost(12, false, 39, true), 12);
        assert_eq!(adjust_anvil_cost(0, false, 39, true), 1);
        assert_eq!(adjust_anvil_cost(37, true, 39, true), 1);
        assert_eq!(adjust_anvil_cost(37, true, 39, false), 37);
        assert_eq!(adjust_anvil_cost(50, true, 25, false), 25);
        assert_eq!(adjust_anvil_cost(10, false, 0, false), 1);
    }
}
