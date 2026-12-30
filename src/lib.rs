//! Horizon QoL: native Quality-of-Life mod for Horizon on `horizon-mod-api`.
//!
//! Included QoL features:
//! - **Tree Felling**: chop connected logs/stems upward from the base using an axe,
//!   preserving vanilla tool wear, enchantments, loot tables, XP, and spawn protection.
//!   Optional canopy check avoids felling log cabins.
//! - **Fast Leaf Decay**: non-persistent, unsupported leaves (`persistent = false`,
//!   `distance = 7`) decay rapidly after logs are broken via a budgeted per-tick flood fill.
//! - **Realistic Ore Veins**: reshapes naturally generated vanilla and modded ore blobs into
//!   sinuous, branching, intertwining veins while preserving original spawning Y-levels.

mod leaf_decay;
mod ore_veins;
mod ores;
mod settings;
mod tree;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::{
    self, BiomeModifierOperation, BiomeSelector, BlockDropsEvent, BreakBlockEvent, DimensionKey,
    EntityRef, Flow, GameMode, Hooks, HostSide, ItemStack, LevelHost, LevelLoadEvent, LevelRef,
    LevelTickPostEvent, PlayerRef, Registrar, RegistrationContext, ServerHost,
};

use crate::leaf_decay::LevelDecayQueue;
use crate::ore_veins::{OreVeinFeature, OreVeinsSharedState};
use crate::settings::RuntimeSettings;
use crate::tree::{
    MAX_HEIGHT, MAX_HORIZ_RADIUS, collect_tree_logs, has_natural_canopy, is_axe_item_id,
    is_leaf_block, is_natural_canopy_block, should_fell, tree_kind_for_block,
};

#[derive(Default)]
struct HorizonQol {
    busy: AtomicBool,
    active_felling: Mutex<Option<ActiveFelling>>,
    decay_queues: Mutex<HashMap<DimensionKey, LevelDecayQueue<EntityRef>>>,
    ore_veins: Arc<OreVeinsSharedState>,
}

struct ActiveFelling {
    breaker: EntityRef,
    positions: HashSet<[i32; 3]>,
    drops: Vec<ItemStack>,
    experience: u32,
}

struct BusyGuard<'a>(&'a AtomicBool);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

impl HorizonQol {
    fn enqueue_decay(
        &self,
        level: LevelRef,
        host: &dyn ServerHost,
        settings: RuntimeSettings,
        logs: &[[i32; 3]],
        breaker: Option<EntityRef>,
    ) {
        if !settings.fast_leaf_decay_enabled || logs.is_empty() {
            return;
        }
        let now_tick = level.game_time(host).unwrap_or(0);
        let dim = level.dimension();
        let mut queues = self.decay_queues.lock().unwrap();
        queues.entry(dim).or_default().enqueue_logs(
            now_tick,
            settings.decay_delay_ticks,
            settings.decay_radius,
            logs,
            breaker,
        );
    }
}

