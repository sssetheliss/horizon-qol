//! Auto-Smelt enchantment (`horizon_qol:auto_smelt`) and runtime smelting recipe cache.
//!
//! Recipes are loaded dynamically from `minecraft:smelting` via `RecipesHost::recipes_of_type`
//! so zero vanilla recipe tables are hardcoded and modded smelting recipes work automatically.

use std::collections::HashMap;
use std::sync::RwLock;

use mod_api::{Identifier, ItemDrop, ItemKey, ItemStack, ServerHost};

use crate::settings::RuntimeSettings;

/// Registry ID of the Auto-Smelt enchantment.
pub const ENCHANTMENT_ID: &str = "horizon_qol:auto_smelt";

/// Vanilla Silk Touch enchantment ID (mutually exclusive with Auto-Smelt).
pub const SILK_TOUCH_ID: &str = "minecraft:silk_touch";

/// Vanilla Fortune enchantment ID.
pub const FORTUNE_ID: &str = "minecraft:fortune";

/// Cached result of a `minecraft:smelting` recipe for a single input item.
#[derive(Debug, Clone)]
pub struct SmeltEntry {
    pub result_item: ItemKey,
    pub result_count: u32,
    pub max_stack: u32,
    pub experience: f32,
}

#[derive(Debug, Default)]
struct CacheInner {
    recipes: HashMap<ItemKey, SmeltEntry>,
    xp_remainder: f32,
}

/// Thread-safe cache of `minecraft:smelting` recipes refreshed on world load and `/reload`.
#[derive(Debug, Default)]
pub struct AutoSmeltCache {
    inner: RwLock<CacheInner>,
}

impl AutoSmeltCache {
    /// Rebuilds the smelting lookup map from the host's live recipe table.
    pub fn refresh_from_host(&self, host: &dyn ServerHost) {
        let mut recipes = HashMap::new();
        for recipe in host.recipes_of_type("minecraft:smelting").iter() {
            let Some(result) = recipe.results.first() else {
                continue;
            };
            let result_item = result.item();
            let result_count = result.count().max(1);
            let max_stack = host.max_stack_size(result_item).unwrap_or(64).max(1);
            let experience = recipe.experience.unwrap_or(0.0).max(0.0);

            for ingredient in &recipe.ingredients {
                // Skip non-simple predicates that cannot be matched by ItemKey alone.
                if ingredient.custom.is_some() || ingredient.rule.is_some() {
                    continue;
                }
                let entry = SmeltEntry {
                    result_item,
                    result_count,
                    max_stack,
                    experience,
                };
                for id_str in &ingredient.items {
                    if let Ok(id) = Identifier::parse(id_str)
                        && let Some(key) = host.item_key(&id)
                    {
                        recipes.entry(key).or_insert_with(|| entry.clone());
                    }
                }
            }
        }

        if let Ok(mut guard) = self.inner.write() {
            guard.recipes = recipes;
            guard.xp_remainder = 0.0;
        }
    }

    /// Smelts matching drops in place and returns whole XP points to add.
    pub fn apply_to_drops(
        &self,
        tool: &ItemStack,
        settings: RuntimeSettings,
        drops: &mut Vec<ItemDrop>,
    ) -> u32 {
        if !settings.auto_smelt_enabled {
            return 0;
        }
        let enchantments = tool.enchantments();
        if !should_auto_smelt(&enchantments) {
            return 0;
        }
        let has_fortune = enchantment_level(&enchantments, FORTUNE_ID) > 0;
        let cap_fortune = has_fortune && !settings.auto_smelt_respect_fortune;

        let Ok(mut guard) = self.inner.write() else {
            return 0;
        };
        if guard.recipes.is_empty() {
            return 0;
        }

        let mut new_drops = Vec::with_capacity(drops.len());
        let mut gained_xp: f32 = 0.0;
        let mut changed = false;

        for drop in drops.drain(..) {
            let input_item = drop.stack.item();
            let Some(entry) = guard.recipes.get(&input_item) else {
                new_drops.push(drop);
                continue;
            };

            let raw_count = drop.stack.count();
            let smelted_inputs = effective_smelt_count(raw_count, cap_fortune);
            let total_out = smelted_inputs.saturating_mul(entry.result_count);
            if total_out == 0 {
                new_drops.push(drop);
                continue;
            }

            let counts = split_stack_counts(total_out, entry.max_stack);
            let mut produced = Vec::with_capacity(counts.len());
            let mut ok = true;
            for count in counts {
                let Some(stack) = ItemStack::new(entry.result_item, count) else {
                    ok = false;
                    break;
                };
                produced.push(
                    ItemDrop::new(stack, drop.position, drop.velocity, drop.pickup_delay)
                        .with_thrower(drop.thrower)
                        .with_target(drop.target)
                        .with_no_gravity(drop.no_gravity)
                        .with_age(drop.age),
                );
            }

            if ok {
                changed = true;
                gained_xp += entry.experience * (smelted_inputs as f32);
                new_drops.extend(produced);
            } else {
                new_drops.push(drop);
            }
        }

        *drops = new_drops;

        if !changed || !settings.auto_smelt_award_xp || gained_xp <= 0.0 {
            return 0;
        }

        let (whole, rem) = accumulate_xp(guard.xp_remainder, gained_xp);
        guard.xp_remainder = rem;
        whole
    }
}

