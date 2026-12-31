//! Horizon QoL: native Quality-of-Life mod for Horizon on `horizon-mod-api`.
//!
//! Included QoL features:
//! - **Tree Felling**: chop connected logs/stems upward from the base using an axe,
//!   preserving vanilla tool wear, enchantments, loot tables, XP, and spawn protection.
//!   Optional canopy check avoids felling log cabins.
//! - **Fast Leaf Decay**: non-persistent, unsupported leaves (`persistent = false`,
//!   `distance = 7`) decay rapidly after logs are broken via a budgeted per-tick flood fill.
//! - **Vein Mining Enchantment**: pickaxes enchanted with `horizon_qol:vein_mining` (I–V)
//!   break connected same-family ore blocks while strictly respecting pickaxe mining levels.
//! - **Realistic Ore Veins**: reshapes naturally generated vanilla and modded ore blobs into
//!   sinuous, branching, intertwining veins while preserving original spawning Y-levels.

mod anvil;
mod auto_smelt;
mod bonemeal;
mod crop_harvest;
mod death_recovery;
mod farmland;
mod grindstone;
mod hotbar_refill;
mod interactions;
mod leaf_decay;
mod mob_griefing;
mod ore_veins;
mod ores;
mod pet_protection;
mod replant;
mod settings;
mod silk_and_slabs;
mod sleep_phantoms;
mod soulbound;
mod tree;
mod vein_mining;
mod xp_mending;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use mod_api::{
    self, AnvilUpdateEvent, AttackEntityEvent, BiomeModifierOperation, BiomeSelector,
    BlockDropsEvent, BlockKey, BlockState, BonemealEvent, BreakBlockEvent, Compound, DimensionKey,
    EntityInteractEvent, EntityMobGriefingEvent, EntityRef, EquipmentSlot, ExperienceOrbMergeEvent,
    FarmlandTrampleEvent, Flow, GameMode, GrindstonePlaceEvent, GrindstoneTakeEvent, Hand, Hooks,
    Host, HostBlockStates, HostSide, Identifier, InteractionResult, ItemExpireEvent, ItemKey,
    ItemStack, ItemTossEvent, LevelHost, LevelLoadEvent, LevelRef, LevelTickPostEvent,
    LivingDropsEvent, LoopContext, PhantomSpawnResult, PlayerContainerCloseEvent,
    PlayerContainerOpenEvent, PlayerDestroyItemEvent, PlayerDiedEvent, PlayerInventoryChangedEvent,
    PlayerItemMendEvent, PlayerLoggedOutEvent, PlayerRef, PlayerRespawnedEvent,
    PlayerSpawnPhantomsEvent, Registrar, RegistrationContext, RightClickBlockEvent, ServerHost,
    SleepersNeededEvent, Tag, TagsUpdatedEvent, Text,
};

use crate::anvil::{COMP_REPAIR_COST, adjust_anvil_cost, cap_repair_cost, is_pure_rename};
use crate::auto_smelt::AutoSmeltCache;
use crate::bonemeal::{
    BonemealPolicy, BonemealTarget, can_grow_column, classify_bonemeal_target, consume_bonemeal,
    next_nether_wart_age,
};
use crate::crop_harvest::{
    deduct_seed_index, harvest_positions, is_aoe_hoe, is_harvestable_crop, max_age_from_properties,
};
use crate::death_recovery::{apply_to_death_drops, format_death_message};
use crate::farmland::{FarmlandPolicy, feather_falling_level_from_boots, should_cancel_trample};
use crate::grindstone::{
    BOOK_ITEM_ID, COMP_ENCHANTMENTS, COMP_STORED_ENCHANTMENTS, ENCHANTED_BOOK_ITEM_ID,
    decrement_book_stack, read_stack_enchantments, split_enchantments,
    write_enchantments_component,
};
use crate::hotbar_refill::{
    PlayerRefillState, SlotSnapshot, detect_depleted_item, find_refill_slot,
};
use crate::interactions::{
    adjacent_fence_gate_offsets, adjacent_trapdoor_offsets, double_door_partner_offset,
    extract_filled_item_frame_facing, inverted_open, is_sign_edit_item, is_syncable_door,
    is_syncable_trapdoor, is_wall_sign_or_banner, item_frame_host_offset, opposite_hinge,
    same_gate_axis, wall_attached_host_offset,
};
use crate::leaf_decay::LevelDecayQueue;
use crate::mob_griefing::{MobGriefingPolicy, should_prevent_griefing};
use crate::ore_veins::{OreVeinFeature, OreVeinsSharedState};
use crate::ores::{
    TAG_C_ORES, TAG_CUSTOM_ORES, TAG_FORGE_ORES, TAG_ORE_BLACKLIST, VANILLA_ORE_TAGS,
    is_ore_id_fallback, is_pickaxe_item_id, ore_family_from_block_id, ore_family_from_tags,
};
use crate::pet_protection::{PetProtectionPolicy, should_cancel_attack};
use crate::replant::{
    find_base_positions, is_plantable_sapling_id, is_valid_soil_for_sapling,
    sapling_block_id_for_log,
};
use crate::settings::RuntimeSettings;
use crate::silk_and_slabs::{SilkExtrasCache, aimed_slab_half};
use crate::sleep_phantoms::{compute_sleepers_needed, evaluate_phantom_spawn};
use crate::soulbound::partition_soulbound_drops;
use crate::tree::{
    MAX_HEIGHT, MAX_HORIZ_RADIUS, TreeSpecies, block_matches_species, collect_tree_logs,
    has_natural_canopy, is_axe_item_id, is_leaf_block, is_natural_canopy_block, should_fell,
    tree_species_for_block,
};
use crate::vein_mining::{
    MAX_VEIN_SEARCH_RADIUS, collect_vein_ores, max_ores_for_level, vein_mining_level,
};
use crate::xp_mending::{
    compute_clumped_orb, level_and_remainder_from_total, scale_mending_repair, spendable_xp,
};

#[derive(Default)]
struct HorizonQol {
    busy: AtomicBool,
    active_bulk_break: Mutex<Option<ActiveBulkBreak>>,
    decay_queues: Mutex<HashMap<DimensionKey, LevelDecayQueue<EntityRef>>>,
    ore_veins: Arc<OreVeinsSharedState>,
    auto_smelt: AutoSmeltCache,
    silk_extras: SilkExtrasCache,
    cached_settings: RwLock<RuntimeSettings>,
    soulbound_pending: Mutex<HashMap<u128, Vec<ItemStack>>>,
    player_feather_falling: RwLock<HashMap<u32, u32>>,
    player_entity_ids: Mutex<HashMap<u128, u32>>,
    refill_states: Mutex<HashMap<u128, PlayerRefillState>>,
    refill_busy: AtomicBool,
}

