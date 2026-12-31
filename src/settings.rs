//! Mod configuration registered with Horizon's Settings UI (`Options > Mods`).
//!
//! Because `setting_bool` / `setting_choice` / `setting_f64` are client-only on `Host`,
//! this server-side mod reads raw stored values via `Host::setting(MOD_ID, key)` and parses
//! them safely with fallback to defaults.

use mod_api::{BuiltSettingSpec, Host, Registrar, ServerHost, SettingSpecBuilder};

use crate::death_recovery::DropLifetime;
use crate::farmland::FarmlandMode;
use crate::grindstone::ExtractMode;
use crate::sleep_phantoms::{PhantomMode, SleepMode};

/// Mod identifier matching `horizon-mod.toml`.
pub const MOD_ID: &str = "horizon_qol";

pub const KEY_TREE_FELLING_ENABLED: &str = "tree_felling.enabled";
pub const KEY_SNEAK_MODE: &str = "tree_felling.sneak_mode";
pub const KEY_REQUIRE_AXE: &str = "tree_felling.require_axe";
pub const KEY_REQUIRE_LEAVES: &str = "tree_felling.require_leaves";
pub const KEY_MAX_LOGS: &str = "tree_felling.max_logs";
pub const KEY_MERGE_DROPS: &str = "tree_felling.merge_drops";
pub const KEY_MODDED_TREES: &str = "tree_felling.modded_trees";

pub const KEY_SAPLING_REPLANT_ENABLED: &str = "sapling_replant.enabled";
pub const KEY_SAPLING_REPLANT_ON_FELL: &str = "sapling_replant.on_fell";
pub const KEY_SAPLING_REPLANT_ON_DESPAWN: &str = "sapling_replant.on_despawn";

pub const KEY_LEAF_DECAY_ENABLED: &str = "leaf_decay.enabled";
pub const KEY_DECAY_DELAY_TICKS: &str = "leaf_decay.delay_ticks";
pub const KEY_DECAY_BLOCKS_PER_TICK: &str = "leaf_decay.blocks_per_tick";
pub const KEY_DECAY_RADIUS: &str = "leaf_decay.radius";

pub const KEY_VEIN_MINING_ENABLED: &str = "vein_mining.enabled";
pub const KEY_VEIN_MINING_MERGE_DROPS: &str = "vein_mining.merge_drops";
pub const KEY_VEIN_MINING_MATCH_ORE_SUFFIX: &str = "vein_mining.match_ore_suffix";

pub const KEY_ORE_VEINS_ENABLED: &str = "ore_veins.enabled";
pub const KEY_ORE_VEINS_RICHNESS: &str = "ore_veins.richness";
pub const KEY_ORE_VEINS_THIN_BLOBS: &str = "ore_veins.thin_blobs";
pub const KEY_ORE_VEINS_INTERTWINE: &str = "ore_veins.intertwine_ores";
pub const KEY_ORE_VEINS_MAX_Y_DRIFT: &str = "ore_veins.max_y_drift";
pub const KEY_ORE_VEINS_AIR_EXPOSURE_DISCARD: &str = "ore_veins.air_exposure_discard";
pub const KEY_ORE_VEINS_MATCH_ORE_SUFFIX: &str = "ore_veins.match_ore_suffix";

pub const KEY_AUTO_SMELT_ENABLED: &str = "auto_smelt.enabled";
pub const KEY_AUTO_SMELT_AWARD_XP: &str = "auto_smelt.award_xp";
pub const KEY_AUTO_SMELT_RESPECT_FORTUNE: &str = "auto_smelt.respect_fortune";

pub const KEY_MOB_GRIEFING_ENABLED: &str = "mob_griefing.enabled";
pub const KEY_MOB_GRIEFING_PREVENT_CREEPER: &str = "mob_griefing.prevent_creeper";
pub const KEY_MOB_GRIEFING_PREVENT_ENDERMAN: &str = "mob_griefing.prevent_enderman";
pub const KEY_MOB_GRIEFING_PREVENT_GHAST: &str = "mob_griefing.prevent_ghast";
pub const KEY_MOB_GRIEFING_PREVENT_WITHER: &str = "mob_griefing.prevent_wither";
pub const KEY_MOB_GRIEFING_PREVENT_SILVERFISH: &str = "mob_griefing.prevent_silverfish";
pub const KEY_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS: &str = "mob_griefing.prevent_zombie_doors";

pub const KEY_DEATH_RECOVERY_ENABLED: &str = "death_recovery.enabled";
pub const KEY_DEATH_RECOVERY_SEND_COORDS: &str = "death_recovery.send_coordinates";
pub const KEY_DEATH_RECOVERY_DROP_LIFETIME: &str = "death_recovery.drop_lifetime";
pub const KEY_DEATH_RECOVERY_OWNER_ONLY: &str = "death_recovery.owner_only_pickup";

pub const KEY_GRINDSTONE_ENABLED: &str = "grindstone.enabled";
pub const KEY_GRINDSTONE_EXTRACT_MODE: &str = "grindstone.extract_mode";
pub const KEY_GRINDSTONE_CONSUME_ITEM: &str = "grindstone.consume_source_item";
pub const KEY_GRINDSTONE_ALLOW_CURSES: &str = "grindstone.allow_curses";

pub const KEY_SOULBOUND_ENABLED: &str = "soulbound.enabled";
pub const KEY_SOULBOUND_DECREMENT_LEVEL: &str = "soulbound.decrement_level";
pub const KEY_SOULBOUND_DURABILITY_PENALTY: &str = "soulbound.durability_penalty_percent";

pub const KEY_PET_PROTECTION_ENABLED: &str = "pet_protection.enabled";
pub const KEY_PET_PROTECTION_OWN_PETS: &str = "pet_protection.protect_own_pets";
pub const KEY_PET_PROTECTION_ALL_PETS: &str = "pet_protection.protect_all_tamed_pets";
pub const KEY_PET_PROTECTION_VILLAGERS: &str = "pet_protection.protect_villagers";

pub const KEY_FARMLAND_ENABLED: &str = "farmland.enabled";
pub const KEY_FARMLAND_MODE: &str = "farmland.mode";
pub const KEY_FARMLAND_PROTECT_MOBS: &str = "farmland.protect_from_mobs";

pub const KEY_BONEMEAL_ENABLED: &str = "bonemeal.enabled";
pub const KEY_BONEMEAL_SUGAR_CANE: &str = "bonemeal.sugar_cane";
pub const KEY_BONEMEAL_CACTUS: &str = "bonemeal.cactus";
pub const KEY_BONEMEAL_NETHER_WART: &str = "bonemeal.nether_wart";
pub const KEY_BONEMEAL_REPLICATE_FLOWERS: &str = "bonemeal.replicate_flowers";
pub const KEY_BONEMEAL_MAX_COLUMN_HEIGHT: &str = "bonemeal.max_column_height";

pub const KEY_ANVIL_ENABLED: &str = "anvil.enabled";
pub const KEY_ANVIL_MAX_COST: &str = "anvil.max_cost";
pub const KEY_ANVIL_CHEAP_RENAME: &str = "anvil.cheap_rename";
pub const KEY_ANVIL_MAX_REPAIR_PENALTY: &str = "anvil.max_repair_penalty";

pub const KEY_SILK_BUDDING_AMETHYST: &str = "silk_extras.budding_amethyst";
pub const KEY_SILK_REINFORCED_DEEPSLATE: &str = "silk_extras.reinforced_deepslate";
pub const KEY_SILK_SPAWNER: &str = "silk_extras.spawner";
pub const KEY_SINGLE_SLAB_ENABLED: &str = "single_slab.enabled";

pub const KEY_XP_CLUMP_ORBS: &str = "xp_mending.clump_orbs";
pub const KEY_XP_BOTTLING: &str = "xp_mending.xp_bottling";
pub const KEY_XP_BOTTLE_COST: &str = "xp_mending.bottle_xp_cost";
pub const KEY_MENDING_MULTIPLIER: &str = "xp_mending.mending_multiplier";

pub const KEY_SLEEP_ENABLED: &str = "sleep.enabled";
pub const KEY_SLEEP_MODE: &str = "sleep.mode";
pub const KEY_SLEEP_PERCENTAGE: &str = "sleep.percentage";
pub const KEY_PHANTOM_MODE: &str = "sleep.phantom_mode";
pub const KEY_PHANTOM_MAX_GROUP: &str = "sleep.phantom_max_group";