/// Returns the level of `target_id` in `enchantments`, or `0` if absent.
pub fn enchantment_level(enchantments: &[(String, u32)], target_id: &str) -> u32 {
    enchantments
        .iter()
        .find_map(|(id, level)| (id == target_id).then_some(*level))
        .unwrap_or(0)
}

/// Returns `true` if a tool with `enchantments` triggers Auto-Smelt (excludes Silk Touch).
pub fn should_auto_smelt(enchantments: &[(String, u32)]) -> bool {
    enchantment_level(enchantments, ENCHANTMENT_ID) > 0
        && enchantment_level(enchantments, SILK_TOUCH_ID) == 0
}

/// Returns how many input items are smelted from a drop stack of `count`.
pub fn effective_smelt_count(count: u32, cap_fortune: bool) -> u32 {
    if cap_fortune { count.min(1) } else { count }
}

/// Splits `total` into stack sizes of at most `max_stack` (preserving non-empty stacks).
pub fn split_stack_counts(mut total: u32, max_stack: u32) -> Vec<u32> {
    let cap = max_stack.max(1);
    let mut out = Vec::new();
    while total > 0 {
        let take = total.min(cap);
        out.push(take);
        total -= take;
    }
    out
}

/// Accumulates fractional smelting XP, returning `(whole_points, new_remainder)`.
pub fn accumulate_xp(remainder: f32, gained: f32) -> (u32, f32) {
    let safe_rem = if remainder.is_finite() && remainder > 0.0 {
        remainder
    } else {
        0.0
    };
    let safe_gain = if gained.is_finite() && gained > 0.0 {
        gained
    } else {
        0.0
    };
    let total = safe_rem + safe_gain;
    let whole = total.floor();
    let new_rem = (total - whole).clamp(0.0, 0.999_999);
    (whole as u32, new_rem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_auto_smelt_and_silk_touch_exclusion() {
        assert!(!should_auto_smelt(&[]));
        assert!(!should_auto_smelt(&[(
            "minecraft:efficiency".to_owned(),
            5
        )]));
        assert!(should_auto_smelt(&[(ENCHANTMENT_ID.to_owned(), 1)]));
        assert!(should_auto_smelt(&[
            (ENCHANTMENT_ID.to_owned(), 1),
            (FORTUNE_ID.to_owned(), 3),
        ]));
        assert!(!should_auto_smelt(&[
            (ENCHANTMENT_ID.to_owned(), 1),
            (SILK_TOUCH_ID.to_owned(), 1),
        ]));
    }

    #[test]
    fn respects_fortune_cap_option() {
        assert_eq!(effective_smelt_count(4, false), 4);
        assert_eq!(effective_smelt_count(4, true), 1);
        assert_eq!(effective_smelt_count(0, true), 0);
    }

    #[test]
    fn splits_large_smelted_stacks() {
        assert_eq!(split_stack_counts(0, 64), Vec::<u32>::new());
        assert_eq!(split_stack_counts(12, 64), vec![12]);
        assert_eq!(split_stack_counts(130, 64), vec![64, 64, 2]);
        assert_eq!(split_stack_counts(5, 1), vec![1, 1, 1, 1, 1]);
    }

    #[test]
    fn accumulates_fractional_smelting_xp() {
        let mut rem = 0.0;
        let mut total = 0;
        for _ in 0..10 {
            let (whole, next_rem) = accumulate_xp(rem, 0.1);
            total += whole;
            rem = next_rem;
        }
        assert!(total >= 1 || rem > 0.99);
        assert_eq!(accumulate_xp(0.6, 0.7).0, 1);
        assert!((accumulate_xp(0.6, 0.7).1 - 0.3).abs() < 1e-5);
        assert_eq!(accumulate_xp(f32::NAN, 1.5), (1, 0.5));
    }
}