struct ActiveBulkBreak {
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
    fn refresh_settings(&self, host: &dyn ServerHost) -> RuntimeSettings {
        let settings = RuntimeSettings::read(host);
        if let Ok(mut guard) = self.cached_settings.write() {
            *guard = settings;
        }
        settings
    }

    fn read_cached_settings(&self) -> RuntimeSettings {
        self.cached_settings
            .read()
            .map(|guard| *guard)
            .unwrap_or_default()
    }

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

    fn flush_bulk_break(&self, host: &mut dyn ServerHost, level: LevelRef, origin: [i32; 3]) {
        if let Some(active) = self.active_bulk_break.lock().unwrap().take() {
            for stack in merge_stacks(host, active.drops) {
                let _ = level.pop_resource(host, origin, stack);
            }
            if active.experience > 0 {
                let [x, y, z] = origin.map(|v| f64::from(v) + 0.5);
                level.award_experience(host, x, y, z, active.experience);
            }
        }
    }

    fn replant_tree_bases(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        player: PlayerRef,
        broken_logs: &[[i32; 3]],
        origin_y: i32,
        sapling_id: &str,
    ) {
        let Ok(ident) = Identifier::parse(sapling_id) else {
            return;
        };
        let Some(sapling_block) = host.block_key(sapling_id) else {
            return;
        };
        let Some(sapling_state) = host.block_state_default(sapling_block) else {
            return;
        };
        let sapling_item = host
            .block_item(sapling_block)
            .or_else(|| host.item_key(&ident));
        let Some(sapling_item) = sapling_item else {
            return;
        };

        for base_pos in find_base_positions(broken_logs, origin_y) {
            if !can_plant_sapling_at(host, level, base_pos, sapling_id) {
                continue;
            }
            let consumed = self.consume_sapling_from_bulk_drops(sapling_item)
                || consume_sapling_from_player(host, player, sapling_item);
            if consumed {
                let _ = level.place_block(host, base_pos, sapling_state, false);
            }
        }
    }

    fn consume_sapling_from_bulk_drops(&self, sapling_item: ItemKey) -> bool {
        let Ok(mut guard) = self.active_bulk_break.lock() else {
            return false;
        };
        let Some(active) = guard.as_mut() else {
            return false;
        };
        if let Some(idx) = active
            .drops
            .iter()
            .position(|stack| stack.item() == sapling_item && stack.count() > 0)
        {
            let count = active.drops[idx].count();
            if count <= 1 {
                active.drops.remove(idx);
            } else {
                let _ = active.drops[idx].set_count(count - 1);
            }
            return true;
        }
        false
    }

    fn try_vein_mine(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        level: LevelRef,
        origin: [i32; 3],
        origin_block: BlockKey,
        settings: RuntimeSettings,
    ) -> Flow {
        if !settings.vein_mining_enabled || player.game_mode(host) != Some(GameMode::Survival) {
            return Flow::Continue;
        }

        let Some(held) = held_main_hand_stack(host, player) else {
            return Flow::Continue;
        };
        if !is_pickaxe_stack(host, &held) {
            return Flow::Continue;
        }

        let enchant_level = vein_mining_level(&held.enchantments());
        if enchant_level == 0 {
            return Flow::Continue;
        }

        if !is_ore_block(host, origin_block, settings.vein_mining_match_ore_suffix) {
            return Flow::Continue;
        }

        let Some(origin_state) = level.block_state(host, origin) else {
            return Flow::Continue;
        };
        if !can_harvest_state(host, player, &held, origin_state) {
            return Flow::Continue;
        }

        let mut family_cache = HashMap::new();
        let mut ore_check_cache = HashMap::new();
        let origin_family = ore_family_for_block(host, origin_block, &mut family_cache);
        let max_blocks = max_ores_for_level(enchant_level);

        let ores = collect_vein_ores(origin, max_blocks, MAX_VEIN_SEARCH_RADIUS, |pos| {
            let Some(block) = level.block(host, pos) else {
                return false;
            };
            let is_ore = *ore_check_cache.entry(block).or_insert_with(|| {
                is_ore_block(host, block, settings.vein_mining_match_ore_suffix)
            });
            if !is_ore {
                return false;
            }
            if ore_family_for_block(host, block, &mut family_cache) != origin_family {
                return false;
            }
            let Some(state) = level.block_state(host, pos) else {
                return false;
            };
            can_harvest_state(host, player, &held, state)
        });

        if ores.len() <= 1 {
            return Flow::Continue;
        }

        if self.busy.swap(true, Ordering::Relaxed) {
            return Flow::Continue;
        }
        let _guard = BusyGuard(&self.busy);

        if settings.vein_mining_merge_drops {
            let positions: HashSet<[i32; 3]> = ores.iter().copied().collect();
            *self.active_bulk_break.lock().unwrap() = Some(ActiveBulkBreak {
                breaker: EntityRef::from(player),
                positions,
                drops: Vec::new(),
                experience: 0,
            });
        }

        for pos in ores {
            if pos != origin {
                // Stop cleanly if the pickaxe broke or is no longer a Vein Mining pickaxe.
                let Some(current_held) = held_main_hand_stack(host, player) else {
                    break;
                };
                if !is_pickaxe_stack(host, &current_held)
                    || vein_mining_level(&current_held.enchantments()) == 0
                {
                    break;
                }
                let Some(state) = level.block_state(host, pos) else {
                    continue;
                };
                if !can_harvest_state(host, player, &current_held, state) {
                    continue;
                }
            }

            let broken = player.destroy_block(host, pos, false);
            if pos == origin && !broken {
                let _ = self.active_bulk_break.lock().unwrap().take();
                return Flow::Continue;
            }
        }

        self.flush_bulk_break(host, level, origin);

        // The origin ore was already broken by the loop above.
        Flow::Cancel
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
        let settings = self.refresh_settings(host);
        self.ore_veins.refresh_from_host(host, settings);
        self.auto_smelt.refresh_from_host(host);
        self.silk_extras.refresh_from_host(host);
    }

