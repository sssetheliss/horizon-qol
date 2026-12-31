//! Pure entity classification and policy resolution for granular mob griefing controls.

/// Mob categories eligible for individual griefing toggles.
///
/// Helpful mobs (villagers, sheep, allays, piglins, foxes, rabbits, etc.) always map
/// to [`MobGriefKind::Other`] so their behaviors are never disrupted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobGriefKind {
    Creeper,
    Enderman,
    Ghast,
    Wither,
    Silverfish,
    Zombie,
    Other,
}

/// Snapshot of the mob griefing settings for fast read-only checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobGriefingPolicy {
    pub enabled: bool,
    pub prevent_creeper: bool,
    pub prevent_enderman: bool,
    pub prevent_ghast: bool,
    pub prevent_wither: bool,
    pub prevent_silverfish: bool,
    pub prevent_zombie_doors: bool,
}

impl Default for MobGriefingPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            prevent_creeper: true,
            prevent_enderman: true,
            prevent_ghast: false,
            prevent_wither: false,
            prevent_silverfish: false,
            prevent_zombie_doors: false,
        }
    }
}

/// Classifies a registry entity type ID into its griefing toggle category.
pub fn classify_mob_grief_kind(entity_id: &str) -> MobGriefKind {
    match entity_id {
        "minecraft:creeper" => MobGriefKind::Creeper,
        "minecraft:enderman" => MobGriefKind::Enderman,
        "minecraft:ghast" | "minecraft:fireball" => MobGriefKind::Ghast,
        "minecraft:wither" | "minecraft:wither_skull" => MobGriefKind::Wither,
        "minecraft:silverfish" => MobGriefKind::Silverfish,
        "minecraft:zombie"
        | "minecraft:husk"
        | "minecraft:drowned"
        | "minecraft:zombie_villager"
        | "minecraft:zombified_piglin" => MobGriefKind::Zombie,
        _ => MobGriefKind::Other,
    }
}

/// Returns `true` if `entity_id` should be blocked from griefing under `policy`.
pub fn should_prevent_griefing(entity_id: &str, policy: MobGriefingPolicy) -> bool {
    if !policy.enabled {
        return false;
    }
    match classify_mob_grief_kind(entity_id) {
        MobGriefKind::Creeper => policy.prevent_creeper,
        MobGriefKind::Enderman => policy.prevent_enderman,
        MobGriefKind::Ghast => policy.prevent_ghast,
        MobGriefKind::Wither => policy.prevent_wither,
        MobGriefKind::Silverfish => policy.prevent_silverfish,
        MobGriefKind::Zombie => policy.prevent_zombie_doors,
        MobGriefKind::Other => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_griefing_entities_and_preserves_helpful_mobs() {
        assert_eq!(
            classify_mob_grief_kind("minecraft:creeper"),
            MobGriefKind::Creeper
        );
        assert_eq!(
            classify_mob_grief_kind("minecraft:enderman"),
            MobGriefKind::Enderman
        );
        assert_eq!(
            classify_mob_grief_kind("minecraft:fireball"),
            MobGriefKind::Ghast
        );
        assert_eq!(
            classify_mob_grief_kind("minecraft:wither_skull"),
            MobGriefKind::Wither
        );
        assert_eq!(
            classify_mob_grief_kind("minecraft:silverfish"),
            MobGriefKind::Silverfish
        );
        assert_eq!(
            classify_mob_grief_kind("minecraft:husk"),
            MobGriefKind::Zombie
        );
        for helpful in [
            "minecraft:villager",
            "minecraft:sheep",
            "minecraft:allay",
            "minecraft:piglin",
            "minecraft:fox",
            "minecraft:rabbit",
        ] {
            assert_eq!(classify_mob_grief_kind(helpful), MobGriefKind::Other);
        }
    }

    #[test]
    fn evaluates_policy_per_mob_and_master_toggle() {
        let defaults = MobGriefingPolicy::default();
        assert!(should_prevent_griefing("minecraft:creeper", defaults));
        assert!(should_prevent_griefing("minecraft:enderman", defaults));
        assert!(!should_prevent_griefing("minecraft:ghast", defaults));
        assert!(!should_prevent_griefing("minecraft:wither", defaults));
        assert!(!should_prevent_griefing("minecraft:silverfish", defaults));
        assert!(!should_prevent_griefing("minecraft:zombie", defaults));
        assert!(!should_prevent_griefing("minecraft:villager", defaults));

        let disabled = MobGriefingPolicy {
            enabled: false,
            ..defaults
        };
        assert!(!should_prevent_griefing("minecraft:creeper", disabled));
        assert!(!should_prevent_griefing("minecraft:enderman", disabled));

        let strict = MobGriefingPolicy {
            enabled: true,
            prevent_creeper: true,
            prevent_enderman: true,
            prevent_ghast: true,
            prevent_wither: true,
            prevent_silverfish: true,
            prevent_zombie_doors: true,
        };
        assert!(should_prevent_griefing("minecraft:fireball", strict));
        assert!(should_prevent_griefing("minecraft:wither_skull", strict));
        assert!(should_prevent_griefing("minecraft:silverfish", strict));
        assert!(should_prevent_griefing("minecraft:drowned", strict));
        assert!(!should_prevent_griefing("minecraft:villager", strict));
        assert!(!should_prevent_griefing("minecraft:sheep", strict));
        assert!(!should_prevent_griefing("minecraft:allay", strict));
    }
}