#[mod_api::horizon_mod]
impl Hooks for HorizonQol {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        settings::register_settings(registrar);
        registrar.register_feature_type(
            "ore_veins",
            Vec::new(),
            OreVeinFeature::new(self.ore_veins.clone()),
        );
        if let Err(error) = registrar.declare_biome_modifier_selecting(
            "ore_veins",
            BiomeSelector::everywhere(),
            BiomeModifierOperation::AddFeatures {
                features: vec!["horizon_qol:ore_veins".to_owned()],
                step: "underground_decoration".to_owned(),
            },
        ) {
            eprintln!("horizon_qol: ore_veins biome modifier not registered: {error:?}");
        }
    }

    fn level_load(&self, host: &mut dyn ServerHost, _event: &mut LevelLoadEvent<'_>) {
        let settings = RuntimeSettings::read(host);
        self.ore_veins.refresh_from_host(host, settings);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        // Our own `player.destroy_block` calls re-enter `break_block`; let them proceed normally.
        if self.busy.load(Ordering::Relaxed) {
            return Flow::Continue;
        }

        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let origin = event.pos;
        let Some(origin_block) = level.block(host, origin) else {
            return Flow::Continue;
        };

        let origin_id = origin_block.id(host);
        let is_log = tree_kind_for_block(&origin_id).is_some()
            || is_in_tag(host, origin_block, "minecraft:logs");
        if !is_log {
            return Flow::Continue;
        }

        let settings = RuntimeSettings::read(host);
        let breaker_entity = Some(EntityRef::from(player));

        if !settings.tree_felling_enabled
            || player.game_mode(host) != Some(GameMode::Survival)
            || !should_fell(
                player.is_secondary_use_active(host) == Some(true),
                settings.sneak_mode,
            )
        {
            self.enqueue_decay(level, host, settings, &[origin], breaker_entity);
            return Flow::Continue;
        }

        if settings.require_axe && !is_holding_axe(host, player) {
            self.enqueue_decay(level, host, settings, &[origin], breaker_entity);
            return Flow::Continue;
        }

        let Some(kind) = tree_kind_for_block(&origin_id) else {
            self.enqueue_decay(level, host, settings, &[origin], breaker_entity);
            return Flow::Continue;
        };

        let logs = collect_tree_logs(
            origin,
            settings.max_logs,
            MAX_HORIZ_RADIUS,
            MAX_HEIGHT,
            |pos| {
                level
                    .block(host, pos)
                    .is_some_and(|block| tree_kind_for_block(&block.id(host)) == Some(kind))
            },
        );

        if logs.len() <= 1 {
            self.enqueue_decay(level, host, settings, &[origin], breaker_entity);
            return Flow::Continue;
        }

        if settings.require_leaves {
            let has_canopy = has_natural_canopy(&logs, |pos| {
                let Some(block) = level.block(host, pos) else {
                    return false;
                };
                let id = block.id(host);
                if !is_natural_canopy_block(&id, kind) {
                    return false;
                }
                if is_leaf_block(&id) {
                    return level.block_property(host, pos, "persistent").as_deref()
                        != Some("true");
                }
                true
            });
            if !has_canopy {
                self.enqueue_decay(level, host, settings, &[origin], breaker_entity);
                return Flow::Continue;
            }
        }

        if self.busy.swap(true, Ordering::Relaxed) {
            return Flow::Continue;
        }
        let _guard = BusyGuard(&self.busy);

        if settings.merge_drops {
            let positions: HashSet<[i32; 3]> = logs.iter().copied().collect();
            *self.active_felling.lock().unwrap() = Some(ActiveFelling {
                breaker: EntityRef::from(player),
                positions,
                drops: Vec::new(),
                experience: 0,
            });
        }

        let mut broken_logs = Vec::with_capacity(logs.len());
        for pos in logs {
            // Stop cleanly if the player's axe broke mid-tree.
            if pos != origin && settings.require_axe && !is_holding_axe(host, player) {
                break;
            }
            let broken = player.destroy_block(host, pos, false);
            if pos == origin && !broken {
                let _ = self.active_felling.lock().unwrap().take();
                return Flow::Continue;
            }
            if broken {
                broken_logs.push(pos);
            }
        }

        if let Some(active) = self.active_felling.lock().unwrap().take() {
            for stack in merge_stacks(host, active.drops) {
                let _ = level.pop_resource(host, origin, stack);
            }
            if active.experience > 0 {
                let [x, y, z] = origin.map(|v| f64::from(v) + 0.5);
                level.award_experience(host, x, y, z, active.experience);
            }
        }

        self.enqueue_decay(level, host, settings, &broken_logs, breaker_entity);

        // The origin log was already broken by the loop above.
        Flow::Cancel
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if !self.busy.load(Ordering::Relaxed) {
            return Flow::Continue;
        }

        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let mut guard = self.active_felling.lock().unwrap();
        if let Some(active) = guard.as_mut()
            && event.breaker_entity == Some(active.breaker)
            && active.positions.contains(&pos)
        {
            active
                .drops
                .extend(event.drops.drain(..).map(|drop| drop.stack));
            active.experience = active
                .experience
                .saturating_add(std::mem::take(&mut event.experience));
        }

        Flow::Continue
    }

    fn level_tick_post(&self, side: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(mut host) = side else {
            return;
        };
        let level = event.level;
        let dim = level.dimension();

        // Take the queue briefly so host calls do not hold the mutex.
        let Some(mut queue) = self.decay_queues.lock().unwrap().remove(&dim) else {
            return;
        };

        let settings = RuntimeSettings::read(host);
        if !settings.fast_leaf_decay_enabled {
            return;
        }

        let now_tick = level.game_time(host).unwrap_or(0);
        let _removed = queue.tick(
            &mut host,
            now_tick,
            settings.decay_blocks_per_tick,
            |h, pos| is_ready_leaf(*h, level, pos),
            |h, pos, breaker| destroy_leaf(*h, level, pos, breaker),
        );

        if !queue.is_empty() {
            // Merge any remaining work into an entry that may have been added during the tick.
            let mut queues = self.decay_queues.lock().unwrap();
            match queues.get_mut(&dim) {
                Some(existing) => existing.merge_from(queue),
                None => {
                    queues.insert(dim, queue);
                }
            }
        }
    }
}

fn is_holding_axe(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let Some(selected_slot) = player.selected_slot(host) else {
        return false;
    };
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    slots
        .into_iter()
        .find(|(slot, _)| *slot as usize == selected_slot)
        .is_some_and(|(_, stack)| is_axe_item_id(&stack.item().id(host)))
}

fn is_in_tag(host: &dyn ServerHost, block: mod_api::BlockKey, tag: &str) -> bool {
    host.block_in_tag(block, tag) == Some(true)
}

fn is_ready_leaf(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    if !level.is_loaded(host, pos) {
        return false;
    }
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    let id = block.id(host);
    if !is_leaf_block(&id) && !is_in_tag(host, block, "minecraft:leaves") {
        return false;
    }
    level.block_property(host, pos, "persistent").as_deref() == Some("false")
        && level.block_property(host, pos, "distance").as_deref() == Some("7")
}

fn destroy_leaf(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    breaker: Option<EntityRef>,
) -> bool {
    if let Some(entity) = breaker
        && let Ok(Some(_)) =
            level.destroy_block_with_entity(host, pos, true, Some(entity), None, false)
    {
        return true;
    }
    matches!(
        level.destroy_block(host, pos, true, None, false),
        Ok(Some(_))
    )
}

/// Folds stackable drops together up to each item's maximum stack size, preserving order.
fn merge_stacks(host: &dyn ServerHost, stacks: Vec<ItemStack>) -> Vec<ItemStack> {
    let mut merged: Vec<ItemStack> = Vec::new();
    for mut stack in stacks {
        let max_stack = host.max_stack_size(stack.item()).unwrap_or(64);
        let mut remaining = stack.count();
        for existing in &mut merged {
            if remaining == 0 {
                break;
            }
            if existing.count() < max_stack && existing.is_stackable_with(&stack) {
                let move_count = (max_stack - existing.count()).min(remaining);
                if existing.set_count(existing.count() + move_count).is_ok() {
                    remaining -= move_count;
                }
            }
        }
        if remaining > 0 && (remaining == stack.count() || stack.set_count(remaining).is_ok()) {
            merged.push(stack);
        }
    }
    merged
}
