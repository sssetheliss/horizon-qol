//! Farmland trample protection policy and boot enchantment helper.

use mod_api::ItemStack;

/// Controls which players and mobs are prevented from trampling farmland.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmlandMode {
    /// Players wearing Feather Falling boots never trample farmland.
    FeatherFalling = 0,
    /// Players never trample farmland.
    Players = 1,
    /// Neither players nor mobs trample farmland.
    Always = 2,
}

impl FarmlandMode {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::FeatherFalling),
            1 => Some(Self::Players),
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
            "feather_falling" | "horizon_qol.setting.farmland.mode.feather_falling" => {
                Some(Self::FeatherFalling)
            }
            "players" | "horizon_qol.setting.farmland.mode.players" => Some(Self::Players),
            "always" | "horizon_qol.setting.farmland.mode.always" => Some(Self::Always),
            _ => None,
        }
    }
}

/// Runtime policy for farmland trample cancellation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmlandPolicy {
    pub enabled: bool,
    pub mode: FarmlandMode,
    pub protect_from_mobs: bool,
}

/// Returns the `minecraft:feather_falling` level on `boots`, or `0` if absent.
pub fn feather_falling_level_from_boots(boots: Option<&ItemStack>) -> u32 {
    let Some(stack) = boots else {
        return 0;
    };
    stack
        .enchantments()
        .into_iter()
        .find(|(id, _)| id == "minecraft:feather_falling")
        .map(|(_, level)| level)
        .unwrap_or(0)
}

/// Decides whether a farmland trample event should be cancelled.
///
/// `entity_feather_falling` is `Some(level)` for known players (with their boot Feather Falling
/// level) and `None` for mobs or untracked entities.
pub fn should_cancel_trample(policy: FarmlandPolicy, entity_feather_falling: Option<u32>) -> bool {
    if !policy.enabled {
        return false;
    }

    match entity_feather_falling {
        None => policy.mode == FarmlandMode::Always || policy.protect_from_mobs,
        Some(ff_level) => match policy.mode {
            FarmlandMode::Always | FarmlandMode::Players => true,
            FarmlandMode::FeatherFalling => ff_level > 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_farmland_mode_variants() {
        assert_eq!(
            FarmlandMode::parse_stored("0"),
            Some(FarmlandMode::FeatherFalling)
        );
        assert_eq!(FarmlandMode::parse_stored("1"), Some(FarmlandMode::Players));
        assert_eq!(FarmlandMode::parse_stored("2"), Some(FarmlandMode::Always));
        assert_eq!(
            FarmlandMode::parse_stored("feather_falling"),
            Some(FarmlandMode::FeatherFalling)
        );
        assert_eq!(
            FarmlandMode::parse_stored("horizon_qol.setting.farmland.mode.players"),
            Some(FarmlandMode::Players)
        );
        assert_eq!(
            FarmlandMode::parse_stored("horizon_qol.setting.farmland.mode.always"),
            Some(FarmlandMode::Always)
        );
        assert_eq!(FarmlandMode::parse_stored("bogus"), None);
    }

    #[test]
    fn evaluates_feather_falling_mode() {
        let policy = FarmlandPolicy {
            enabled: true,
            mode: FarmlandMode::FeatherFalling,
            protect_from_mobs: true,
        };
        assert!(!should_cancel_trample(policy, Some(0)));
        assert!(should_cancel_trample(policy, Some(1)));
        assert!(should_cancel_trample(policy, Some(4)));
        assert!(should_cancel_trample(policy, None));

        let no_mob_prot = FarmlandPolicy {
            protect_from_mobs: false,
            ..policy
        };
        assert!(!should_cancel_trample(no_mob_prot, None));
    }

    #[test]
    fn evaluates_players_and_always_and_disabled() {
        let players = FarmlandPolicy {
            enabled: true,
            mode: FarmlandMode::Players,
            protect_from_mobs: false,
        };
        assert!(should_cancel_trample(players, Some(0)));
        assert!(!should_cancel_trample(players, None));

        let always = FarmlandPolicy {
            enabled: true,
            mode: FarmlandMode::Always,
            protect_from_mobs: false,
        };
        assert!(should_cancel_trample(always, Some(0)));
        assert!(should_cancel_trample(always, None));

        let disabled = FarmlandPolicy {
            enabled: false,
            ..always
        };
        assert!(!should_cancel_trample(disabled, Some(4)));
        assert!(!should_cancel_trample(disabled, None));
    }
}