pub const KEY_HOTBAR_REFILL_ENABLED: &str = "hotbar_refill.enabled";
pub const KEY_HOTBAR_REFILL_BLOCKS_FOOD: &str = "hotbar_refill.blocks_and_food";
pub const KEY_HOTBAR_REFILL_BROKEN_TOOLS: &str = "hotbar_refill.broken_tools";

pub const KEY_CROP_HARVEST_ENABLED: &str = "crop_harvest.enabled";
pub const KEY_CROP_HARVEST_HOE_AOE: &str = "crop_harvest.hoe_aoe";
pub const KEY_CROP_HARVEST_REQUIRE_SEED: &str = "crop_harvest.require_seed_replant";

pub const KEY_INTERACTIONS_DOUBLE_DOORS: &str = "interactions.double_doors";
pub const KEY_INTERACTIONS_SYNC_TRAPDOORS: &str = "interactions.sync_trapdoors";
pub const KEY_INTERACTIONS_SYNC_FENCE_GATES: &str = "interactions.sync_fence_gates";
pub const KEY_INTERACTIONS_CLICK_THROUGH_SIGNS: &str = "interactions.click_through_signs";
pub const KEY_INTERACTIONS_CLICK_THROUGH_FRAMES: &str = "interactions.click_through_item_frames";

pub const SNEAK_MODE_OPTIONS: [&str; 3] = [
    "horizon_qol.setting.tree_felling.sneak_mode.invert",
    "horizon_qol.setting.tree_felling.sneak_mode.require",
    "horizon_qol.setting.tree_felling.sneak_mode.always",
];

pub const DROP_LIFETIME_OPTIONS: [&str; 4] = [
    "horizon_qol.setting.death_recovery.drop_lifetime.vanilla",
    "horizon_qol.setting.death_recovery.drop_lifetime.extended_15m",
    "horizon_qol.setting.death_recovery.drop_lifetime.extended_30m",
    "horizon_qol.setting.death_recovery.drop_lifetime.unlimited",
];

pub const EXTRACT_MODE_OPTIONS: [&str; 2] = [
    "horizon_qol.setting.grindstone.extract_mode.first",
    "horizon_qol.setting.grindstone.extract_mode.all",
];

pub const FARMLAND_MODE_OPTIONS: [&str; 3] = [
    "horizon_qol.setting.farmland.mode.feather_falling",
    "horizon_qol.setting.farmland.mode.players",
    "horizon_qol.setting.farmland.mode.always",
];

pub const SLEEP_MODE_OPTIONS: [&str; 2] = [
    "horizon_qol.setting.sleep.mode.percentage",
    "horizon_qol.setting.sleep.mode.single_player",
];

pub const PHANTOM_MODE_OPTIONS: [&str; 3] = [
    "horizon_qol.setting.sleep.phantom_mode.vanilla",
    "horizon_qol.setting.sleep.phantom_mode.capped",
    "horizon_qol.setting.sleep.phantom_mode.disabled",
];

pub const DEFAULT_TREE_FELLING_ENABLED: bool = true;
pub const DEFAULT_SNEAK_MODE: SneakMode = SneakMode::Always;
pub const DEFAULT_REQUIRE_AXE: bool = true;
pub const DEFAULT_REQUIRE_LEAVES: bool = true;
pub const DEFAULT_MAX_LOGS: f64 = 128.0;
pub const DEFAULT_MERGE_DROPS: bool = true;
pub const DEFAULT_MODDED_TREES: bool = true;

pub const DEFAULT_SAPLING_REPLANT_ENABLED: bool = true;
pub const DEFAULT_SAPLING_REPLANT_ON_FELL: bool = true;
pub const DEFAULT_SAPLING_REPLANT_ON_DESPAWN: bool = true;

pub const DEFAULT_LEAF_DECAY_ENABLED: bool = true;
pub const DEFAULT_DECAY_DELAY_TICKS: f64 = 10.0;
pub const DEFAULT_DECAY_BLOCKS_PER_TICK: f64 = 6.0;
pub const DEFAULT_DECAY_RADIUS: f64 = 7.0;

pub const DEFAULT_VEIN_MINING_ENABLED: bool = true;
pub const DEFAULT_VEIN_MINING_MERGE_DROPS: bool = true;
pub const DEFAULT_VEIN_MINING_MATCH_ORE_SUFFIX: bool = true;

pub const DEFAULT_ORE_VEINS_ENABLED: bool = true;
pub const DEFAULT_ORE_VEINS_RICHNESS: f64 = 1.75;
pub const DEFAULT_ORE_VEINS_THIN_BLOBS: bool = true;
pub const DEFAULT_ORE_VEINS_INTERTWINE: bool = true;
pub const DEFAULT_ORE_VEINS_MAX_Y_DRIFT: f64 = 4.0;
pub const DEFAULT_ORE_VEINS_AIR_EXPOSURE_DISCARD: f64 = 0.5;
pub const DEFAULT_ORE_VEINS_MATCH_ORE_SUFFIX: bool = true;

pub const DEFAULT_AUTO_SMELT_ENABLED: bool = true;
pub const DEFAULT_AUTO_SMELT_AWARD_XP: bool = true;
pub const DEFAULT_AUTO_SMELT_RESPECT_FORTUNE: bool = true;

pub const DEFAULT_MOB_GRIEFING_ENABLED: bool = true;
pub const DEFAULT_MOB_GRIEFING_PREVENT_CREEPER: bool = true;
pub const DEFAULT_MOB_GRIEFING_PREVENT_ENDERMAN: bool = true;
pub const DEFAULT_MOB_GRIEFING_PREVENT_GHAST: bool = false;
pub const DEFAULT_MOB_GRIEFING_PREVENT_WITHER: bool = false;
pub const DEFAULT_MOB_GRIEFING_PREVENT_SILVERFISH: bool = false;
pub const DEFAULT_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS: bool = false;

pub const DEFAULT_DEATH_RECOVERY_ENABLED: bool = true;
pub const DEFAULT_DEATH_RECOVERY_SEND_COORDS: bool = true;
pub const DEFAULT_DEATH_RECOVERY_DROP_LIFETIME: DropLifetime = DropLifetime::Unlimited;
pub const DEFAULT_DEATH_RECOVERY_OWNER_ONLY: bool = false;

pub const DEFAULT_GRINDSTONE_ENABLED: bool = true;
pub const DEFAULT_GRINDSTONE_EXTRACT_MODE: ExtractMode = ExtractMode::First;
pub const DEFAULT_GRINDSTONE_CONSUME_ITEM: bool = false;
pub const DEFAULT_GRINDSTONE_ALLOW_CURSES: bool = false;

pub const DEFAULT_SOULBOUND_ENABLED: bool = true;
pub const DEFAULT_SOULBOUND_DECREMENT_LEVEL: bool = true;
pub const DEFAULT_SOULBOUND_DURABILITY_PENALTY: f64 = 10.0;

pub const DEFAULT_PET_PROTECTION_ENABLED: bool = true;
pub const DEFAULT_PET_PROTECTION_OWN_PETS: bool = true;
pub const DEFAULT_PET_PROTECTION_ALL_PETS: bool = false;
pub const DEFAULT_PET_PROTECTION_VILLAGERS: bool = true;

pub const DEFAULT_FARMLAND_ENABLED: bool = true;
pub const DEFAULT_FARMLAND_MODE: FarmlandMode = FarmlandMode::FeatherFalling;
pub const DEFAULT_FARMLAND_PROTECT_MOBS: bool = true;

pub const DEFAULT_BONEMEAL_ENABLED: bool = true;
pub const DEFAULT_BONEMEAL_SUGAR_CANE: bool = true;
pub const DEFAULT_BONEMEAL_CACTUS: bool = true;
pub const DEFAULT_BONEMEAL_NETHER_WART: bool = true;
pub const DEFAULT_BONEMEAL_REPLICATE_FLOWERS: bool = true;
pub const DEFAULT_BONEMEAL_MAX_COLUMN_HEIGHT: f64 = 3.0;

pub const DEFAULT_ANVIL_ENABLED: bool = true;
pub const DEFAULT_ANVIL_MAX_COST: f64 = 39.0;
pub const DEFAULT_ANVIL_CHEAP_RENAME: bool = true;
pub const DEFAULT_ANVIL_MAX_REPAIR_PENALTY: f64 = 15.0;

pub const DEFAULT_SILK_BUDDING_AMETHYST: bool = true;
pub const DEFAULT_SILK_REINFORCED_DEEPSLATE: bool = false;
pub const DEFAULT_SILK_SPAWNER: bool = false;
pub const DEFAULT_SINGLE_SLAB_ENABLED: bool = true;

