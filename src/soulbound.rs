//! Soulbound enchantment (`horizon_qol:soulbound`) death-retention helpers.

use mod_api::{ItemDrop, ItemKey, ItemStack};

use crate::grindstone::{COMP_ENCHANTMENTS, write_enchantments_component};

/// Registry ID of the Soulbound enchantment.
pub const ENCHANTMENT_ID: &str = "horizon_qol:soulbound";

/// Returns the Soulbound level on `enchantments`, or `0` if absent.
pub fn soulbound_level(enchantments: &[(String, u32)]) -> u32 {
    enchantments
        .iter()
        .find_map(|(id, level)| (id == ENCHANTMENT_ID).then_some(*level))
        .unwrap_or(0)
}

/// Returns `enchantments` with Soulbound decremented by 1 (removed when it reaches 0).
pub fn decrement_soulbound(enchantments: &[(String, u32)]) -> Vec<(String, u32)> {
    let mut updated = Vec::with_capacity(enchantments.len());
    for (id, level) in enchantments {
        if id == ENCHANTMENT_ID {
            if *level > 1 {
                updated.push((id.clone(), level - 1));
            }
        } else {
            updated.push((id.clone(), *level));
        }
    }
    updated
}

/// Computes new item damage after applying `penalty_percent` of `max_damage`,
/// strictly capped below `max_damage` so the item never breaks on death.
pub fn compute_durability_after_penalty(
    current_damage: u32,
    max_damage: u32,
    penalty_percent: u32,
) -> u32 {
    if penalty_percent == 0 || max_damage <= 1 {
        return current_damage;
    }
    let penalty = max_damage
        .saturating_mul(penalty_percent.min(50))
        .saturating_div(100)
        .max(1);
    current_damage
        .saturating_add(penalty)
        .min(max_damage.saturating_sub(1))
}

/// Partitions `drops` into Soulbound stacks to restore on respawn and ordinary drops.
pub fn partition_soulbound_drops(
    drops: &mut Vec<ItemDrop>,
    decrement_level: bool,
    durability_penalty_percent: u32,
    mut max_damage_of: impl FnMut(ItemKey) -> Option<u32>,
) -> Vec<ItemStack> {
    let mut saved = Vec::new();
    let mut remaining = Vec::with_capacity(drops.len());

    for drop in drops.drain(..) {
        let enchants = drop.stack.enchantments();
        if soulbound_level(&enchants) == 0 {
            remaining.push(drop);
            continue;
        }
        let mut stack = drop.stack;
        if decrement_level {
            let next_enchants = decrement_soulbound(&enchants);
            let _ = write_enchantments_component(&mut stack, COMP_ENCHANTMENTS, &next_enchants);
        }
        if durability_penalty_percent > 0
            && let Some(max_damage) = max_damage_of(stack.item())
        {
            let next_damage = compute_durability_after_penalty(
                stack.damage(),
                max_damage,
                durability_penalty_percent,
            );
            if next_damage > stack.damage() {
                stack.set_damage(next_damage);
            }
        }
        saved.push(stack);
    }

    *drops = remaining;
    saved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_and_decrements_soulbound_levels() {
        let lvl1 = vec![
            ("minecraft:mending".to_owned(), 1),
            (ENCHANTMENT_ID.to_owned(), 1),
        ];
        assert_eq!(soulbound_level(&lvl1), 1);
        assert_eq!(
            decrement_soulbound(&lvl1),
            vec![("minecraft:mending".to_owned(), 1)]
        );

        let lvl3 = vec![(ENCHANTMENT_ID.to_owned(), 3)];
        assert_eq!(soulbound_level(&lvl3), 3);
        assert_eq!(
            decrement_soulbound(&lvl3),
            vec![(ENCHANTMENT_ID.to_owned(), 2)]
        );
    }

    #[test]
    fn computes_durability_penalty_never_breaking_item() {
        assert_eq!(compute_durability_after_penalty(10, 100, 0), 10);
        assert_eq!(compute_durability_after_penalty(10, 100, 10), 20);
        assert_eq!(compute_durability_after_penalty(95, 100, 10), 99);
        assert_eq!(compute_durability_after_penalty(0, 5, 10), 1);
        assert_eq!(compute_durability_after_penalty(0, 1, 50), 0);
    }
}
