//! XP orb clumping, Enchanting Table XP bottling, and Mending repair multiplier helpers.

/// Packs two positive experience orb stacks into a single clumped `(value, count)` pair.
///
/// Guarantees `1 <= value <= i16::MAX` and `1 <= count <= i32::MAX` (Horizon's save limits).
/// Returns `None` if either value is non-positive or the total cannot be clumped cleanly.
pub fn compute_clumped_orb(
    into_value: i32,
    into_count: u32,
    from_value: i32,
    from_count: u32,
) -> Option<(i32, u32)> {
    if into_value <= 0 || from_value <= 0 || into_count == 0 || from_count == 0 {
        return None;
    }
    let total = i64::from(into_value)
        .checked_mul(i64::from(into_count))?
        .checked_add(i64::from(from_value).checked_mul(i64::from(from_count))?)?;
    if total <= 0 {
        return None;
    }
    let max_val = i64::from(i16::MAX);
    if total <= max_val {
        return Some((total as i32, 1));
    }
    // Keep the largest exact divisor within i16::MAX so no XP is lost, or fall back to vanilla.
    let min_count = (total + max_val - 1) / max_val;
    if min_count > i64::from(i32::MAX) {
        return None;
    }
    for count in min_count..=(min_count + 64).min(i64::from(i32::MAX)) {
        if total % count == 0 {
            let value = total / count;
            if value >= 1 && value <= max_val {
                return Some((value as i32, count as u32));
            }
        }
    }
    None
}

/// Scales a Mending repair amount by `multiplier` (clamped to `1.0..=3.0`).
pub fn scale_mending_repair(base_repair: u32, multiplier: f64) -> u32 {
    if base_repair == 0 || !multiplier.is_finite() || multiplier <= 1.0 {
        return base_repair;
    }
    let mult = multiplier.clamp(1.0, 3.0);
    (f64::from(base_repair) * mult).round().max(1.0) as u32
}

/// Vanilla experience points required to go from `level` to `level + 1`.
pub fn xp_for_next_level(level: i32) -> i32 {
    if level >= 30 {
        112 + (level - 30) * 9
    } else if level >= 15 {
        37 + (level - 15) * 5
    } else {
        7 + level.max(0) * 2
    }
}

/// Vanilla cumulative experience points required to reach `level` from level 0.
pub fn total_xp_for_level(level: i32) -> i32 {
    let lvl = level.max(0);
    if lvl <= 16 {
        lvl * lvl + 6 * lvl
    } else if lvl <= 31 {
        ((2.5 * f64::from(lvl * lvl)) - (40.5 * f64::from(lvl)) + 360.0).round() as i32
    } else {
        ((4.5 * f64::from(lvl * lvl)) - (162.5 * f64::from(lvl)) + 2220.0).round() as i32
    }
}

/// Computes spendable XP from `level` and bar `progress` (`0.0..1.0`).
///
/// Uses `level` + `progress` rather than `PlayerExperience.total`, which is a lifetime score
/// that does not decrease when players spend levels on enchanting or anvils.
pub fn spendable_xp(level: i32, progress: f32) -> i32 {
    let base = total_xp_for_level(level);
    let partial = (progress.clamp(0.0, 1.0) * xp_for_next_level(level) as f32).round() as i32;
    base.saturating_add(partial.max(0))
}

/// Converts a non-negative total XP point balance back into `(level, points_into_level)`.
pub fn level_and_remainder_from_total(total_xp: i32) -> (i32, i32) {
    let mut remaining = total_xp.max(0);
    let mut level = 0i32;
    loop {
        let needed = xp_for_next_level(level);
        if remaining < needed {
            return (level, remaining);
        }
        remaining -= needed;
        level = level.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clumps_positive_orbs_and_rejects_invalid() {
        assert_eq!(compute_clumped_orb(3, 2, 5, 1), Some((11, 1)));
        assert_eq!(compute_clumped_orb(0, 1, 5, 1), None);
        assert_eq!(compute_clumped_orb(-3, 1, 5, 1), None);
        assert_eq!(compute_clumped_orb(20_000, 1, 20_000, 1), Some((20_000, 2)));
        // Total = 40_009 (prime > i16::MAX) defers cleanly to vanilla.
        assert_eq!(compute_clumped_orb(20_000, 1, 20_009, 1), None);
    }

    #[test]
    fn scales_mending_repair_cleanly() {
        assert_eq!(scale_mending_repair(0, 2.0), 0);
        assert_eq!(scale_mending_repair(4, 1.0), 4);
        assert_eq!(scale_mending_repair(4, 1.5), 6);
        assert_eq!(scale_mending_repair(4, 5.0), 12);
    }

    #[test]
    fn converts_level_and_spendable_xp_round_trip() {
        for level in [0, 1, 10, 16, 17, 30, 31, 40] {
            let total = total_xp_for_level(level);
            assert_eq!(level_and_remainder_from_total(total), (level, 0));
        }
        let xp = spendable_xp(10, 0.5);
        let after = xp - 11;
        let (new_lvl, new_rem) = level_and_remainder_from_total(after);
        assert_eq!(total_xp_for_level(new_lvl) + new_rem, after);
    }
}