pub const DEFAULT_XP_CLUMP_ORBS: bool = true;
pub const DEFAULT_XP_BOTTLING: bool = true;
pub const DEFAULT_XP_BOTTLE_COST: f64 = 11.0;
pub const DEFAULT_MENDING_MULTIPLIER: f64 = 1.0;

pub const DEFAULT_SLEEP_ENABLED: bool = true;
pub const DEFAULT_SLEEP_MODE: SleepMode = SleepMode::Percentage;
pub const DEFAULT_SLEEP_PERCENTAGE: f64 = 50.0;
pub const DEFAULT_PHANTOM_MODE: PhantomMode = PhantomMode::Vanilla;
pub const DEFAULT_PHANTOM_MAX_GROUP: f64 = 2.0;

pub const DEFAULT_HOTBAR_REFILL_ENABLED: bool = true;
pub const DEFAULT_HOTBAR_REFILL_BLOCKS_FOOD: bool = true;
pub const DEFAULT_HOTBAR_REFILL_BROKEN_TOOLS: bool = true;

pub const DEFAULT_CROP_HARVEST_ENABLED: bool = true;
pub const DEFAULT_CROP_HARVEST_HOE_AOE: bool = true;
pub const DEFAULT_CROP_HARVEST_REQUIRE_SEED: bool = true;

pub const DEFAULT_INTERACTIONS_DOUBLE_DOORS: bool = true;
pub const DEFAULT_INTERACTIONS_SYNC_TRAPDOORS: bool = true;
pub const DEFAULT_INTERACTIONS_SYNC_FENCE_GATES: bool = true;
pub const DEFAULT_INTERACTIONS_CLICK_THROUGH_SIGNS: bool = true;
pub const DEFAULT_INTERACTIONS_CLICK_THROUGH_FRAMES: bool = true;

/// Controls how Sneak interacts with tree felling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SneakMode {
    /// Fell trees normally; hold Sneak to chop a single log.
    Invert = 0,
    /// Chop single logs normally; hold Sneak to fell the whole tree.
    Require = 1,
    /// Always fell trees regardless of Sneak state.
    Always = 2,
}

impl SneakMode {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Invert),
            1 => Some(Self::Require),
            2 => Some(Self::Always),
            _ => None,
        }
    }

    pub fn parse_stored(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Ok(index) = trimmed.parse::<usize>() {
            return Self::from_index(index);
        }
        match trimmed {
            "invert" | "horizon_qol.setting.tree_felling.sneak_mode.invert" => Some(Self::Invert),
            "require" | "horizon_qol.setting.tree_felling.sneak_mode.require" => {
                Some(Self::Require)
            }
            "always" | "horizon_qol.setting.tree_felling.sneak_mode.always" => Some(Self::Always),
            _ => None,
        }
    }
}

/// Snapshot of runtime settings read from the host.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RuntimeSettings {
    pub tree_felling_enabled: bool,
    pub sneak_mode: SneakMode,
    pub require_axe: bool,
    pub require_leaves: bool,
    pub max_logs: usize,
    pub merge_drops: bool,
    pub modded_trees: bool,
    pub sapling_replant_enabled: bool,
    pub sapling_replant_on_fell: bool,
    pub sapling_replant_on_despawn: bool,
    pub fast_leaf_decay_enabled: bool,
    pub decay_delay_ticks: i64,
    pub decay_blocks_per_tick: usize,
    pub decay_radius: i32,
    pub vein_mining_enabled: bool,
    pub vein_mining_merge_drops: bool,
    pub vein_mining_match_ore_suffix: bool,
    pub ore_veins_enabled: bool,
    pub ore_veins_richness: f64,
    pub ore_veins_thin_blobs: bool,
    pub ore_veins_intertwine_ores: bool,
    pub ore_veins_max_y_drift: i32,
    pub ore_veins_air_exposure_discard: f64,
    pub ore_veins_match_ore_suffix: bool,
    pub auto_smelt_enabled: bool,
    pub auto_smelt_award_xp: bool,
    pub auto_smelt_respect_fortune: bool,
    pub mob_griefing_enabled: bool,
    pub mob_griefing_prevent_creeper: bool,
    pub mob_griefing_prevent_enderman: bool,
    pub mob_griefing_prevent_ghast: bool,
    pub mob_griefing_prevent_wither: bool,
    pub mob_griefing_prevent_silverfish: bool,
    pub mob_griefing_prevent_zombie_doors: bool,
    pub death_recovery_enabled: bool,
    pub death_recovery_send_coords: bool,
    pub death_recovery_drop_lifetime: DropLifetime,
    pub death_recovery_owner_only: bool,
    pub grindstone_enabled: bool,
    pub grindstone_extract_mode: ExtractMode,
    pub grindstone_consume_item: bool,
    pub grindstone_allow_curses: bool,
    pub soulbound_enabled: bool,
    pub soulbound_decrement_level: bool,
    pub soulbound_durability_penalty_percent: u32,
    pub pet_protection_enabled: bool,
    pub pet_protection_own_pets: bool,
    pub pet_protection_all_pets: bool,
    pub pet_protection_villagers: bool,
    pub farmland_enabled: bool,
    pub farmland_mode: FarmlandMode,
    pub farmland_protect_from_mobs: bool,
    pub bonemeal_enabled: bool,
    pub bonemeal_sugar_cane: bool,
    pub bonemeal_cactus: bool,
    pub bonemeal_nether_wart: bool,
    pub bonemeal_replicate_flowers: bool,
    pub bonemeal_max_column_height: u32,
    pub anvil_enabled: bool,
    pub anvil_max_cost: i32,
    pub anvil_cheap_rename: bool,
    pub anvil_max_repair_penalty: i32,
    pub silk_budding_amethyst: bool,
    pub silk_reinforced_deepslate: bool,
    pub silk_spawner: bool,
    pub single_slab_enabled: bool,
    pub xp_clump_orbs: bool,
    pub xp_bottling: bool,
    pub xp_bottle_cost: i32,
    pub mending_multiplier: f64,
    pub sleep_enabled: bool,
    pub sleep_mode: SleepMode,
    pub sleep_percentage: i32,
    pub phantom_mode: PhantomMode,
    pub phantom_max_group: i32,
    pub hotbar_refill_enabled: bool,
    pub hotbar_refill_blocks_food: bool,
    pub hotbar_refill_broken_tools: bool,
    pub crop_harvest_enabled: bool,
    pub crop_harvest_hoe_aoe: bool,
    pub crop_harvest_require_seed_replant: bool,
    pub double_doors: bool,
    pub sync_trapdoors: bool,
    pub sync_fence_gates: bool,
    pub click_through_signs: bool,
    pub click_through_item_frames: bool,
}

impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            tree_felling_enabled: DEFAULT_TREE_FELLING_ENABLED,
            sneak_mode: DEFAULT_SNEAK_MODE,
            require_axe: DEFAULT_REQUIRE_AXE,
            require_leaves: DEFAULT_REQUIRE_LEAVES,
            max_logs: DEFAULT_MAX_LOGS as usize,
            merge_drops: DEFAULT_MERGE_DROPS,
            modded_trees: DEFAULT_MODDED_TREES,
            sapling_replant_enabled: DEFAULT_SAPLING_REPLANT_ENABLED,
            sapling_replant_on_fell: DEFAULT_SAPLING_REPLANT_ON_FELL,
            sapling_replant_on_despawn: DEFAULT_SAPLING_REPLANT_ON_DESPAWN,
            fast_leaf_decay_enabled: DEFAULT_LEAF_DECAY_ENABLED,
            decay_delay_ticks: DEFAULT_DECAY_DELAY_TICKS as i64,
            decay_blocks_per_tick: DEFAULT_DECAY_BLOCKS_PER_TICK as usize,
            decay_radius: DEFAULT_DECAY_RADIUS as i32,
            vein_mining_enabled: DEFAULT_VEIN_MINING_ENABLED,
            vein_mining_merge_drops: DEFAULT_VEIN_MINING_MERGE_DROPS,
            vein_mining_match_ore_suffix: DEFAULT_VEIN_MINING_MATCH_ORE_SUFFIX,
            ore_veins_enabled: DEFAULT_ORE_VEINS_ENABLED,
            ore_veins_richness: DEFAULT_ORE_VEINS_RICHNESS,
            ore_veins_thin_blobs: DEFAULT_ORE_VEINS_THIN_BLOBS,
            ore_veins_intertwine_ores: DEFAULT_ORE_VEINS_INTERTWINE,
            ore_veins_max_y_drift: DEFAULT_ORE_VEINS_MAX_Y_DRIFT as i32,
            ore_veins_air_exposure_discard: DEFAULT_ORE_VEINS_AIR_EXPOSURE_DISCARD,
            ore_veins_match_ore_suffix: DEFAULT_ORE_VEINS_MATCH_ORE_SUFFIX,
            auto_smelt_enabled: DEFAULT_AUTO_SMELT_ENABLED,
            auto_smelt_award_xp: DEFAULT_AUTO_SMELT_AWARD_XP,
            auto_smelt_respect_fortune: DEFAULT_AUTO_SMELT_RESPECT_FORTUNE,
            mob_griefing_enabled: DEFAULT_MOB_GRIEFING_ENABLED,
            mob_griefing_prevent_creeper: DEFAULT_MOB_GRIEFING_PREVENT_CREEPER,
            mob_griefing_prevent_enderman: DEFAULT_MOB_GRIEFING_PREVENT_ENDERMAN,
            mob_griefing_prevent_ghast: DEFAULT_MOB_GRIEFING_PREVENT_GHAST,
            mob_griefing_prevent_wither: DEFAULT_MOB_GRIEFING_PREVENT_WITHER,
            mob_griefing_prevent_silverfish: DEFAULT_MOB_GRIEFING_PREVENT_SILVERFISH,
            mob_griefing_prevent_zombie_doors: DEFAULT_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS,
            death_recovery_enabled: DEFAULT_DEATH_RECOVERY_ENABLED,
            death_recovery_send_coords: DEFAULT_DEATH_RECOVERY_SEND_COORDS,
            death_recovery_drop_lifetime: DEFAULT_DEATH_RECOVERY_DROP_LIFETIME,
            death_recovery_owner_only: DEFAULT_DEATH_RECOVERY_OWNER_ONLY,
            grindstone_enabled: DEFAULT_GRINDSTONE_ENABLED,
            grindstone_extract_mode: DEFAULT_GRINDSTONE_EXTRACT_MODE,
            grindstone_consume_item: DEFAULT_GRINDSTONE_CONSUME_ITEM,
            grindstone_allow_curses: DEFAULT_GRINDSTONE_ALLOW_CURSES,
            soulbound_enabled: DEFAULT_SOULBOUND_ENABLED,
            soulbound_decrement_level: DEFAULT_SOULBOUND_DECREMENT_LEVEL,
            soulbound_durability_penalty_percent: DEFAULT_SOULBOUND_DURABILITY_PENALTY as u32,
            pet_protection_enabled: DEFAULT_PET_PROTECTION_ENABLED,
            pet_protection_own_pets: DEFAULT_PET_PROTECTION_OWN_PETS,
            pet_protection_all_pets: DEFAULT_PET_PROTECTION_ALL_PETS,
            pet_protection_villagers: DEFAULT_PET_PROTECTION_VILLAGERS,
            farmland_enabled: DEFAULT_FARMLAND_ENABLED,
            farmland_mode: DEFAULT_FARMLAND_MODE,
            farmland_protect_from_mobs: DEFAULT_FARMLAND_PROTECT_MOBS,
            bonemeal_enabled: DEFAULT_BONEMEAL_ENABLED,
            bonemeal_sugar_cane: DEFAULT_BONEMEAL_SUGAR_CANE,
            bonemeal_cactus: DEFAULT_BONEMEAL_CACTUS,
            bonemeal_nether_wart: DEFAULT_BONEMEAL_NETHER_WART,
            bonemeal_replicate_flowers: DEFAULT_BONEMEAL_REPLICATE_FLOWERS,
            bonemeal_max_column_height: DEFAULT_BONEMEAL_MAX_COLUMN_HEIGHT as u32,
            anvil_enabled: DEFAULT_ANVIL_ENABLED,
            anvil_max_cost: DEFAULT_ANVIL_MAX_COST as i32,
            anvil_cheap_rename: DEFAULT_ANVIL_CHEAP_RENAME,
            anvil_max_repair_penalty: DEFAULT_ANVIL_MAX_REPAIR_PENALTY as i32,
            silk_budding_amethyst: DEFAULT_SILK_BUDDING_AMETHYST,
            silk_reinforced_deepslate: DEFAULT_SILK_REINFORCED_DEEPSLATE,
            silk_spawner: DEFAULT_SILK_SPAWNER,
            single_slab_enabled: DEFAULT_SINGLE_SLAB_ENABLED,
            xp_clump_orbs: DEFAULT_XP_CLUMP_ORBS,
            xp_bottling: DEFAULT_XP_BOTTLING,
            xp_bottle_cost: DEFAULT_XP_BOTTLE_COST as i32,
            mending_multiplier: DEFAULT_MENDING_MULTIPLIER,
            sleep_enabled: DEFAULT_SLEEP_ENABLED,
            sleep_mode: DEFAULT_SLEEP_MODE,
            sleep_percentage: DEFAULT_SLEEP_PERCENTAGE as i32,
            phantom_mode: DEFAULT_PHANTOM_MODE,
            phantom_max_group: DEFAULT_PHANTOM_MAX_GROUP as i32,
            hotbar_refill_enabled: DEFAULT_HOTBAR_REFILL_ENABLED,
            hotbar_refill_blocks_food: DEFAULT_HOTBAR_REFILL_BLOCKS_FOOD,
            hotbar_refill_broken_tools: DEFAULT_HOTBAR_REFILL_BROKEN_TOOLS,
            crop_harvest_enabled: DEFAULT_CROP_HARVEST_ENABLED,
            crop_harvest_hoe_aoe: DEFAULT_CROP_HARVEST_HOE_AOE,
            crop_harvest_require_seed_replant: DEFAULT_CROP_HARVEST_REQUIRE_SEED,
            double_doors: DEFAULT_INTERACTIONS_DOUBLE_DOORS,
            sync_trapdoors: DEFAULT_INTERACTIONS_SYNC_TRAPDOORS,
            sync_fence_gates: DEFAULT_INTERACTIONS_SYNC_FENCE_GATES,
            click_through_signs: DEFAULT_INTERACTIONS_CLICK_THROUGH_SIGNS,
            click_through_item_frames: DEFAULT_INTERACTIONS_CLICK_THROUGH_FRAMES,
        }
    }
}

impl RuntimeSettings {
    /// Reads all mod settings from `host`, falling back to defaults for missing or invalid values.
    pub fn read(host: &dyn ServerHost) -> Self {
        Self::read_with(|key| host.setting(MOD_ID, key))
    }

    /// Reads all mod settings from a read-only `Host`, falling back to defaults.
    pub fn read_host(host: &dyn Host) -> Self {
        Self::read_with(|key| host.setting(MOD_ID, key))
    }

