//! Grindstone enchantment extraction onto Enchanted Books.
//!
//! Also provides reusable enchantment NBT component helpers used by Soulbound (`#21`).

use mod_api::{Compound, ItemStack, Tag};

/// Vanilla plain book item ID.
pub const BOOK_ITEM_ID: &str = "minecraft:book";

/// Vanilla enchanted book item ID.
pub const ENCHANTED_BOOK_ITEM_ID: &str = "minecraft:enchanted_book";

/// Enchantment component ID for regular gear.
pub const COMP_ENCHANTMENTS: &str = "minecraft:enchantments";

/// Enchantment component ID for enchanted books.
pub const COMP_STORED_ENCHANTMENTS: &str = "minecraft:stored_enchantments";

/// Controls how many enchantments are pulled off the top item per grindstone operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractMode {
    /// Extract only the first eligible enchantment, leaving the rest on the source item.
    First = 0,
    /// Extract all eligible enchantments onto one Enchanted Book at once.
    All = 1,
}

impl ExtractMode {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::First),
            1 => Some(Self::All),
            _ => None,
        }
    }

    pub fn parse_stored(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Ok(index) = trimmed.parse::<usize>() {
            return Self::from_index(index);
        }
        match trimmed {
            "first" | "horizon_qol.setting.grindstone.extract_mode.first" => Some(Self::First),
            "all" | "horizon_qol.setting.grindstone.extract_mode.all" => Some(Self::All),
            _ => None,
        }
    }
}

/// Result of splitting a source stack's enchantments into extracted vs remaining lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnchantmentSplit {
    pub extracted: Vec<(String, u32)>,
    pub remaining: Vec<(String, u32)>,
}

/// Returns `true` if `enchantment_id` is treated as a curse.
pub fn is_curse_enchantment(enchantment_id: &str) -> bool {
    matches!(
        enchantment_id,
        "minecraft:binding_curse" | "minecraft:vanishing_curse"
    ) || enchantment_id.ends_with("_curse")
}

/// Splits `enchantments` into `(extracted, remaining)` according to `mode` and `allow_curses`.
///
/// Returns `None` if nothing is eligible, or if `source_is_book` and the split would be a
/// no-op (leaving the same single enchantment on a book).
pub fn split_enchantments(
    enchantments: &[(String, u32)],
    mode: ExtractMode,
    allow_curses: bool,
    source_is_book: bool,
) -> Option<EnchantmentSplit> {
    if enchantments.is_empty() {
        return None;
    }

    let mut extracted = Vec::new();
    let mut remaining = Vec::new();
    let mut took_first = false;

    for (id, level) in enchantments {
        let eligible = allow_curses || !is_curse_enchantment(id);
        let take = eligible && (mode == ExtractMode::All || !took_first);
        if take {
            extracted.push((id.clone(), *level));
            took_first = true;
        } else {
            remaining.push((id.clone(), *level));
        }
    }

    if extracted.is_empty() {
        return None;
    }
    if source_is_book && remaining.is_empty() {
        return None;
    }

    Some(EnchantmentSplit {
        extracted,
        remaining,
    })
}

/// Computes the decremented bottom book stack after taking an extracted book.
pub fn decrement_book_stack(bottom: &ItemStack) -> Option<ItemStack> {
    let count = bottom.count();
    if count <= 1 {
        return None;
    }
    let mut next = bottom.clone();
    next.set_count(count - 1).ok()?;
    Some(next)
}

/// Applies an enchantment list to `component_id` on `stack`, removing the component when empty.
pub fn write_enchantments_component(
    stack: &mut ItemStack,
    component_id: &str,
    enchantments: &[(String, u32)],
) -> bool {
    let mut patch = Compound::new();
    if enchantments.is_empty() {
        let removal = format!("!{component_id}");
        patch.insert(removal.as_str().into(), Tag::Compound(Compound::new()));
    } else {
        let mut levels = Compound::new();
        for (id, level) in enchantments {
            let clamped = (*level).clamp(1, 255) as i32;
            levels.insert(id.as_str().into(), Tag::Int(clamped));
        }
        patch.insert(component_id.into(), Tag::Compound(levels));
    }
    stack.apply_components(&patch).is_ok()
}

/// Reads enchantments from `stack` using `minecraft:stored_enchantments` for enchanted books
/// and `minecraft:enchantments` for all other items.
pub fn read_stack_enchantments(stack: &ItemStack, is_enchanted_book: bool) -> Vec<(String, u32)> {
    if is_enchanted_book {
        stack.stored_enchantments()
    } else {
        stack.enchantments()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_extract_mode_variants() {
        assert_eq!(ExtractMode::parse_stored("0"), Some(ExtractMode::First));
        assert_eq!(ExtractMode::parse_stored("1"), Some(ExtractMode::All));
        assert_eq!(ExtractMode::parse_stored("first"), Some(ExtractMode::First));
        assert_eq!(ExtractMode::parse_stored("all"), Some(ExtractMode::All));
        assert_eq!(
            ExtractMode::parse_stored("horizon_qol.setting.grindstone.extract_mode.all"),
            Some(ExtractMode::All)
        );
        assert_eq!(ExtractMode::parse_stored("invalid"), None);
    }

    #[test]
    fn splits_first_and_all_respecting_curses() {
        let ench = vec![
            ("minecraft:vanishing_curse".to_owned(), 1),
            ("minecraft:efficiency".to_owned(), 4),
            ("minecraft:unbreaking".to_owned(), 3),
        ];

        let first = split_enchantments(&ench, ExtractMode::First, false, false).unwrap();
        assert_eq!(
            first.extracted,
            vec![("minecraft:efficiency".to_owned(), 4)]
        );
        assert_eq!(
            first.remaining,
            vec![
                ("minecraft:vanishing_curse".to_owned(), 1),
                ("minecraft:unbreaking".to_owned(), 3),
            ]
        );

        let all = split_enchantments(&ench, ExtractMode::All, false, false).unwrap();
        assert_eq!(
            all.extracted,
            vec![
                ("minecraft:efficiency".to_owned(), 4),
                ("minecraft:unbreaking".to_owned(), 3),
            ]
        );
        assert_eq!(
            all.remaining,
            vec![("minecraft:vanishing_curse".to_owned(), 1)]
        );

        let all_with_curses = split_enchantments(&ench, ExtractMode::All, true, false).unwrap();
        assert_eq!(all_with_curses.extracted.len(), 3);
        assert!(all_with_curses.remaining.is_empty());
    }

    #[test]
    fn avoids_noop_single_enchanted_book_extraction() {
        let single = vec![("minecraft:mending".to_owned(), 1)];
        assert!(split_enchantments(&single, ExtractMode::First, false, true).is_none());
        assert!(split_enchantments(&single, ExtractMode::All, false, true).is_none());

        let pair = vec![
            ("minecraft:mending".to_owned(), 1),
            ("minecraft:unbreaking".to_owned(), 3),
        ];
        let split = split_enchantments(&pair, ExtractMode::First, false, true).unwrap();
        assert_eq!(split.extracted, vec![("minecraft:mending".to_owned(), 1)]);
        assert_eq!(
            split.remaining,
            vec![("minecraft:unbreaking".to_owned(), 3)]
        );
    }

    #[test]
    fn returns_none_when_only_curses_and_disallowed() {
        let curse = vec![("minecraft:binding_curse".to_owned(), 1)];
        assert!(split_enchantments(&curse, ExtractMode::First, false, false).is_none());
        assert!(split_enchantments(&curse, ExtractMode::First, true, false).is_some());
    }
}
