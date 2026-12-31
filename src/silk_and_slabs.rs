//! Silk Touch extra drops (Budding Amethyst, Reinforced Deepslate, Spawners) and Single-Slab Breaking.

use std::sync::RwLock;

use mod_api::{Identifier, ItemDrop, ItemKey, ItemStack, ServerHost};

use crate::settings::RuntimeSettings;

pub const BUDDING_AMETHYST_ID: &str = "minecraft:budding_amethyst";
pub const REINFORCED_DEEPSLATE_ID: &str = "minecraft:reinforced_deepslate";
pub const SPAWNER_ID: &str = "minecraft:spawner";

/// Cached registry `ItemKey` handles for Silk Touch extras (used in `LevelHost`-only `block_drops`).
#[derive(Default)]
pub struct SilkExtrasCache {
    keys: RwLock<SilkExtrasKeys>,
}

#[derive(Default, Clone, Copy)]
struct SilkExtrasKeys {
    budding_amethyst: Option<ItemKey>,
    reinforced_deepslate: Option<ItemKey>,
    spawner: Option<ItemKey>,
}

impl SilkExtrasCache {
    /// Resolves and caches the `ItemKey` handles from `host`.
    pub fn refresh_from_host(&self, host: &dyn ServerHost) {
        let resolve = |id: &str| {
            Identifier::parse(id)
                .ok()
                .and_then(|ident| host.item_key(&ident))
        };
        let next = SilkExtrasKeys {
            budding_amethyst: resolve(BUDDING_AMETHYST_ID),
            reinforced_deepslate: resolve(REINFORCED_DEEPSLATE_ID),
            spawner: resolve(SPAWNER_ID),
        };
        if let Ok(mut guard) = self.keys.write() {
            *guard = next;
        }
    }

    /// Applies Silk Touch extra drop overrides when applicable.
    ///
    /// Returns `true` if `event.drops` was replaced.
    pub fn apply_to_drops(
        &self,
        block_id: &str,
        pos: [i32; 3],
        tool: &ItemStack,
        settings: RuntimeSettings,
        drops: &mut Vec<ItemDrop>,
        experience: &mut u32,
    ) -> bool {
        if !has_silk_touch(&tool.enchantments()) {
            return false;
        }
        let Ok(keys) = self.keys.read() else {
            return false;
        };
        let (target_key, zero_xp) = match block_id {
            BUDDING_AMETHYST_ID if settings.silk_budding_amethyst => (keys.budding_amethyst, false),
            REINFORCED_DEEPSLATE_ID if settings.silk_reinforced_deepslate => {
                (keys.reinforced_deepslate, false)
            }
            SPAWNER_ID if settings.silk_spawner => (keys.spawner, true),
            _ => return false,
        };
        let Some(item_key) = target_key else {
            return false;
        };
        if !drops.iter().any(|drop| drop.stack.item() == item_key)
            && let Some(stack) = ItemStack::new(item_key, 1)
        {
            let position = drops
                .first()
                .map(|d| d.position)
                .unwrap_or_else(|| pos.map(|v| f64::from(v) + 0.5));
            let velocity = drops.first().map(|d| d.velocity).unwrap_or([0.0, 0.1, 0.0]);
            let pickup_delay = drops.first().map(|d| d.pickup_delay).unwrap_or(10);
            let thrower = drops.first().and_then(|d| d.thrower);
            let mut drop = ItemDrop::new(stack, position, velocity, pickup_delay);
            drop.thrower = thrower;
            drops.clear();
            drops.push(drop);
            if zero_xp {
                *experience = 0;
            }
            return true;
        }
        if zero_xp {
            *experience = 0;
        }
        false
    }
}

/// Returns `true` if `enchantments` contains `minecraft:silk_touch` at level >= 1.
pub fn has_silk_touch(enchantments: &[(String, u32)]) -> bool {
    enchantments
        .iter()
        .any(|(id, level)| id == "minecraft:silk_touch" && *level > 0)
}

/// Half of a vertical double slab targeted by a player's look ray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlabHalf {
    Bottom,
    Top,
}

impl SlabHalf {
    /// Returns the block state `type` property value that should remain after breaking `self`.
    pub fn remaining_type(self) -> &'static str {
        match self {
            Self::Bottom => "top",
            Self::Top => "bottom",
        }
    }
}

/// Computes which half of the unit block at `block_pos` is hit by the ray from `eye_pos`
/// with Minecraft yaw and pitch (in degrees).
///
/// Falls back to [`SlabHalf::Top`] if the ray misses the unit AABB.
pub fn aimed_slab_half(
    eye_pos: [f64; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    block_pos: [i32; 3],
) -> SlabHalf {
    let yaw = f64::from(yaw_deg).to_radians();
    let pitch = f64::from(pitch_deg).to_radians();
    let cos_pitch = pitch.cos();
    let dir = [-yaw.sin() * cos_pitch, -pitch.sin(), yaw.cos() * cos_pitch];

    let bmin = block_pos.map(f64::from);
    let bmax = bmin.map(|v| v + 1.0);

    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;

    for i in 0..3 {
        if dir[i].abs() < 1e-9 {
            if eye_pos[i] < bmin[i] || eye_pos[i] > bmax[i] {
                return SlabHalf::Top;
            }
        } else {
            let inv = 1.0 / dir[i];
            let mut t1 = (bmin[i] - eye_pos[i]) * inv;
            let mut t2 = (bmax[i] - eye_pos[i]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return SlabHalf::Top;
            }
        }
    }

    let t_hit = if t_min >= 0.0 { t_min } else { t_max };
    if t_hit < 0.0 {
        return SlabHalf::Top;
    }

    let y_local = (eye_pos[1] + t_hit * dir[1]) - bmin[1];
    if y_local >= 0.5 {
        SlabHalf::Top
    } else {
        SlabHalf::Bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_silk_touch_enchantment() {
        assert!(has_silk_touch(&[("minecraft:silk_touch".into(), 1)]));
        assert!(!has_silk_touch(&[("minecraft:silk_touch".into(), 0)]));
        assert!(!has_silk_touch(&[("minecraft:fortune".into(), 3)]));
        assert!(!has_silk_touch(&[]));
    }

    #[test]
    fn raycasts_top_and_bottom_slab_halves() {
        let block = [0, 64, 0];
        // Looking south (+Z, yaw=0) straight at the lower half (y = 64.25).
        assert_eq!(
            aimed_slab_half([0.5, 64.25, -2.0], 0.0, 0.0, block),
            SlabHalf::Bottom
        );
        assert_eq!(SlabHalf::Bottom.remaining_type(), "top");

        // Looking south (+Z, yaw=0) straight at the upper half (y = 64.75).
        assert_eq!(
            aimed_slab_half([0.5, 64.75, -2.0], 0.0, 0.0, block),
            SlabHalf::Top
        );
        assert_eq!(SlabHalf::Top.remaining_type(), "bottom");

        // Looking straight down from above hits the top face (y_local = 1.0).
        assert_eq!(
            aimed_slab_half([0.5, 67.0, 0.5], 0.0, 90.0, block),
            SlabHalf::Top
        );

        // Looking straight up from below hits the bottom face (y_local = 0.0).
        assert_eq!(
            aimed_slab_half([0.5, 62.0, 0.5], 0.0, -90.0, block),
            SlabHalf::Bottom
        );
    }
}