    fn read_with(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            tree_felling_enabled: read_bool(
                &get,
                KEY_TREE_FELLING_ENABLED,
                DEFAULT_TREE_FELLING_ENABLED,
            ),
            sneak_mode: get(KEY_SNEAK_MODE)
                .and_then(|raw| SneakMode::parse_stored(&raw))
                .unwrap_or(DEFAULT_SNEAK_MODE),
            require_axe: read_bool(&get, KEY_REQUIRE_AXE, DEFAULT_REQUIRE_AXE),
            require_leaves: read_bool(&get, KEY_REQUIRE_LEAVES, DEFAULT_REQUIRE_LEAVES),
            max_logs: read_f64_clamped(&get, KEY_MAX_LOGS, 8.0, 256.0, DEFAULT_MAX_LOGS).round()
                as usize,
            merge_drops: read_bool(&get, KEY_MERGE_DROPS, DEFAULT_MERGE_DROPS),
            modded_trees: read_bool(&get, KEY_MODDED_TREES, DEFAULT_MODDED_TREES),
            sapling_replant_enabled: read_bool(
                &get,
                KEY_SAPLING_REPLANT_ENABLED,
                DEFAULT_SAPLING_REPLANT_ENABLED,
            ),
            sapling_replant_on_fell: read_bool(
                &get,
                KEY_SAPLING_REPLANT_ON_FELL,
                DEFAULT_SAPLING_REPLANT_ON_FELL,
            ),
            sapling_replant_on_despawn: read_bool(
                &get,
                KEY_SAPLING_REPLANT_ON_DESPAWN,
                DEFAULT_SAPLING_REPLANT_ON_DESPAWN,
            ),
            fast_leaf_decay_enabled: read_bool(
                &get,
                KEY_LEAF_DECAY_ENABLED,
                DEFAULT_LEAF_DECAY_ENABLED,
            ),
            decay_delay_ticks: read_f64_clamped(
                &get,
                KEY_DECAY_DELAY_TICKS,
                2.0,
                40.0,
                DEFAULT_DECAY_DELAY_TICKS,
            )
            .round() as i64,
            decay_blocks_per_tick: read_f64_clamped(
                &get,
                KEY_DECAY_BLOCKS_PER_TICK,
                1.0,
                32.0,
                DEFAULT_DECAY_BLOCKS_PER_TICK,
            )
            .round() as usize,
            decay_radius: read_f64_clamped(&get, KEY_DECAY_RADIUS, 3.0, 12.0, DEFAULT_DECAY_RADIUS)
                .round() as i32,
            vein_mining_enabled: read_bool(
                &get,
                KEY_VEIN_MINING_ENABLED,
                DEFAULT_VEIN_MINING_ENABLED,
            ),
            vein_mining_merge_drops: read_bool(
                &get,
                KEY_VEIN_MINING_MERGE_DROPS,
                DEFAULT_VEIN_MINING_MERGE_DROPS,
            ),
            vein_mining_match_ore_suffix: read_bool(
                &get,
                KEY_VEIN_MINING_MATCH_ORE_SUFFIX,
                DEFAULT_VEIN_MINING_MATCH_ORE_SUFFIX,
            ),
            ore_veins_enabled: read_bool(&get, KEY_ORE_VEINS_ENABLED, DEFAULT_ORE_VEINS_ENABLED),
            ore_veins_richness: read_f64_clamped(
                &get,
                KEY_ORE_VEINS_RICHNESS,
                1.0,
                3.0,
                DEFAULT_ORE_VEINS_RICHNESS,
            ),
            ore_veins_thin_blobs: read_bool(
                &get,
                KEY_ORE_VEINS_THIN_BLOBS,
                DEFAULT_ORE_VEINS_THIN_BLOBS,
            ),
            ore_veins_intertwine_ores: read_bool(
                &get,
                KEY_ORE_VEINS_INTERTWINE,
                DEFAULT_ORE_VEINS_INTERTWINE,
            ),
            ore_veins_max_y_drift: read_f64_clamped(
                &get,
                KEY_ORE_VEINS_MAX_Y_DRIFT,
                1.0,
                12.0,
                DEFAULT_ORE_VEINS_MAX_Y_DRIFT,
            )
            .round() as i32,
            ore_veins_air_exposure_discard: read_f64_clamped(
                &get,
                KEY_ORE_VEINS_AIR_EXPOSURE_DISCARD,
                0.0,
                1.0,
                DEFAULT_ORE_VEINS_AIR_EXPOSURE_DISCARD,
            ),
            ore_veins_match_ore_suffix: read_bool(
                &get,
                KEY_ORE_VEINS_MATCH_ORE_SUFFIX,
                DEFAULT_ORE_VEINS_MATCH_ORE_SUFFIX,
            ),
            auto_smelt_enabled: read_bool(&get, KEY_AUTO_SMELT_ENABLED, DEFAULT_AUTO_SMELT_ENABLED),
            auto_smelt_award_xp: read_bool(
                &get,
                KEY_AUTO_SMELT_AWARD_XP,
                DEFAULT_AUTO_SMELT_AWARD_XP,
            ),
            auto_smelt_respect_fortune: read_bool(
                &get,
                KEY_AUTO_SMELT_RESPECT_FORTUNE,
                DEFAULT_AUTO_SMELT_RESPECT_FORTUNE,
            ),
            mob_griefing_enabled: read_bool(
                &get,
                KEY_MOB_GRIEFING_ENABLED,
                DEFAULT_MOB_GRIEFING_ENABLED,
            ),
            mob_griefing_prevent_creeper: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_CREEPER,
                DEFAULT_MOB_GRIEFING_PREVENT_CREEPER,
            ),
            mob_griefing_prevent_enderman: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_ENDERMAN,
                DEFAULT_MOB_GRIEFING_PREVENT_ENDERMAN,
            ),
            mob_griefing_prevent_ghast: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_GHAST,
                DEFAULT_MOB_GRIEFING_PREVENT_GHAST,
            ),
            mob_griefing_prevent_wither: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_WITHER,
                DEFAULT_MOB_GRIEFING_PREVENT_WITHER,
            ),
            mob_griefing_prevent_silverfish: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_SILVERFISH,
                DEFAULT_MOB_GRIEFING_PREVENT_SILVERFISH,
            ),
            mob_griefing_prevent_zombie_doors: read_bool(
                &get,
                KEY_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS,
                DEFAULT_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS,
            ),
            death_recovery_enabled: read_bool(
                &get,
                KEY_DEATH_RECOVERY_ENABLED,
                DEFAULT_DEATH_RECOVERY_ENABLED,
            ),
            death_recovery_send_coords: read_bool(
                &get,
                KEY_DEATH_RECOVERY_SEND_COORDS,
                DEFAULT_DEATH_RECOVERY_SEND_COORDS,
            ),
            death_recovery_drop_lifetime: get(KEY_DEATH_RECOVERY_DROP_LIFETIME)
                .and_then(|raw| DropLifetime::parse_stored(&raw))
                .unwrap_or(DEFAULT_DEATH_RECOVERY_DROP_LIFETIME),
            death_recovery_owner_only: read_bool(
                &get,
                KEY_DEATH_RECOVERY_OWNER_ONLY,
                DEFAULT_DEATH_RECOVERY_OWNER_ONLY,
            ),
            grindstone_enabled: read_bool(&get, KEY_GRINDSTONE_ENABLED, DEFAULT_GRINDSTONE_ENABLED),
            grindstone_extract_mode: get(KEY_GRINDSTONE_EXTRACT_MODE)
                .and_then(|raw| ExtractMode::parse_stored(&raw))
                .unwrap_or(DEFAULT_GRINDSTONE_EXTRACT_MODE),
            grindstone_consume_item: read_bool(
                &get,
                KEY_GRINDSTONE_CONSUME_ITEM,
                DEFAULT_GRINDSTONE_CONSUME_ITEM,
            ),
            grindstone_allow_curses: read_bool(
                &get,
                KEY_GRINDSTONE_ALLOW_CURSES,
                DEFAULT_GRINDSTONE_ALLOW_CURSES,
            ),
            soulbound_enabled: read_bool(&get, KEY_SOULBOUND_ENABLED, DEFAULT_SOULBOUND_ENABLED),
            soulbound_decrement_level: read_bool(
                &get,
                KEY_SOULBOUND_DECREMENT_LEVEL,
                DEFAULT_SOULBOUND_DECREMENT_LEVEL,
            ),
            soulbound_durability_penalty_percent: read_f64_clamped(
                &get,
                KEY_SOULBOUND_DURABILITY_PENALTY,
                0.0,
                50.0,
                DEFAULT_SOULBOUND_DURABILITY_PENALTY,
            )
            .round() as u32,
            pet_protection_enabled: read_bool(
                &get,
                KEY_PET_PROTECTION_ENABLED,
                DEFAULT_PET_PROTECTION_ENABLED,
            ),
            pet_protection_own_pets: read_bool(
                &get,
                KEY_PET_PROTECTION_OWN_PETS,
                DEFAULT_PET_PROTECTION_OWN_PETS,
            ),
            pet_protection_all_pets: read_bool(
                &get,
                KEY_PET_PROTECTION_ALL_PETS,
                DEFAULT_PET_PROTECTION_ALL_PETS,
            ),
            pet_protection_villagers: read_bool(
                &get,
                KEY_PET_PROTECTION_VILLAGERS,
                DEFAULT_PET_PROTECTION_VILLAGERS,
            ),
            farmland_enabled: read_bool(&get, KEY_FARMLAND_ENABLED, DEFAULT_FARMLAND_ENABLED),
            farmland_mode: get(KEY_FARMLAND_MODE)
                .and_then(|raw| FarmlandMode::parse_stored(&raw))
                .unwrap_or(DEFAULT_FARMLAND_MODE),
            farmland_protect_from_mobs: read_bool(
                &get,
                KEY_FARMLAND_PROTECT_MOBS,
                DEFAULT_FARMLAND_PROTECT_MOBS,
            ),
            bonemeal_enabled: read_bool(&get, KEY_BONEMEAL_ENABLED, DEFAULT_BONEMEAL_ENABLED),
            bonemeal_sugar_cane: read_bool(
                &get,
                KEY_BONEMEAL_SUGAR_CANE,
                DEFAULT_BONEMEAL_SUGAR_CANE,
            ),
            bonemeal_cactus: read_bool(&get, KEY_BONEMEAL_CACTUS, DEFAULT_BONEMEAL_CACTUS),
            bonemeal_nether_wart: read_bool(
                &get,
                KEY_BONEMEAL_NETHER_WART,
                DEFAULT_BONEMEAL_NETHER_WART,
            ),
            bonemeal_replicate_flowers: read_bool(
                &get,
                KEY_BONEMEAL_REPLICATE_FLOWERS,
                DEFAULT_BONEMEAL_REPLICATE_FLOWERS,
            ),
            bonemeal_max_column_height: read_f64_clamped(
                &get,
                KEY_BONEMEAL_MAX_COLUMN_HEIGHT,
                3.0,
                16.0,
                DEFAULT_BONEMEAL_MAX_COLUMN_HEIGHT,
            )
            .round() as u32,
            anvil_enabled: read_bool(&get, KEY_ANVIL_ENABLED, DEFAULT_ANVIL_ENABLED),
            anvil_max_cost: read_f64_clamped(
                &get,
                KEY_ANVIL_MAX_COST,
                10.0,
                39.0,
                DEFAULT_ANVIL_MAX_COST,
            )
            .round() as i32,
            anvil_cheap_rename: read_bool(&get, KEY_ANVIL_CHEAP_RENAME, DEFAULT_ANVIL_CHEAP_RENAME),
            anvil_max_repair_penalty: read_f64_clamped(
                &get,
                KEY_ANVIL_MAX_REPAIR_PENALTY,
                0.0,
                31.0,
                DEFAULT_ANVIL_MAX_REPAIR_PENALTY,
            )
            .round() as i32,
            silk_budding_amethyst: read_bool(
                &get,
                KEY_SILK_BUDDING_AMETHYST,
                DEFAULT_SILK_BUDDING_AMETHYST,
            ),
            silk_reinforced_deepslate: read_bool(
                &get,
                KEY_SILK_REINFORCED_DEEPSLATE,
                DEFAULT_SILK_REINFORCED_DEEPSLATE,
            ),
            silk_spawner: read_bool(&get, KEY_SILK_SPAWNER, DEFAULT_SILK_SPAWNER),
            single_slab_enabled: read_bool(
                &get,
                KEY_SINGLE_SLAB_ENABLED,
                DEFAULT_SINGLE_SLAB_ENABLED,
            ),
            xp_clump_orbs: read_bool(&get, KEY_XP_CLUMP_ORBS, DEFAULT_XP_CLUMP_ORBS),
            xp_bottling: read_bool(&get, KEY_XP_BOTTLING, DEFAULT_XP_BOTTLING),
            xp_bottle_cost: read_f64_clamped(
                &get,
                KEY_XP_BOTTLE_COST,
                7.0,
                30.0,
                DEFAULT_XP_BOTTLE_COST,
            )
            .round() as i32,
            mending_multiplier: read_f64_clamped(
                &get,
                KEY_MENDING_MULTIPLIER,
                1.0,
                3.0,
                DEFAULT_MENDING_MULTIPLIER,
            ),
            sleep_enabled: read_bool(&get, KEY_SLEEP_ENABLED, DEFAULT_SLEEP_ENABLED),
            sleep_mode: get(KEY_SLEEP_MODE)
                .and_then(|raw| SleepMode::parse_stored(&raw))
                .unwrap_or(DEFAULT_SLEEP_MODE),
            sleep_percentage: read_f64_clamped(
                &get,
                KEY_SLEEP_PERCENTAGE,
                1.0,
                100.0,
                DEFAULT_SLEEP_PERCENTAGE,
            )
            .round() as i32,
            phantom_mode: get(KEY_PHANTOM_MODE)
                .and_then(|raw| PhantomMode::parse_stored(&raw))
                .unwrap_or(DEFAULT_PHANTOM_MODE),
            phantom_max_group: read_f64_clamped(
                &get,
                KEY_PHANTOM_MAX_GROUP,
                1.0,
                4.0,
                DEFAULT_PHANTOM_MAX_GROUP,
            )
            .round() as i32,
            hotbar_refill_enabled: read_bool(
                &get,
                KEY_HOTBAR_REFILL_ENABLED,
                DEFAULT_HOTBAR_REFILL_ENABLED,
            ),
            hotbar_refill_blocks_food: read_bool(
                &get,
                KEY_HOTBAR_REFILL_BLOCKS_FOOD,
                DEFAULT_HOTBAR_REFILL_BLOCKS_FOOD,
            ),
            hotbar_refill_broken_tools: read_bool(
                &get,
                KEY_HOTBAR_REFILL_BROKEN_TOOLS,
                DEFAULT_HOTBAR_REFILL_BROKEN_TOOLS,
            ),
            crop_harvest_enabled: read_bool(
                &get,
                KEY_CROP_HARVEST_ENABLED,
                DEFAULT_CROP_HARVEST_ENABLED,
            ),
            crop_harvest_hoe_aoe: read_bool(
                &get,
                KEY_CROP_HARVEST_HOE_AOE,
                DEFAULT_CROP_HARVEST_HOE_AOE,
            ),
            crop_harvest_require_seed_replant: read_bool(
                &get,
                KEY_CROP_HARVEST_REQUIRE_SEED,
                DEFAULT_CROP_HARVEST_REQUIRE_SEED,
            ),
            double_doors: read_bool(
                &get,
                KEY_INTERACTIONS_DOUBLE_DOORS,
                DEFAULT_INTERACTIONS_DOUBLE_DOORS,
            ),
            sync_trapdoors: read_bool(
                &get,
                KEY_INTERACTIONS_SYNC_TRAPDOORS,
                DEFAULT_INTERACTIONS_SYNC_TRAPDOORS,
            ),
            sync_fence_gates: read_bool(
                &get,
                KEY_INTERACTIONS_SYNC_FENCE_GATES,
                DEFAULT_INTERACTIONS_SYNC_FENCE_GATES,
            ),
            click_through_signs: read_bool(
                &get,
                KEY_INTERACTIONS_CLICK_THROUGH_SIGNS,
                DEFAULT_INTERACTIONS_CLICK_THROUGH_SIGNS,
            ),
            click_through_item_frames: read_bool(
                &get,
                KEY_INTERACTIONS_CLICK_THROUGH_FRAMES,
                DEFAULT_INTERACTIONS_CLICK_THROUGH_FRAMES,
            ),
        }
    }
}

