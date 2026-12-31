//! Smart multiplayer sleep thresholds and Phantom spawn controls.

use mod_api::PhantomSpawnResult;

/// Controls how many sleeping players are required to skip the night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SleepMode {
    /// Require `ceil(active * percentage / 100)` players (at least 1).
    Percentage = 0,
    /// Require only 1 sleeping player regardless of player count.
    SinglePlayer = 1,
}

impl SleepMode {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Percentage),
            1 => Some(Self::SinglePlayer),
            _ => None,
        }
    }

    pub fn parse_stored(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Ok(index) = trimmed.parse::<usize>() {
            return Self::from_index(index);
        }
        match trimmed {
            "percentage" | "horizon_qol.setting.sleep.mode.percentage" => Some(Self::Percentage),
            "single_player" | "horizon_qol.setting.sleep.mode.single_player" => {
                Some(Self::SinglePlayer)
            }
            _ => None,
        }
    }
}

/// Controls Phantom insomnia spawning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhantomMode {
    /// Leave vanilla Phantom spawning unchanged.
    Vanilla = 0,
    /// Allow Phantom spawning, clamping the drawn group size to `phantom_max_group`.
    Capped = 1,
    /// Deny all natural Phantom spawns.
    Disabled = 2,
}

impl PhantomMode {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Vanilla),
            1 => Some(Self::Capped),
            2 => Some(Self::Disabled),
            _ => None,
        }
    }

    pub fn parse_stored(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Ok(index) = trimmed.parse::<usize>() {
            return Self::from_index(index);
        }
        match trimmed {
            "vanilla" | "horizon_qol.setting.sleep.phantom_mode.vanilla" => Some(Self::Vanilla),
            "capped" | "horizon_qol.setting.sleep.phantom_mode.capped" => Some(Self::Capped),
            "disabled" | "horizon_qol.setting.sleep.phantom_mode.disabled" => Some(Self::Disabled),
            _ => None,
        }
    }
}

/// Computes the required number of sleeping players for `active` players.
pub fn compute_sleepers_needed(active: i64, mode: SleepMode, percentage: i32) -> i64 {
    if active <= 0 {
        return 1;
    }
    match mode {
        SleepMode::SinglePlayer => 1,
        SleepMode::Percentage => {
            let pct = i64::from(percentage.clamp(1, 100));
            ((active.saturating_mul(pct)).saturating_add(99) / 100).clamp(1, active)
        }
    }
}

/// Evaluates Phantom spawn override and adjusted group size.
///
/// Returns `(spawn_result, next_group_size)`.
pub fn evaluate_phantom_spawn(
    mode: PhantomMode,
    max_group: i32,
    current_group: Option<i32>,
) -> (Option<PhantomSpawnResult>, Option<i32>) {
    match mode {
        PhantomMode::Vanilla => (None, current_group),
        PhantomMode::Disabled => (Some(PhantomSpawnResult::Deny), current_group),
        PhantomMode::Capped => {
            let cap = max_group.clamp(1, 4);
            let next = current_group.map(|count| count.clamp(1, cap));
            (None, next)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sleep_and_phantom_modes() {
        assert_eq!(SleepMode::parse_stored("0"), Some(SleepMode::Percentage));
        assert_eq!(SleepMode::parse_stored("1"), Some(SleepMode::SinglePlayer));
        assert_eq!(
            SleepMode::parse_stored("horizon_qol.setting.sleep.mode.single_player"),
            Some(SleepMode::SinglePlayer)
        );
        assert_eq!(SleepMode::parse_stored("other"), None);

        assert_eq!(PhantomMode::parse_stored("0"), Some(PhantomMode::Vanilla));
        assert_eq!(PhantomMode::parse_stored("1"), Some(PhantomMode::Capped));
        assert_eq!(PhantomMode::parse_stored("2"), Some(PhantomMode::Disabled));
        assert_eq!(
            PhantomMode::parse_stored("horizon_qol.setting.sleep.phantom_mode.disabled"),
            Some(PhantomMode::Disabled)
        );
        assert_eq!(PhantomMode::parse_stored("other"), None);
    }

    #[test]
    fn computes_sleepers_needed() {
        assert_eq!(compute_sleepers_needed(4, SleepMode::SinglePlayer, 50), 1);
        assert_eq!(compute_sleepers_needed(4, SleepMode::Percentage, 50), 2);
        assert_eq!(compute_sleepers_needed(5, SleepMode::Percentage, 50), 3);
        assert_eq!(compute_sleepers_needed(1, SleepMode::Percentage, 1), 1);
        assert_eq!(compute_sleepers_needed(4, SleepMode::Percentage, 100), 4);
        assert_eq!(compute_sleepers_needed(0, SleepMode::Percentage, 50), 1);
    }

    #[test]
    fn evaluates_phantom_modes() {
        assert_eq!(
            evaluate_phantom_spawn(PhantomMode::Vanilla, 2, Some(4)),
            (None, Some(4))
        );
        assert_eq!(
            evaluate_phantom_spawn(PhantomMode::Capped, 2, Some(4)),
            (None, Some(2))
        );
        assert_eq!(
            evaluate_phantom_spawn(PhantomMode::Capped, 2, Some(1)),
            (None, Some(1))
        );
        assert_eq!(
            evaluate_phantom_spawn(PhantomMode::Disabled, 2, Some(3)),
            (Some(PhantomSpawnResult::Deny), Some(3))
        );
    }
}
