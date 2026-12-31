//! Pure Death Recovery Comfort helpers (death coordinate formatting and drop protection).

use mod_api::ItemDrop;

/// Lifetime mode applied to a player's dropped items on death.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropLifetime {
    /// Vanilla 5-minute despawn timer (`age` untouched, despawns at 6000 ticks).
    Vanilla = 0,
    /// Extended 15-minute despawn timer (`age = -12000`, despawns after 18000 ticks).
    Extended15m = 1,
    /// Extended 30-minute despawn timer (`age = -30000`, despawns after 36000 ticks).
    Extended30m = 2,
    /// Never despawns ([`ItemDrop::UNLIMITED_LIFETIME`]).
    Unlimited = 3,
}

impl DropLifetime {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Vanilla),
            1 => Some(Self::Extended15m),
            2 => Some(Self::Extended30m),
            3 => Some(Self::Unlimited),
            _ => None,
        }
    }

    pub fn parse_stored(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Ok(index) = trimmed.parse::<usize>() {
            return Self::from_index(index);
        }
        match trimmed {
            "vanilla" | "horizon_qol.setting.death_recovery.drop_lifetime.vanilla" => {
                Some(Self::Vanilla)
            }
            "extended_15m" | "horizon_qol.setting.death_recovery.drop_lifetime.extended_15m" => {
                Some(Self::Extended15m)
            }
            "extended_30m" | "horizon_qol.setting.death_recovery.drop_lifetime.extended_30m" => {
                Some(Self::Extended30m)
            }
            "unlimited" | "horizon_qol.setting.death_recovery.drop_lifetime.unlimited" => {
                Some(Self::Unlimited)
            }
            _ => None,
        }
    }

    /// Starting `ItemDrop::age` value, or `None` to leave vanilla's timer unchanged.
    pub fn starting_age(self) -> Option<i32> {
        match self {
            Self::Vanilla => None,
            Self::Extended15m => Some(-12_000),
            Self::Extended30m => Some(-30_000),
            Self::Unlimited => Some(ItemDrop::UNLIMITED_LIFETIME),
        }
    }
}

/// Maps common dimension IDs to friendly display names.
pub fn friendly_dimension_name(dimension_id: &str) -> &str {
    match dimension_id {
        "minecraft:overworld" => "Overworld",
        "minecraft:the_nether" => "The Nether",
        "minecraft:the_end" => "The End",
        other => other,
    }
}

/// Formats the chat message sent to a player upon death.
pub fn format_death_message(pos: [i32; 3], dimension_id: &str) -> String {
    let dim = friendly_dimension_name(dimension_id);
    format!(
        "[Horizon QoL] You died at X: {}, Y: {}, Z: {} in {dim}.",
        pos[0], pos[1], pos[2]
    )
}

/// Applies configured lifetime and ownership protection to a player's death drops.
pub fn apply_to_death_drops(
    player_uuid: u128,
    lifetime: DropLifetime,
    owner_only_pickup: bool,
    drops: &mut [ItemDrop],
) {
    let starting_age = lifetime.starting_age();
    if starting_age.is_none() && !owner_only_pickup {
        return;
    }
    for drop in drops {
        if let Some(age) = starting_age {
            drop.age = age;
        }
        if owner_only_pickup {
            drop.target = Some(player_uuid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_drop_lifetime_variants() {
        assert_eq!(DropLifetime::parse_stored("0"), Some(DropLifetime::Vanilla));
        assert_eq!(
            DropLifetime::parse_stored("1"),
            Some(DropLifetime::Extended15m)
        );
        assert_eq!(
            DropLifetime::parse_stored("2"),
            Some(DropLifetime::Extended30m)
        );
        assert_eq!(
            DropLifetime::parse_stored("3"),
            Some(DropLifetime::Unlimited)
        );
        assert_eq!(
            DropLifetime::parse_stored("unlimited"),
            Some(DropLifetime::Unlimited)
        );
        assert_eq!(
            DropLifetime::parse_stored(
                "horizon_qol.setting.death_recovery.drop_lifetime.extended_15m"
            ),
            Some(DropLifetime::Extended15m)
        );
        assert_eq!(DropLifetime::parse_stored("invalid"), None);
    }

    #[test]
    fn computes_starting_ages() {
        assert_eq!(DropLifetime::Vanilla.starting_age(), None);
        assert_eq!(DropLifetime::Extended15m.starting_age(), Some(-12_000));
        assert_eq!(DropLifetime::Extended30m.starting_age(), Some(-30_000));
        assert_eq!(
            DropLifetime::Unlimited.starting_age(),
            Some(ItemDrop::UNLIMITED_LIFETIME)
        );
    }

    #[test]
    fn formats_death_coordinates_with_friendly_dimension_name() {
        assert_eq!(
            format_death_message([12, 64, -340], "minecraft:overworld"),
            "[Horizon QoL] You died at X: 12, Y: 64, Z: -340 in Overworld."
        );
        assert_eq!(
            format_death_message([-5, 70, 99], "minecraft:the_nether"),
            "[Horizon QoL] You died at X: -5, Y: 70, Z: 99 in The Nether."
        );
        assert_eq!(
            format_death_message([0, 60, 0], "minecraft:the_end"),
            "[Horizon QoL] You died at X: 0, Y: 60, Z: 0 in The End."
        );
        assert_eq!(
            format_death_message([1, 2, 3], "mod:twilight"),
            "[Horizon QoL] You died at X: 1, Y: 2, Z: 3 in mod:twilight."
        );
    }
}