fn read_bool(get: &impl Fn(&str) -> Option<String>, key: &str, default: bool) -> bool {
    get(key)
        .and_then(|raw| match raw.trim() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        })
        .unwrap_or(default)
}

fn read_f64_clamped(
    get: &impl Fn(&str) -> Option<String>,
    key: &str,
    min: f64,
    max: f64,
    default: f64,
) -> f64 {
    get(key)
        .and_then(|raw| raw.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value >= min && *value <= max)
        .unwrap_or(default)
}

/// Builds every setting spec exposed in Horizon's mod settings screen.
pub fn build_setting_specs() -> Vec<BuiltSettingSpec> {
    let mut builder = SettingSpecBuilder::new(MOD_ID);
    builder.group("tree_felling", |group| {
        group.toggle("enabled", DEFAULT_TREE_FELLING_ENABLED);
        group.choice(
            "sneak_mode",
            SNEAK_MODE_OPTIONS,
            DEFAULT_SNEAK_MODE as usize,
        );
        group.toggle("require_axe", DEFAULT_REQUIRE_AXE);
        group.toggle("require_leaves", DEFAULT_REQUIRE_LEAVES);
        group.range("max_logs", 8.0, 256.0, 8.0, DEFAULT_MAX_LOGS);
        group.toggle("merge_drops", DEFAULT_MERGE_DROPS);
        group.toggle("modded_trees", DEFAULT_MODDED_TREES);
    });
    builder.group("sapling_replant", |group| {
        group.toggle("enabled", DEFAULT_SAPLING_REPLANT_ENABLED);
        group.toggle("on_fell", DEFAULT_SAPLING_REPLANT_ON_FELL);
        group.toggle("on_despawn", DEFAULT_SAPLING_REPLANT_ON_DESPAWN);
    });
    builder.group("leaf_decay", |group| {
        group.toggle("enabled", DEFAULT_LEAF_DECAY_ENABLED);
        group.range("delay_ticks", 2.0, 40.0, 2.0, DEFAULT_DECAY_DELAY_TICKS);
        group.range(
            "blocks_per_tick",
            1.0,
            32.0,
            1.0,
            DEFAULT_DECAY_BLOCKS_PER_TICK,
        );
        group.range("radius", 3.0, 12.0, 1.0, DEFAULT_DECAY_RADIUS);
    });
    builder.group("vein_mining", |group| {
        group.toggle("enabled", DEFAULT_VEIN_MINING_ENABLED);
        group.toggle("merge_drops", DEFAULT_VEIN_MINING_MERGE_DROPS);
        group.toggle("match_ore_suffix", DEFAULT_VEIN_MINING_MATCH_ORE_SUFFIX);
    });
    builder.group("ore_veins", |group| {
        group.toggle("enabled", DEFAULT_ORE_VEINS_ENABLED);
        group.range("richness", 1.0, 3.0, 0.25, DEFAULT_ORE_VEINS_RICHNESS);
        group.toggle("thin_blobs", DEFAULT_ORE_VEINS_THIN_BLOBS);
        group.toggle("intertwine_ores", DEFAULT_ORE_VEINS_INTERTWINE);
        group.range("max_y_drift", 1.0, 12.0, 1.0, DEFAULT_ORE_VEINS_MAX_Y_DRIFT);
        group.range(
            "air_exposure_discard",
            0.0,
            1.0,
            0.1,
            DEFAULT_ORE_VEINS_AIR_EXPOSURE_DISCARD,
        );
        group.toggle("match_ore_suffix", DEFAULT_ORE_VEINS_MATCH_ORE_SUFFIX);
    });
    builder.group("auto_smelt", |group| {
        group.toggle("enabled", DEFAULT_AUTO_SMELT_ENABLED);
        group.toggle("award_xp", DEFAULT_AUTO_SMELT_AWARD_XP);
        group.toggle("respect_fortune", DEFAULT_AUTO_SMELT_RESPECT_FORTUNE);
    });
    builder.group("mob_griefing", |group| {
        group.toggle("enabled", DEFAULT_MOB_GRIEFING_ENABLED);
        group.toggle("prevent_creeper", DEFAULT_MOB_GRIEFING_PREVENT_CREEPER);
        group.toggle("prevent_enderman", DEFAULT_MOB_GRIEFING_PREVENT_ENDERMAN);
        group.toggle("prevent_ghast", DEFAULT_MOB_GRIEFING_PREVENT_GHAST);
        group.toggle("prevent_wither", DEFAULT_MOB_GRIEFING_PREVENT_WITHER);
        group.toggle(
            "prevent_silverfish",
            DEFAULT_MOB_GRIEFING_PREVENT_SILVERFISH,
        );
        group.toggle(
            "prevent_zombie_doors",
            DEFAULT_MOB_GRIEFING_PREVENT_ZOMBIE_DOORS,
        );
    });
    builder.group("death_recovery", |group| {
        group.toggle("enabled", DEFAULT_DEATH_RECOVERY_ENABLED);
        group.toggle("send_coordinates", DEFAULT_DEATH_RECOVERY_SEND_COORDS);
        group.choice(
            "drop_lifetime",
            DROP_LIFETIME_OPTIONS,
            DEFAULT_DEATH_RECOVERY_DROP_LIFETIME as usize,
        );
        group.toggle("owner_only_pickup", DEFAULT_DEATH_RECOVERY_OWNER_ONLY);
    });
    builder.group("grindstone", |group| {
        group.toggle("enabled", DEFAULT_GRINDSTONE_ENABLED);
        group.choice(
            "extract_mode",
            EXTRACT_MODE_OPTIONS,
            DEFAULT_GRINDSTONE_EXTRACT_MODE as usize,
        );
        group.toggle("consume_source_item", DEFAULT_GRINDSTONE_CONSUME_ITEM);
        group.toggle("allow_curses", DEFAULT_GRINDSTONE_ALLOW_CURSES);
    });
    builder.group("soulbound", |group| {
        group.toggle("enabled", DEFAULT_SOULBOUND_ENABLED);
        group.toggle("decrement_level", DEFAULT_SOULBOUND_DECREMENT_LEVEL);
        group.range(
            "durability_penalty_percent",
            0.0,
            50.0,
            5.0,
            DEFAULT_SOULBOUND_DURABILITY_PENALTY,
        );
    });
    builder.group("pet_protection", |group| {
        group.toggle("enabled", DEFAULT_PET_PROTECTION_ENABLED);
        group.toggle("protect_own_pets", DEFAULT_PET_PROTECTION_OWN_PETS);
        group.toggle("protect_all_tamed_pets", DEFAULT_PET_PROTECTION_ALL_PETS);
        group.toggle("protect_villagers", DEFAULT_PET_PROTECTION_VILLAGERS);
    });
    builder.group("farmland", |group| {
        group.toggle("enabled", DEFAULT_FARMLAND_ENABLED);
        group.choice(
            "mode",
            FARMLAND_MODE_OPTIONS,
            DEFAULT_FARMLAND_MODE as usize,
        );
        group.toggle("protect_from_mobs", DEFAULT_FARMLAND_PROTECT_MOBS);
    });
    builder.group("bonemeal", |group| {
        group.toggle("enabled", DEFAULT_BONEMEAL_ENABLED);
        group.toggle("sugar_cane", DEFAULT_BONEMEAL_SUGAR_CANE);
        group.toggle("cactus", DEFAULT_BONEMEAL_CACTUS);
        group.toggle("nether_wart", DEFAULT_BONEMEAL_NETHER_WART);
        group.toggle("replicate_flowers", DEFAULT_BONEMEAL_REPLICATE_FLOWERS);
        group.range(
            "max_column_height",
            3.0,
            16.0,
            1.0,
            DEFAULT_BONEMEAL_MAX_COLUMN_HEIGHT,
        );
    });
    builder.group("anvil", |group| {
        group.toggle("enabled", DEFAULT_ANVIL_ENABLED);
        group.range("max_cost", 10.0, 39.0, 1.0, DEFAULT_ANVIL_MAX_COST);
        group.toggle("cheap_rename", DEFAULT_ANVIL_CHEAP_RENAME);
        group.range(
            "max_repair_penalty",
            0.0,
            31.0,
            1.0,
            DEFAULT_ANVIL_MAX_REPAIR_PENALTY,
        );
    });
    builder.group("silk_extras", |group| {
        group.toggle("budding_amethyst", DEFAULT_SILK_BUDDING_AMETHYST);
        group.toggle("reinforced_deepslate", DEFAULT_SILK_REINFORCED_DEEPSLATE);
        group.toggle("spawner", DEFAULT_SILK_SPAWNER);
    });
    builder.group("single_slab", |group| {
        group.toggle("enabled", DEFAULT_SINGLE_SLAB_ENABLED);
    });
    builder.group("xp_mending", |group| {
        group.toggle("clump_orbs", DEFAULT_XP_CLUMP_ORBS);
        group.toggle("xp_bottling", DEFAULT_XP_BOTTLING);
        group.range("bottle_xp_cost", 7.0, 30.0, 1.0, DEFAULT_XP_BOTTLE_COST);
        group.range(
            "mending_multiplier",
            1.0,
            3.0,
            0.25,
            DEFAULT_MENDING_MULTIPLIER,
        );
    });
    builder.group("sleep", |group| {
        group.toggle("enabled", DEFAULT_SLEEP_ENABLED);
        group.choice("mode", SLEEP_MODE_OPTIONS, DEFAULT_SLEEP_MODE as usize);
        group.range("percentage", 1.0, 100.0, 5.0, DEFAULT_SLEEP_PERCENTAGE);
        group.choice(
            "phantom_mode",
            PHANTOM_MODE_OPTIONS,
            DEFAULT_PHANTOM_MODE as usize,
        );
        group.range(
            "phantom_max_group",
            1.0,
            4.0,
            1.0,
            DEFAULT_PHANTOM_MAX_GROUP,
        );
    });
    builder.group("hotbar_refill", |group| {
        group.toggle("enabled", DEFAULT_HOTBAR_REFILL_ENABLED);
        group.toggle("blocks_and_food", DEFAULT_HOTBAR_REFILL_BLOCKS_FOOD);
        group.toggle("broken_tools", DEFAULT_HOTBAR_REFILL_BROKEN_TOOLS);
    });
    builder.group("crop_harvest", |group| {
        group.toggle("enabled", DEFAULT_CROP_HARVEST_ENABLED);
        group.toggle("hoe_aoe", DEFAULT_CROP_HARVEST_HOE_AOE);
        group.toggle("require_seed_replant", DEFAULT_CROP_HARVEST_REQUIRE_SEED);
    });
    builder.group("interactions", |group| {
        group.toggle("double_doors", DEFAULT_INTERACTIONS_DOUBLE_DOORS);
        group.toggle("sync_trapdoors", DEFAULT_INTERACTIONS_SYNC_TRAPDOORS);
        group.toggle("sync_fence_gates", DEFAULT_INTERACTIONS_SYNC_FENCE_GATES);
        group.toggle(
            "click_through_signs",
            DEFAULT_INTERACTIONS_CLICK_THROUGH_SIGNS,
        );
        group.toggle(
            "click_through_item_frames",
            DEFAULT_INTERACTIONS_CLICK_THROUGH_FRAMES,
        );
    });
    builder.build()
}

