//! Friendly-fire protection for tamed pets and villagers.

/// Runtime policy controlling accidental attack cancellation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PetProtectionPolicy {
    pub enabled: bool,
    pub protect_own_pets: bool,
    pub protect_all_tamed_pets: bool,
    pub protect_villagers: bool,
}

/// Returns `true` if `entity_kind` is a villager or wandering trader.
pub fn is_protected_villager(entity_kind: &str) -> bool {
    matches!(
        entity_kind,
        "minecraft:villager" | "minecraft:wandering_trader"
    )
}

/// Decides whether a player attack should be cancelled.
///
/// Holding Sneak always bypasses protection so players can still cull or defend intentionally.
pub fn should_cancel_attack(
    policy: PetProtectionPolicy,
    attacker_uuid: Option<u128>,
    attacker_sneaking: bool,
    target_kind: &str,
    target_is_tamed: bool,
    target_owner: Option<u128>,
) -> bool {
    if !policy.enabled || attacker_sneaking {
        return false;
    }

    if policy.protect_villagers && is_protected_villager(target_kind) {
        return true;
    }

    if target_is_tamed {
        if policy.protect_all_tamed_pets {
            return true;
        }
        if policy.protect_own_pets
            && let (Some(attacker), Some(owner)) = (attacker_uuid, target_owner)
            && attacker == owner
        {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_policy() -> PetProtectionPolicy {
        PetProtectionPolicy {
            enabled: true,
            protect_own_pets: true,
            protect_all_tamed_pets: false,
            protect_villagers: true,
        }
    }

    #[test]
    fn protects_own_tamed_pet_unless_sneaking() {
        let p = default_policy();
        assert!(should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:wolf",
            true,
            Some(1)
        ));
        assert!(!should_cancel_attack(
            p,
            Some(1),
            true,
            "minecraft:wolf",
            true,
            Some(1)
        ));
        assert!(!should_cancel_attack(
            p,
            Some(2),
            false,
            "minecraft:wolf",
            true,
            Some(1)
        ));
    }

    #[test]
    fn protects_other_players_pets_when_configured() {
        let mut p = default_policy();
        p.protect_all_tamed_pets = true;
        assert!(should_cancel_attack(
            p,
            Some(2),
            false,
            "minecraft:cat",
            true,
            Some(1)
        ));
        assert!(!should_cancel_attack(
            p,
            Some(2),
            false,
            "minecraft:cat",
            false,
            None
        ));
    }

    #[test]
    fn protects_villagers_and_wandering_traders() {
        let p = default_policy();
        assert!(should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:villager",
            false,
            None
        ));
        assert!(should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:wandering_trader",
            false,
            None
        ));
        assert!(!should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:zombie_villager",
            false,
            None
        ));
        assert!(!should_cancel_attack(
            p,
            Some(1),
            true,
            "minecraft:villager",
            false,
            None
        ));
    }

    #[test]
    fn disabled_policy_never_cancels() {
        let mut p = default_policy();
        p.enabled = false;
        assert!(!should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:villager",
            false,
            None
        ));
        assert!(!should_cancel_attack(
            p,
            Some(1),
            false,
            "minecraft:wolf",
            true,
            Some(1)
        ));
    }
}