    fn tags_updated(&self, side: HostSide, _event: &mut TagsUpdatedEvent) {
        if let HostSide::Server(host) = side {
            self.auto_smelt.refresh_from_host(host);
        }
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

        let settings = self.refresh_settings(host);
        let origin_id = origin_block.id(host);
        let in_logs_tag = is_in_tag(host, origin_block, "minecraft:logs");
        let species = tree_species_for_block(&origin_id, in_logs_tag, settings.modded_trees);
        let is_log = species.is_some() || in_logs_tag;
        if !is_log {
            if settings.single_slab_enabled
                && player.is_secondary_use_active(host) != Some(true)
                && is_in_tag(host, origin_block, "minecraft:slabs")
                && level.block_property(host, origin, "type").as_deref() == Some("double")
                && let Some(state) = level.block_state(host, origin)
            {
                let entity = EntityRef::from(player);
                let eye = entity.eye_position(host).unwrap_or([
                    f64::from(origin[0]) + 0.5,
                    f64::from(origin[1]) + 0.5,
                    f64::from(origin[2]) + 0.5,
                ]);
                let [yaw, pitch] = entity.rotation(host).unwrap_or([0.0, 0.0]);
                let aimed = aimed_slab_half(eye, yaw, pitch, origin);
                if let Some(remaining_state) =
                    with_block_state_property(host, state, "type", aimed.remaining_type())
                {
                    let _ = level.place_block(host, origin, remaining_state, true);
                    if player.game_mode(host) == Some(GameMode::Survival) {
                        if let Some(item_key) = host.block_item(origin_block)
                            && let Some(stack) = ItemStack::new(item_key, 1)
                        {
                            let _ = level.pop_resource(host, origin, stack);
                        }
                        if let Some(living) = host.living(entity) {
                            let _ = living.hurt_and_break(host, EquipmentSlot::MainHand, 1);
                        }
                    }
                    return Flow::Cancel;
                }
            }
            return self.try_vein_mine(host, player, level, origin, origin_block, settings);
        }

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

        let Some(species) = species else {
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
                    .is_some_and(|block| block_matches_species(&block.id(host), &species))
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
                let matches = match &species {
                    TreeSpecies::Vanilla(kind) => is_natural_canopy_block(&id, *kind),
                    TreeSpecies::Modded(_) => is_in_tag(host, block, "minecraft:leaves"),
                };
                if !matches {
                    return false;
                }
                if is_leaf_block(&id) || is_in_tag(host, block, "minecraft:leaves") {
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
            *self.active_bulk_break.lock().unwrap() = Some(ActiveBulkBreak {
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
                let _ = self.active_bulk_break.lock().unwrap().take();
                return Flow::Continue;
            }
            if broken {
                broken_logs.push(pos);
            }
        }

        if settings.sapling_replant_enabled
            && settings.sapling_replant_on_fell
            && let Some(sapling_id) = sapling_block_id_for_log(&origin_id)
        {
            self.replant_tree_bases(host, level, player, &broken_logs, origin[1], &sapling_id);
        }

        self.flush_bulk_break(host, level, origin);

        self.enqueue_decay(level, host, settings, &broken_logs, breaker_entity);

        // The origin log was already broken by the loop above.
        Flow::Cancel
    }

    fn item_expire(&self, host: &mut dyn ServerHost, event: &mut ItemExpireEvent<'_>) {
        let settings = self.refresh_settings(host);
        if !settings.sapling_replant_enabled || !settings.sapling_replant_on_despawn {
            return;
        }
        let item_key = event.stack.item();
        let item_id = item_key.id(host);
        let in_tag = is_item_in_tag(host, item_key, "minecraft:saplings");
        if !is_plantable_sapling_id(&item_id, in_tag) {
            return;
        }
        let Some(block_key) = host.item_block(item_key) else {
            return;
        };
        let Some(entity) = host.entity(event.entity) else {
            return;
        };
        let Some(level) = entity.level(host) else {
            return;
        };
        let Some(pos) = entity.block_position(host) else {
            return;
        };
        let sapling_id = block_key.id(host);
        if !can_plant_sapling_at(host, level, pos, &sapling_id) {
            return;
        }
        if let Some(state) = host.block_state_default(block_key) {
            let _ = level.place_block(host, pos, state, false);
        }
    }

    fn entity_mob_griefing(&self, host: &dyn Host, event: &mut EntityMobGriefingEvent) {
        if !event.can_grief {
            return;
        }
        let settings = RuntimeSettings::read_host(host);
        let policy = MobGriefingPolicy {
            enabled: settings.mob_griefing_enabled,
            prevent_creeper: settings.mob_griefing_prevent_creeper,
            prevent_enderman: settings.mob_griefing_prevent_enderman,
            prevent_ghast: settings.mob_griefing_prevent_ghast,
            prevent_wither: settings.mob_griefing_prevent_wither,
            prevent_silverfish: settings.mob_griefing_prevent_silverfish,
            prevent_zombie_doors: settings.mob_griefing_prevent_zombie_doors,
        };
        if !policy.enabled {
            return;
        }
        let Some(kind) = event.entity.kind(host) else {
            return;
        };
        let kind_id = kind.id(host);
        if should_prevent_griefing(&kind_id, policy) {
            event.can_grief = false;
        }
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        let settings = self.refresh_settings(host);
        if !settings.death_recovery_enabled || !settings.death_recovery_send_coords {
            return;
        }
        let Some(player) = host.player(event.player) else {
            return;
        };
        let entity = EntityRef::from(player);
        let Some(pos) = entity.block_position(host) else {
            return;
        };
        let dim_id = player
            .level(host)
            .map(|level| match level.dimension() {
                DimensionKey::OVERWORLD => "minecraft:overworld",
                DimensionKey::NETHER => "minecraft:the_nether",
                DimensionKey::END => "minecraft:the_end",
                _ => host.dimension(),
            })
            .unwrap_or_else(|| host.dimension());
        let msg = format_death_message(pos, dim_id);
        let _ = player.tell(host, Text::literal(msg));
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        let Some(player_uuid) = event.player else {
            return Flow::Continue;
        };
        let settings = self.refresh_settings(host);
        if settings.soulbound_enabled {
            let saved = partition_soulbound_drops(
                event.drops,
                settings.soulbound_decrement_level,
                settings.soulbound_durability_penalty_percent,
                |item| host.max_damage(item),
            );
            if !saved.is_empty() {
                self.soulbound_pending
                    .lock()
                    .unwrap()
                    .entry(player_uuid)
                    .or_default()
                    .extend(saved);
            }
        }
        if settings.death_recovery_enabled {
            apply_to_death_drops(
                player_uuid,
                settings.death_recovery_drop_lifetime,
                settings.death_recovery_owner_only,
                event.drops,
            );
        }
        Flow::Continue
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        let saved = self.soulbound_pending.lock().unwrap().remove(&event.player);
        let Some(stacks) = saved else {
            return;
        };
        let Some(player) = host.player(event.player) else {
            return;
        };
        let level_pos = player
            .level(host)
            .zip(EntityRef::from(player).block_position(host));
        for stack in stacks {
            if player.give_stack(host, stack.clone()).is_err()
                && let Some((level, pos)) = level_pos
            {
                let _ = level.pop_resource(host, pos, stack);
            }
        }
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let settings = self.refresh_settings(host);
        let policy = PetProtectionPolicy {
            enabled: settings.pet_protection_enabled,
            protect_own_pets: settings.pet_protection_own_pets,
            protect_all_tamed_pets: settings.pet_protection_all_pets,
            protect_villagers: settings.pet_protection_villagers,
        };
        if !policy.enabled || event.entity < 0 {
            return Flow::Continue;
        }
        let Some(attacker) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let attacker_sneaking = attacker.is_secondary_use_active(host) == Some(true);
        let attacker_uuid = EntityRef::from(attacker).uuid(host);
        let (target_is_tamed, target_owner) = host
            .entity(event.entity as u32)
            .and_then(|ent| host.living(ent))
            .map(|living| (living.is_tamed(host).unwrap_or(false), living.owner(host)))
            .unwrap_or((false, None));

        if should_cancel_attack(
            policy,
            attacker_uuid,
            attacker_sneaking,
            event.kind,
            target_is_tamed,
            target_owner,
        ) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn player_container_open(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        if let Ok(mut states) = self.refill_states.lock() {
            states.entry(event.player).or_default().container_open = true;
        }
    }

    fn player_container_close(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        if let Ok(mut states) = self.refill_states.lock() {
            states.entry(event.player).or_default().container_open = false;
        }
    }

    fn item_toss(&self, host: &mut dyn ServerHost, event: &mut ItemTossEvent) -> Flow {
        let now_tick = host
            .player(event.player)
            .and_then(|p| p.level(host))
            .and_then(|lvl| lvl.game_time(host))
            .unwrap_or(0);
        if let Ok(mut states) = self.refill_states.lock() {
            states.entry(event.player).or_default().last_toss_tick = Some(now_tick);
        }
        Flow::Continue
    }

    fn player_destroy_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyItemEvent<'_>,
    ) {
        if event.slot != "mainhand" || self.refill_busy.load(Ordering::Relaxed) {
            return;
        }
        let settings = self.refresh_settings(host);
        if !settings.hotbar_refill_enabled || !settings.hotbar_refill_broken_tools {
            return;
        }
        let Some(player) = host.player(event.player) else {
            return;
        };
        let Some(selected_slot) = player.selected_slot(host) else {
            return;
        };
        if selected_slot >= 9 {
            return;
        }
        let Some(slots) = player.inventory_slots(host) else {
            return;
        };
        let snapshots: Vec<(u32, SlotSnapshot)> = slots
            .iter()
            .filter(|(slot, _)| (9..36).contains(slot))
            .map(|(slot, stack)| {
                (
                    *slot,
                    SlotSnapshot {
                        item_id: stack.item().id(host),
                        count: stack.count(),
                        damage: stack.damage(),
                        max_damage: host.max_damage(stack.item()).unwrap_or(0),
                    },
                )
            })
            .collect();
        let Some(src_slot) = find_refill_slot(&snapshots, event.item, true) else {
            return;
        };
        let Some((_, replacement)) = slots.into_iter().find(|(slot, _)| *slot == src_slot) else {
            return;
        };
        if self.refill_busy.swap(true, Ordering::Relaxed) {
            return;
        }
        let _guard = BusyGuard(&self.refill_busy);
        let _ = player.set_inventory_slot(host, selected_slot as u32, Some(replacement));
        let _ = player.set_inventory_slot(host, src_slot, None);
    }

    fn player_inventory_changed(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        let settings = self.refresh_settings(host);
        let Some(player) = host.player(event.player) else {
            return;
        };
        let entity_id = EntityRef::from(player).id();
        let ff_level =
            feather_falling_level_from_boots(event.stacks.get(36).and_then(|s| s.as_ref()));
        if let Ok(mut ids) = self.player_entity_ids.lock()
            && let Some(old_id) = ids.insert(event.player, entity_id)
            && old_id != entity_id
            && let Ok(mut map) = self.player_feather_falling.write()
        {
            map.remove(&old_id);
        }
        if let Ok(mut map) = self.player_feather_falling.write() {
            map.insert(entity_id, ff_level);
        }

        let selected_slot = player.selected_slot(host);
        let now_tick = player
            .level(host)
            .and_then(|lvl| lvl.game_time(host))
            .unwrap_or(0);
        let menu_open = player.container_menu(host).is_some();
        let mut current_hotbar: [Option<(String, u32)>; 9] = Default::default();
        for (idx, slot_opt) in event.stacks.iter().take(9).enumerate() {
            current_hotbar[idx] = slot_opt
                .as_ref()
                .filter(|stack| stack.count() > 0)
                .map(|stack| (stack.item().id(host), stack.count()));
        }
        let depleted = if settings.hotbar_refill_enabled
            && settings.hotbar_refill_blocks_food
            && !self.refill_busy.load(Ordering::Relaxed)
            && let Some(sel) = selected_slot
            && let Ok(mut states) = self.refill_states.lock()
        {
            let state = states.entry(event.player).or_default();
            let found = detect_depleted_item(state, &current_hotbar, sel, now_tick, menu_open);
            state.last_hotbar = current_hotbar.clone();
            state.last_selected_slot = Some(sel);
            found.map(|id| (sel, id))
        } else {
            if let Ok(mut states) = self.refill_states.lock() {
                let state = states.entry(event.player).or_default();
                state.last_hotbar = current_hotbar;
                state.last_selected_slot = selected_slot;
            }
            None
        };
        if let Some((sel, depleted_id)) = depleted {
            // Skip damageable tools here; broken tools are replaced by player_destroy_item.
            let snapshots: Vec<(u32, SlotSnapshot)> = event
                .stacks
                .iter()
                .enumerate()
                .filter(|(idx, _)| (9..36).contains(idx))
                .filter_map(|(idx, opt)| {
                    let stack = opt.as_ref()?;
                    let max_damage = host.max_damage(stack.item()).unwrap_or(0);
                    if max_damage > 0 {
                        return None;
                    }
                    Some((
                        idx as u32,
                        SlotSnapshot {
                            item_id: stack.item().id(host),
                            count: stack.count(),
                            damage: stack.damage(),
                            max_damage,
                        },
                    ))
                })
                .collect();
            if let Some(src_slot) = find_refill_slot(&snapshots, &depleted_id, false)
                && let Some(Some(replacement)) = event.stacks.get(src_slot as usize)
                && !self.refill_busy.swap(true, Ordering::Relaxed)
            {
                let _guard = BusyGuard(&self.refill_busy);
                let replacement_clone = replacement.clone();
                let _ = player.set_inventory_slot(host, sel as u32, Some(replacement_clone));
                let _ = player.set_inventory_slot(host, src_slot, None);
                if let Ok(mut states) = self.refill_states.lock() {
                    let state = states.entry(event.player).or_default();
                    state.last_hotbar[sel] = Some((depleted_id, replacement.count()));
                }
            }
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let old_id = self
            .player_entity_ids
            .lock()
            .ok()
            .and_then(|mut ids| ids.remove(&event.player));
        if let Some(entity_id) = old_id
            && let Ok(mut map) = self.player_feather_falling.write()
        {
            map.remove(&entity_id);
        }
        if let Ok(mut states) = self.refill_states.lock() {
            states.remove(&event.player);
        }
    }

    fn farmland_trample(
        &self,
        _context: &dyn LoopContext,
        event: &mut FarmlandTrampleEvent,
    ) -> Flow {
        let settings = self.read_cached_settings();
        let policy = FarmlandPolicy {
            enabled: settings.farmland_enabled,
            mode: settings.farmland_mode,
            protect_from_mobs: settings.farmland_protect_from_mobs,
        };
        if !policy.enabled {
            return Flow::Continue;
        }
        let entity_ff = self
            .player_feather_falling
            .read()
            .ok()
            .and_then(|map| map.get(&event.entity).copied());
        if should_cancel_trample(policy, entity_ff) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn bonemeal(&self, side: HostSide, event: &mut BonemealEvent<'_>) -> Flow {
        let HostSide::Server(host) = side else {
            return Flow::Continue;
        };
        let settings = self.refresh_settings(host);
        let policy = BonemealPolicy {
            enabled: settings.bonemeal_enabled,
            sugar_cane: settings.bonemeal_sugar_cane,
            cactus: settings.bonemeal_cactus,
            nether_wart: settings.bonemeal_nether_wart,
            replicate_flowers: settings.bonemeal_replicate_flowers,
            max_column_height: settings.bonemeal_max_column_height,
        };
        if !policy.enabled || event.valid_bonemeal_target {
            return Flow::Continue;
        }
        let player = event.player.and_then(|u| host.player(u));
        let is_creative = player
            .and_then(|p| p.game_mode(host))
            .is_some_and(|m| m == GameMode::Creative);
        let Some(level) = player
            .and_then(|p| p.level(host))
            .or_else(|| host.level(host.dimension()))
        else {
            return Flow::Continue;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(block_key) = level.block(host, pos) else {
            return Flow::Continue;
        };
        let block_id = block_key.id(host);
        let in_small_flowers = is_in_tag(host, block_key, "minecraft:small_flowers");
        let Some(target) = classify_bonemeal_target(&block_id, in_small_flowers, policy) else {
            return Flow::Continue;
        };

        let applied = match target {
            BonemealTarget::ColumnPlant => {
                let mut bottom_y = pos[1];
                while bottom_y > pos[1] - policy.max_column_height as i32
                    && level.block(host, [pos[0], bottom_y - 1, pos[2]]) == Some(block_key)
                {
                    bottom_y -= 1;
                }
                let mut top_y = pos[1];
                while top_y < pos[1] + policy.max_column_height as i32
                    && level.block(host, [pos[0], top_y + 1, pos[2]]) == Some(block_key)
                {
                    top_y += 1;
                }
                let height = (top_y - bottom_y + 1).max(0) as u32;
                let above = [pos[0], top_y + 1, pos[2]];
                let above_is_air = level
                    .block_state(host, above)
                    .and_then(|state| host.block_states().is_air(state))
                    .unwrap_or(false);
                if can_grow_column(height, policy.max_column_height, above_is_air)
                    && let Some(default_state) = host.block_state_default(block_key)
                {
                    level
                        .place_block(host, above, default_state, true)
                        .unwrap_or(false)
                } else {
                    false
                }
            }
            BonemealTarget::NetherWart => {
                let current_age = level
                    .block_property(host, pos, "age")
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .unwrap_or(3);
                if let Some(next_age) = next_nether_wart_age(current_age)
                    && let Some(state) = level.block_state(host, pos)
                    && let Some(next_state) =
                        with_block_state_property(host, state, "age", &next_age.to_string())
                {
                    level
                        .place_block(host, pos, next_state, false)
                        .unwrap_or(false)
                } else {
                    false
                }
            }
            BonemealTarget::ReplicableFlower => {
                if let Some(item_key) = host.block_item(block_key)
                    && let Some(stack) = ItemStack::new(item_key, 1)
                {
                    level.pop_resource(host, pos, stack).is_ok()
                } else {
                    false
                }
            }
        };

        if applied {
            consume_bonemeal(event.stack, is_creative);
            event.successful = true;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn anvil_update(&self, side: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        let HostSide::Server(host) = side else {
            return Flow::Continue;
        };
        let settings = self.refresh_settings(host);
        if !settings.anvil_enabled {
            return Flow::Continue;
        }
        if event.update.output.is_none() && event.update.vanilla.output.is_some() {
            event.update.output = event.update.vanilla.output.clone();
        }
        let Some(mut out) = event.update.output.take() else {
            return Flow::Continue;
        };
        let pure_rename = is_pure_rename(
            event.update.right.is_none(),
            true,
            event.update.vanilla.xp_cost,
        );
        event.update.xp_cost = adjust_anvil_cost(
            event.update.xp_cost,
            pure_rename,
            settings.anvil_max_cost,
            settings.anvil_cheap_rename,
        );
        if pure_rename && settings.anvil_cheap_rename {
            out.copy_component_from(&event.update.left, COMP_REPAIR_COST);
        }
        cap_repair_cost(&mut out, settings.anvil_max_repair_penalty);
        event.update.output = Some(out);
        Flow::Continue
    }

    fn experience_orb_merge(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExperienceOrbMergeEvent<'_>,
    ) -> Flow {
        let settings = self.refresh_settings(host);
        if !settings.xp_clump_orbs {
            return Flow::Continue;
        }
        if let Some((value, count)) = compute_clumped_orb(
            event.into_value,
            event.into_count,
            event.from_value,
            event.from_count,
        ) {
            let _ = host.set_experience_orb(
                event.dimension,
                event.into,
                Some(value),
                Some(count),
                None,
            );
        }
        Flow::Continue
    }

    fn player_item_mend(&self, host: &mut dyn ServerHost, event: &mut PlayerItemMendEvent<'_>) {
        let settings = self.refresh_settings(host);
        if settings.mending_multiplier > 1.0 {
            event.repair = scale_mending_repair(event.repair, settings.mending_multiplier);
        }
    }

    fn right_click_block(&self, side: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = side else {
            return Flow::Continue;
        };
        if event.click.hand != Hand::Main {
            return Flow::Continue;
        }
        let settings = self.refresh_settings(host);
        let Some(player) = host.player(event.click.player) else {
            return Flow::Continue;
        };
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let pos = event.click.pos;
        let is_sneaking = player.is_secondary_use_active(host) == Some(true);

        if settings.xp_bottling
            && is_sneaking
            && let Some(block) = level.block(host, pos)
            && block.id(host) == "minecraft:enchanting_table"
            && let Some(held) = event.click.stack
            && held.item().id(host) == "minecraft:glass_bottle"
            && held.count() > 0
        {
            let is_creative = player.game_mode(host) == Some(GameMode::Creative);
            if !is_creative {
                let Some(xp) = player.experience(host) else {
                    return Flow::Continue;
                };
                let current = spendable_xp(xp.level, xp.progress);
                if current < settings.xp_bottle_cost {
                    return Flow::Continue;
                }
                let (new_level, new_rem) =
                    level_and_remainder_from_total(current - settings.xp_bottle_cost);
                let _ = player.set_experience_levels(host, new_level);
                let _ = player.set_experience_points(host, new_rem);
                let next_bottles = if held.count() <= 1 {
                    None
                } else {
                    let mut copy = held.clone();
                    let _ = copy.set_count(held.count() - 1);
                    Some(copy)
                };
                if let Some(living) = host.living(EntityRef::from(player)) {
                    let _ = living.set_hand_item(host, event.click.hand, next_bottles);
                }
            }
            if let Ok(xp_bottle_id) = Identifier::parse("minecraft:experience_bottle")
                && let Some(xp_bottle_key) = host.item_key(&xp_bottle_id)
                && let Some(xp_bottle) = ItemStack::new(xp_bottle_key, 1)
                && player.give_stack(host, xp_bottle.clone()).is_err()
            {
                let _ = level.pop_resource(host, pos, xp_bottle);
            }
            *event.cancellation_result = InteractionResult::Success;
            event.cancelled = true;
            return Flow::Cancel;
        }

        if settings.crop_harvest_enabled
            && !is_sneaking
            && let Some(clicked_block) = level.block(host, pos)
            && let Some(props) = host.block_states().definition(clicked_block)
            && let Some(max_age) = max_age_from_properties(&props)
            && let Some(age) = level
                .block_property(host, pos, "age")
                .and_then(|v| v.parse::<u32>().ok())
            && is_harvestable_crop(
                &clicked_block.id(host),
                is_in_tag(host, clicked_block, "minecraft:crops"),
                age,
                max_age,
            )
        {
            let aoe = settings.crop_harvest_hoe_aoe
                && event
                    .click
                    .stack
                    .is_some_and(|stack| is_aoe_hoe(&stack.item().id(host)));
            let breaker = EntityRef::from(player);
            let mut harvested = 0usize;
            for target_pos in harvest_positions(pos, aoe) {
                let Some(block) = level.block(host, target_pos) else {
                    continue;
                };
                let Some(target_props) = host.block_states().definition(block) else {
                    continue;
                };
                let Some(target_max_age) = max_age_from_properties(&target_props) else {
                    continue;
                };
                let Some(target_age) = level
                    .block_property(host, target_pos, "age")
                    .and_then(|v| v.parse::<u32>().ok())
                else {
                    continue;
                };
                let block_id = block.id(host);
                let in_crops = is_in_tag(host, block, "minecraft:crops");
                if !is_harvestable_crop(&block_id, in_crops, target_age, target_max_age) {
                    continue;
                };
                let Some(state) = level.block_state(host, target_pos) else {
                    continue;
                };
                let Ok(Some(mut drops)) =
                    level.block_drops(host, target_pos, event.click.stack, Some(breaker))
                else {
                    continue;
                };
                if settings.crop_harvest_require_seed_replant {
                    let drop_ids: Vec<(usize, String, u32)> = drops
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, s.item().id(host), s.count()))
                        .collect();
                    let drop_refs: Vec<(usize, &str, u32)> = drop_ids
                        .iter()
                        .map(|(i, id, c)| (*i, id.as_str(), *c))
                        .collect();
                    let Some(seed_idx) = deduct_seed_index(&drop_refs, &block_id) else {
                        continue;
                    };
                    let count = drops[seed_idx].count();
                    if count <= 1 {
                        drops.remove(seed_idx);
                    } else {
                        let _ = drops[seed_idx].set_count(count - 1);
                    }
                }
                let Some(reset_state) = with_block_state_property(host, state, "age", "0") else {
                    continue;
                };
                if level
                    .place_block(host, target_pos, reset_state, false)
                    .unwrap_or(false)
                {
                    for stack in drops {
                        if stack.count() > 0 {
                            let _ = level.pop_resource(host, target_pos, stack);
                        }
                    }
                    harvested += 1;
                }
            }
            if harvested > 0 {
                *event.cancellation_result = InteractionResult::Success;
                event.cancelled = true;
                return Flow::Cancel;
            }
        }

        if !is_sneaking && let Some(clicked_block) = level.block(host, pos) {
            let block_id = clicked_block.id(host);
            if settings.click_through_signs
                && is_wall_sign_or_banner(&block_id)
                && !event
                    .click
                    .stack
                    .is_some_and(|stack| is_sign_edit_item(&stack.item().id(host)))
                && let Some(facing) = level.block_property(host, pos, "facing")
                && let Some(offset) = wall_attached_host_offset(&facing)
            {
                let behind = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
                if try_open_container_at(host, level, player, behind) {
                    *event.cancellation_result = InteractionResult::Success;
                    event.cancelled = true;
                    return Flow::Cancel;
                }
            }

            if settings.double_doors
                && is_syncable_door(&block_id, is_in_tag(host, clicked_block, "minecraft:doors"))
                && let Some(facing) = level.block_property(host, pos, "facing")
                && let Some(hinge) = level.block_property(host, pos, "hinge")
                && let Some(half) = level.block_property(host, pos, "half")
                && let Some(open) = level.block_property(host, pos, "open")
                && let Some(next_open) = inverted_open(&open)
                && let Some(wanted_hinge) = opposite_hinge(&hinge)
                && let Some(offset) = double_door_partner_offset(&facing, &hinge)
            {
                let partner = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
                if level.block(host, partner) == Some(clicked_block)
                    && level.block_property(host, partner, "facing").as_deref()
                        == Some(facing.as_str())
                    && level.block_property(host, partner, "hinge").as_deref() == Some(wanted_hinge)
                    && level.block_property(host, partner, "half").as_deref() == Some(half.as_str())
                    && level.block_property(host, partner, "open").as_deref() == Some(open.as_str())
                {
                    let dy_other = if half == "lower" { 1 } else { -1 };
                    let partner_other = [partner[0], partner[1] + dy_other, partner[2]];
                    for door_pos in [partner, partner_other] {
                        if level.block(host, door_pos) == Some(clicked_block)
                            && let Some(state) = level.block_state(host, door_pos)
                            && let Some(updated) =
                                with_block_state_property(host, state, "open", next_open)
                        {
                            let _ = level.place_block(host, door_pos, updated, true);
                        }
                    }
                }
                return Flow::Continue;
            }

            if settings.sync_trapdoors
                && is_syncable_trapdoor(
                    &block_id,
                    is_in_tag(host, clicked_block, "minecraft:trapdoors"),
                )
                && let Some(half) = level.block_property(host, pos, "half")
                && let Some(open) = level.block_property(host, pos, "open")
                && let Some(next_open) = inverted_open(&open)
            {
                const MAX_SYNCED: usize = 16;
                let mut visited = HashSet::from([pos]);
                let mut queue = VecDeque::from([pos]);
                let mut synced = 0usize;
                while let Some(cur) = queue.pop_front() {
                    if synced >= MAX_SYNCED {
                        break;
                    }
                    for offset in adjacent_trapdoor_offsets() {
                        let next = [cur[0] + offset[0], cur[1] + offset[1], cur[2] + offset[2]];
                        if !visited.insert(next) {
                            continue;
                        }
                        if level.block(host, next) == Some(clicked_block)
                            && level.block_property(host, next, "half").as_deref()
                                == Some(half.as_str())
                            && level.block_property(host, next, "open").as_deref()
                                == Some(open.as_str())
                            && let Some(state) = level.block_state(host, next)
                            && let Some(updated) =
                                with_block_state_property(host, state, "open", next_open)
                        {
                            let _ = level.place_block(host, next, updated, true);
                            queue.push_back(next);
                            synced += 1;
                            if synced >= MAX_SYNCED {
                                break;
                            }
                        }
                    }
                }
                return Flow::Continue;
            }

            if settings.sync_fence_gates
                && is_in_tag(host, clicked_block, "minecraft:fence_gates")
                && let Some(facing) = level.block_property(host, pos, "facing")
                && let Some(open) = level.block_property(host, pos, "open")
                && let Some(next_open) = inverted_open(&open)
                && let Some(offsets) = adjacent_fence_gate_offsets(&facing)
            {
                const MAX_SYNCED: usize = 16;
                let mut visited = HashSet::from([pos]);
                let mut queue = VecDeque::from([pos]);
                let mut synced = 0usize;
                while let Some(cur) = queue.pop_front() {
                    if synced >= MAX_SYNCED {
                        break;
                    }
                    for offset in offsets {
                        let next = [cur[0] + offset[0], cur[1] + offset[1], cur[2] + offset[2]];
                        if !visited.insert(next) {
                            continue;
                        }
                        if level.block(host, next) == Some(clicked_block)
                            && level
                                .block_property(host, next, "facing")
                                .is_some_and(|f| same_gate_axis(&facing, &f))
                            && level.block_property(host, next, "open").as_deref()
                                == Some(open.as_str())
                            && let Some(state) = level.block_state(host, next)
                            && let Some(updated) =
                                with_block_state_property(host, state, "open", next_open)
                        {
                            let _ = level.place_block(host, next, updated, true);
                            queue.push_back(next);
                            synced += 1;
                            if synced >= MAX_SYNCED {
                                break;
                            }
                        }
                    }
                }
                return Flow::Continue;
            }
        }
        Flow::Continue
    }

    fn entity_interact(
        &self,
        side: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = side else {
            return None;
        };
        if event.hand != Hand::Main
            || event.entity < 0
            || !matches!(
                event.kind,
                "minecraft:item_frame" | "minecraft:glow_item_frame"
            )
        {
            return None;
        }
        let settings = self.refresh_settings(host);
        if !settings.click_through_item_frames {
            return None;
        }
        let player = host.players().acting_player()?;
        if player.is_secondary_use_active(host) == Some(true) {
            return None;
        }
        let entity = host.entity(event.entity as u32)?;
        let level = entity.level(host)?;
        let pos = entity.block_position(host)?;
        let nbt = entity.nbt(host)?;
        let facing = extract_filled_item_frame_facing(&nbt)?;
        let offset = item_frame_host_offset(facing)?;
        let behind = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        if try_open_container_at(host, level, player, behind) {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }

    fn sleepers_needed(&self, host: &dyn Host, event: &mut SleepersNeededEvent<'_>) {
        let settings = RuntimeSettings::read_host(host);
        if settings.sleep_enabled && event.active > 0 {
            event.needed = compute_sleepers_needed(
                event.active,
                settings.sleep_mode,
                settings.sleep_percentage,
            );
        }
    }

    fn player_spawn_phantoms(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerSpawnPhantomsEvent<'_>,
    ) -> Option<PhantomSpawnResult> {
        let settings = self.refresh_settings(host);
        let (result, next_group) = evaluate_phantom_spawn(
            settings.phantom_mode,
            settings.phantom_max_group,
            *event.phantoms,
        );
        *event.phantoms = next_group;
        result
    }

    fn grindstone_place(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GrindstonePlaceEvent<'_>,
    ) -> Flow {
        let settings = self.refresh_settings(host);
        if !settings.grindstone_enabled {
            return Flow::Continue;
        }
        let (Some(top), Some(bottom)) = (&event.place.top, &event.place.bottom) else {
            return Flow::Continue;
        };
        if bottom.item().id(host) != BOOK_ITEM_ID || bottom.count() == 0 {
            return Flow::Continue;
        }
        let top_is_book = top.item().id(host) == ENCHANTED_BOOK_ITEM_ID;
        let enchants = read_stack_enchantments(top, top_is_book);
        let Some(split) = split_enchantments(
            &enchants,
            settings.grindstone_extract_mode,
            settings.grindstone_allow_curses,
            top_is_book,
        ) else {
            return Flow::Continue;
        };
        let Ok(book_id) = Identifier::parse(ENCHANTED_BOOK_ITEM_ID) else {
            return Flow::Continue;
        };
        let Some(book_key) = host.item_key(&book_id) else {
            return Flow::Continue;
        };
        let Some(mut out_book) = ItemStack::new(book_key, 1) else {
            return Flow::Continue;
        };
        if write_enchantments_component(&mut out_book, COMP_STORED_ENCHANTMENTS, &split.extracted) {
            event.place.output = Some(out_book);
            event.place.xp = 0;
        }
        Flow::Continue
    }

    fn grindstone_take(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GrindstoneTakeEvent<'_>,
    ) -> Flow {
        let settings = self.refresh_settings(host);
        if !settings.grindstone_enabled {
            return Flow::Continue;
        }
        let (Some(top), Some(bottom)) = (&event.take.top, &event.take.bottom) else {
            return Flow::Continue;
        };
        if bottom.item().id(host) != BOOK_ITEM_ID || bottom.count() == 0 {
            return Flow::Continue;
        }
        let top_is_book = top.item().id(host) == ENCHANTED_BOOK_ITEM_ID;
        let enchants = read_stack_enchantments(top, top_is_book);
        let Some(split) = split_enchantments(
            &enchants,
            settings.grindstone_extract_mode,
            settings.grindstone_allow_curses,
            top_is_book,
        ) else {
            return Flow::Continue;
        };

        let next_top = if settings.grindstone_consume_item {
            None
        } else {
            let mut updated = top.clone();
            let comp = if top_is_book {
                COMP_STORED_ENCHANTMENTS
            } else {
                COMP_ENCHANTMENTS
            };
            if write_enchantments_component(&mut updated, comp, &split.remaining) {
                Some(updated)
            } else {
                None
            }
        };
        event.take.new_top = next_top;
        event.take.new_bottom = decrement_book_stack(bottom);
        event.take.xp = 0;
        Flow::Continue
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let settings = self.read_cached_settings();
        if let Some(tool) = event.tool
            && event.breaker.is_some()
        {
            let replaced_by_silk = level.state_block(event.state).is_some_and(|block_id| {
                self.silk_extras.apply_to_drops(
                    block_id,
                    [event.pos.x, event.pos.y, event.pos.z],
                    tool,
                    settings,
                    event.drops,
                    &mut event.experience,
                )
            });
            if !replaced_by_silk {
                let xp = self.auto_smelt.apply_to_drops(tool, settings, event.drops);
                if xp > 0 {
                    event.experience = event.experience.saturating_add(xp);
                }
            }
        }

        if !self.busy.load(Ordering::Relaxed) {
            return Flow::Continue;
        }

        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let mut guard = self.active_bulk_break.lock().unwrap();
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

        let settings = self.refresh_settings(host);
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

fn try_open_container_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
) -> bool {
    if level.block(host, pos).map(|b| b.id(host)).as_deref() == Some("minecraft:ender_chest") {
        return player.open_ender_chest(host);
    }
    if let Some(block_entity) = host.block_entity(level, pos) {
        return player.open_menu(host, block_entity).unwrap_or(false);
    }
    false
}

fn with_block_state_property(
    host: &dyn ServerHost,
    state: BlockState,
    key: &str,
    value: &str,
) -> Option<BlockState> {
    let mut nbt = host.block_state_nbt(state)?;
    let props_key = "Properties".into();
    let mut props = match nbt.remove(&props_key) {
        Some(Tag::Compound(existing)) => existing,
        _ => Compound::new(),
    };
    props.insert(key.into(), Tag::String(value.into()));
    nbt.insert(props_key, Tag::Compound(props));
    host.block_state_from_nbt(&nbt)
}

fn held_main_hand_stack(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    let selected_slot = player.selected_slot(host)?;
    let slots = player.inventory_slots(host)?;
    slots
        .into_iter()
        .find(|(slot, _)| *slot as usize == selected_slot)
        .map(|(_, stack)| stack)
}

fn is_holding_axe(host: &dyn ServerHost, player: PlayerRef) -> bool {
    held_main_hand_stack(host, player).is_some_and(|stack| is_axe_item_id(&stack.item().id(host)))
}

fn is_pickaxe_stack(host: &dyn ServerHost, stack: &ItemStack) -> bool {
    let tags = host.tags();
    if let Ok(pickaxe_id) = Identifier::parse("minecraft:pickaxes")
        && let Some(tag_key) = tags.key(&pickaxe_id)
        && let Some(in_tag) = tags.is_in_tag(stack.item(), tag_key)
    {
        return in_tag;
    }
    is_pickaxe_item_id(&stack.item().id(host))
}

fn is_ore_block(host: &dyn ServerHost, block: BlockKey, match_ore_suffix: bool) -> bool {
    if is_in_tag(host, block, TAG_ORE_BLACKLIST) {
        return false;
    }
    if is_in_tag(host, block, TAG_CUSTOM_ORES)
        || is_in_tag(host, block, TAG_C_ORES)
        || is_in_tag(host, block, TAG_FORGE_ORES)
        || VANILLA_ORE_TAGS
            .iter()
            .any(|tag| is_in_tag(host, block, tag))
    {
        return true;
    }
    match_ore_suffix && is_ore_id_fallback(&block.id(host))
}

fn ore_family_for_block(
    host: &dyn ServerHost,
    block: BlockKey,
    cache: &mut HashMap<BlockKey, String>,
) -> String {
    if let Some(family) = cache.get(&block) {
        return family.clone();
    }
    let tags = host.tags();
    let tag_family = tags.block_tags(block).and_then(|block_tags| {
        let names: Vec<String> = block_tags
            .into_iter()
            .filter_map(|tag| tags.name(tag).map(|id| id.to_string()))
            .collect();
        ore_family_from_tags(&names)
    });
    let family = tag_family.unwrap_or_else(|| ore_family_from_block_id(&block.id(host)));
    cache.insert(block, family.clone());
    family
}

fn can_harvest_state(
    host: &dyn ServerHost,
    player: PlayerRef,
    held: &ItemStack,
    state: BlockState,
) -> bool {
    let states = host.block_states();
    if states.requires_correct_tool(state) == Some(true)
        && states.is_correct_tool_for_drops(state, held) != Some(true)
    {
        return false;
    }
    player.has_correct_tool_for_drops(host, state) != Some(false)
}

fn is_in_tag(host: &dyn ServerHost, block: mod_api::BlockKey, tag: &str) -> bool {
    host.block_in_tag(block, tag) == Some(true)
}

fn is_item_in_tag(host: &dyn ServerHost, item: ItemKey, tag: &str) -> bool {
    let tags = host.tags();
    if let Ok(id) = Identifier::parse(tag)
        && let Some(tag_key) = tags.key(&id)
    {
        return tags.is_in_tag(item, tag_key) == Some(true);
    }
    false
}

fn can_plant_sapling_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    sapling_id: &str,
) -> bool {
    if !level.is_loaded(host, pos) {
        return false;
    }
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    if host.block_states().is_air(state) != Some(true) {
        return false;
    }
    let below = [pos[0], pos[1] - 1, pos[2]];
    let Some(soil) = level.block(host, below) else {
        return false;
    };
    let soil_id = soil.id(host);
    let in_dirt = is_in_tag(host, soil, "minecraft:dirt");
    let in_nylium = is_in_tag(host, soil, "minecraft:nylium");
    is_valid_soil_for_sapling(sapling_id, &soil_id, in_dirt, in_nylium)
}

fn consume_sapling_from_player(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    sapling_item: ItemKey,
) -> bool {
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    for (slot, mut stack) in slots {
        if slot >= 36 && slot != 40 {
            continue;
        }
        if stack.item() != sapling_item {
            continue;
        }
        let count = stack.count();
        let next = if count <= 1 {
            None
        } else if stack.set_count(count - 1).is_ok() {
            Some(stack)
        } else {
            continue;
        };
        if player.set_inventory_slot(host, slot, next).is_ok() {
            return true;
        }
    }
    false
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