/// Registers all mod settings with Horizon's `Registrar`.
///
/// Errors are skipped and never panic so the rest of the mod still loads.
pub fn register_settings(registrar: &mut dyn Registrar) {
    for built in build_setting_specs() {
        let key = built.spec.key.clone();
        if let Err(error) = registrar.register_setting(built.spec) {
            eprintln!("{MOD_ID}: setting `{key}` not registered: {error}");
            continue;
        }
        if let Some(category) = built.category
            && let Err(error) = registrar.categorize_setting(&key, &category)
        {
            eprintln!("{MOD_ID}: setting `{key}` not categorized: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_setting_specs_are_valid() {
        let specs = build_setting_specs();
        assert_eq!(specs.len(), 86);
        for built in specs {
            built
                .spec
                .check()
                .unwrap_or_else(|e| panic!("invalid setting `{}`: {e:?}", built.spec.key));
        }
    }

    #[test]
    fn parses_sneak_mode_variants() {
        assert_eq!(SneakMode::parse_stored("0"), Some(SneakMode::Invert));
        assert_eq!(SneakMode::parse_stored("1"), Some(SneakMode::Require));
        assert_eq!(SneakMode::parse_stored("2"), Some(SneakMode::Always));
        assert_eq!(SneakMode::parse_stored("invert"), Some(SneakMode::Invert));
        assert_eq!(SneakMode::parse_stored("require"), Some(SneakMode::Require));
        assert_eq!(SneakMode::parse_stored("always"), Some(SneakMode::Always));
        assert_eq!(
            SneakMode::parse_stored("horizon_qol.setting.tree_felling.sneak_mode.require"),
            Some(SneakMode::Require)
        );
        assert_eq!(SneakMode::parse_stored("invalid"), None);
    }

    #[test]
    fn default_runtime_settings_match_specs() {
        let defaults = RuntimeSettings::default();
        assert!(defaults.tree_felling_enabled);
        assert_eq!(defaults.sneak_mode, SneakMode::Always);
        assert!(defaults.require_axe);
        assert!(defaults.require_leaves);
        assert_eq!(defaults.max_logs, 128);
        assert!(defaults.merge_drops);
        assert!(defaults.modded_trees);
        assert!(defaults.sapling_replant_enabled);
        assert!(defaults.sapling_replant_on_fell);
        assert!(defaults.sapling_replant_on_despawn);
        assert!(defaults.fast_leaf_decay_enabled);
        assert_eq!(defaults.decay_delay_ticks, 10);
        assert_eq!(defaults.decay_blocks_per_tick, 6);
        assert_eq!(defaults.decay_radius, 7);
        assert!(defaults.vein_mining_enabled);
        assert!(defaults.vein_mining_merge_drops);
        assert!(defaults.vein_mining_match_ore_suffix);
        assert!(defaults.ore_veins_enabled);
        assert!((defaults.ore_veins_richness - 1.75).abs() < f64::EPSILON);
        assert!(defaults.ore_veins_thin_blobs);
        assert!(defaults.ore_veins_intertwine_ores);
        assert_eq!(defaults.ore_veins_max_y_drift, 4);
        assert!((defaults.ore_veins_air_exposure_discard - 0.5).abs() < f64::EPSILON);
        assert!(defaults.ore_veins_match_ore_suffix);
        assert!(defaults.auto_smelt_enabled);
        assert!(defaults.auto_smelt_award_xp);
        assert!(defaults.auto_smelt_respect_fortune);
        assert!(defaults.mob_griefing_enabled);
        assert!(defaults.mob_griefing_prevent_creeper);
        assert!(defaults.mob_griefing_prevent_enderman);
        assert!(!defaults.mob_griefing_prevent_ghast);
        assert!(!defaults.mob_griefing_prevent_wither);
        assert!(!defaults.mob_griefing_prevent_silverfish);
        assert!(!defaults.mob_griefing_prevent_zombie_doors);
        assert!(defaults.death_recovery_enabled);
        assert!(defaults.death_recovery_send_coords);
        assert_eq!(
            defaults.death_recovery_drop_lifetime,
            DropLifetime::Unlimited
        );
        assert!(!defaults.death_recovery_owner_only);
        assert!(defaults.grindstone_enabled);
        assert_eq!(defaults.grindstone_extract_mode, ExtractMode::First);
        assert!(!defaults.grindstone_consume_item);
        assert!(!defaults.grindstone_allow_curses);
        assert!(defaults.soulbound_enabled);
        assert!(defaults.soulbound_decrement_level);
        assert_eq!(defaults.soulbound_durability_penalty_percent, 10);
        assert!(defaults.pet_protection_enabled);
        assert!(defaults.pet_protection_own_pets);
        assert!(!defaults.pet_protection_all_pets);
        assert!(defaults.pet_protection_villagers);
        assert!(defaults.farmland_enabled);
        assert_eq!(defaults.farmland_mode, FarmlandMode::FeatherFalling);
        assert!(defaults.farmland_protect_from_mobs);
        assert!(defaults.bonemeal_enabled);
        assert!(defaults.bonemeal_sugar_cane);
        assert!(defaults.bonemeal_cactus);
        assert!(defaults.bonemeal_nether_wart);
        assert!(defaults.bonemeal_replicate_flowers);
        assert_eq!(defaults.bonemeal_max_column_height, 3);
        assert!(defaults.anvil_enabled);
        assert_eq!(defaults.anvil_max_cost, 39);
        assert!(defaults.anvil_cheap_rename);
        assert_eq!(defaults.anvil_max_repair_penalty, 15);
        assert!(defaults.silk_budding_amethyst);
        assert!(!defaults.silk_reinforced_deepslate);
        assert!(!defaults.silk_spawner);
        assert!(defaults.single_slab_enabled);
        assert!(defaults.xp_clump_orbs);
        assert!(defaults.xp_bottling);
        assert_eq!(defaults.xp_bottle_cost, 11);
        assert!((defaults.mending_multiplier - 1.0).abs() < f64::EPSILON);
        assert!(defaults.sleep_enabled);
        assert_eq!(defaults.sleep_mode, SleepMode::Percentage);
        assert_eq!(defaults.sleep_percentage, 50);
        assert_eq!(defaults.phantom_mode, PhantomMode::Vanilla);
        assert_eq!(defaults.phantom_max_group, 2);
        assert!(defaults.hotbar_refill_enabled);
        assert!(defaults.hotbar_refill_blocks_food);
        assert!(defaults.hotbar_refill_broken_tools);
        assert!(defaults.crop_harvest_enabled);
        assert!(defaults.crop_harvest_hoe_aoe);
        assert!(defaults.crop_harvest_require_seed_replant);
        assert!(defaults.double_doors);
        assert!(defaults.sync_trapdoors);
        assert!(defaults.sync_fence_gates);
        assert!(defaults.click_through_signs);
        assert!(defaults.click_through_item_frames);

        let specs = build_setting_specs();
        let sneak_spec = specs
            .iter()
            .find(|built| built.spec.key == KEY_SNEAK_MODE)
            .expect("sneak_mode setting spec should exist");
        match &sneak_spec.spec.kind {
            mod_api::SettingKind::Choice { options, default } => {
                assert_eq!(*default, SneakMode::Always as usize);
                assert_eq!(
                    options[*default],
                    "horizon_qol.setting.tree_felling.sneak_mode.always"
                );
            }
            other => panic!("expected Choice spec for `{KEY_SNEAK_MODE}`, got {other:?}"),
        }
    }
}
