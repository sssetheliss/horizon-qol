//! Shared pure ore classification, ore-family normalization, and pickaxe helpers.
//!
//! Kept free of host calls so it can be unit tested directly with `cargo test`.

/// NeoForge / Fabric convention tag shared by vanilla and modded ores.
pub const TAG_C_ORES: &str = "c:ores";

/// Legacy Forge convention tag for ores.
pub const TAG_FORGE_ORES: &str = "forge:ores";

/// Mod-specific opt-in block tag for additional vein-mineable ores.
pub const TAG_CUSTOM_ORES: &str = "horizon_qol:vein_mineable_ores";

/// Mod-specific opt-out block tag excluding blocks from vein mining.
pub const TAG_ORE_BLACKLIST: &str = "horizon_qol:vein_mining_blacklist";

/// Vanilla per-ore block tags covering standard Overworld ores.
pub const VANILLA_ORE_TAGS: &[&str] = &[
    "minecraft:coal_ores",
    "minecraft:iron_ores",
    "minecraft:copper_ores",
    "minecraft:gold_ores",
    "minecraft:redstone_ores",
    "minecraft:emerald_ores",
    "minecraft:lapis_ores",
    "minecraft:diamond_ores",
];

/// Host-rock prefixes stripped when deriving an ore family from a block ID.
///
/// Ordered longest-first so compound prefixes like `red_sandstone_` match before `sandstone_`.
const HOST_ROCK_PREFIXES: &[&str] = &[
    "red_sandstone_",
    "blackstone_",
    "sandstone_",
    "deepslate_",
    "andesite_",
    "calcite_",
    "diorite_",
    "granite_",
    "basalt_",
    "nether_",
    "tuff_",
    "end_",
];

/// Returns `true` if `block_id` matches an ore naming fallback (`*_ore` or `minecraft:ancient_debris`).
pub fn is_ore_id_fallback(block_id: &str) -> bool {
    if block_id == "minecraft:ancient_debris" {
        return true;
    }
    let path = block_id.split_once(':').map_or(block_id, |(_, p)| p);
    path.ends_with("_ore")
}

/// Normalizes a block ID into its ore family key by stripping common host-rock prefixes.
///
/// Examples:
/// - `minecraft:deepslate_iron_ore` -> `minecraft:iron_ore`
/// - `minecraft:nether_gold_ore` -> `minecraft:gold_ore`
/// - `othermod:deepslate_tin_ore` -> `othermod:tin_ore`
/// - `minecraft:ancient_debris` -> `minecraft:ancient_debris`
pub fn ore_family_from_block_id(block_id: &str) -> String {
    let (namespace, path) = block_id.split_once(':').unwrap_or(("minecraft", block_id));
    if namespace == "minecraft" {
        match path {
            "nether_gold_ore" | "deepslate_gold_ore" | "gold_ore" => {
                return "minecraft:gold_ore".to_owned();
            }
            "ancient_debris" => return "minecraft:ancient_debris".to_owned(),
            _ => {}
        }
    }
    let normalized = HOST_ROCK_PREFIXES
        .iter()
        .find_map(|prefix| path.strip_prefix(prefix))
        .unwrap_or(path);
    format!("{namespace}:{normalized}")
}

/// Extracts a canonical ore family key from a block's tag names (e.g. `c:ores/iron`).
///
/// Normalizes `forge:ores/<material>` to `c:ores/<material>` so mixed mod tag conventions
/// group together seamlessly.
pub fn ore_family_from_tags(tag_names: &[String]) -> Option<String> {
    tag_names.iter().find_map(|tag| {
        if let Some(material) = tag.strip_prefix("c:ores/")
            && !material.is_empty()
        {
            return Some(format!("c:ores/{material}"));
        }
        if let Some(material) = tag.strip_prefix("forge:ores/")
            && !material.is_empty()
        {
            return Some(format!("c:ores/{material}"));
        }
        None
    })
}

/// Fallback check returning `true` if `item_id` appears to be a pickaxe.
///
/// Used only when the host tag service is unavailable; primary checks use `#minecraft:pickaxes`.
pub fn is_pickaxe_item_id(item_id: &str) -> bool {
    matches!(
        item_id,
        "minecraft:wooden_pickaxe"
            | "minecraft:stone_pickaxe"
            | "minecraft:copper_pickaxe"
            | "minecraft:iron_pickaxe"
            | "minecraft:golden_pickaxe"
            | "minecraft:diamond_pickaxe"
            | "minecraft:netherite_pickaxe"
    ) || item_id.ends_with("_pickaxe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_ore_id_fallbacks_and_excludes_non_ores() {
        assert!(is_ore_id_fallback("minecraft:iron_ore"));
        assert!(is_ore_id_fallback("minecraft:deepslate_diamond_ore"));
        assert!(is_ore_id_fallback("minecraft:nether_quartz_ore"));
        assert!(is_ore_id_fallback("minecraft:ancient_debris"));
        assert!(is_ore_id_fallback("othermod:tin_ore"));

        assert!(!is_ore_id_fallback("minecraft:stone"));
        assert!(!is_ore_id_fallback("minecraft:deepslate"));
        assert!(!is_ore_id_fallback("minecraft:iron_block"));
        assert!(!is_ore_id_fallback("minecraft:raw_iron_block"));
        assert!(!is_ore_id_fallback("minecraft:oak_log"));
        assert!(!is_ore_id_fallback("minecraft:spore_blossom"));
    }

    #[test]
    fn normalizes_ore_families_from_block_ids() {
        assert_eq!(
            ore_family_from_block_id("minecraft:iron_ore"),
            "minecraft:iron_ore"
        );
        assert_eq!(
            ore_family_from_block_id("minecraft:deepslate_iron_ore"),
            "minecraft:iron_ore"
        );
        assert_eq!(
            ore_family_from_block_id("minecraft:gold_ore"),
            "minecraft:gold_ore"
        );
        assert_eq!(
            ore_family_from_block_id("minecraft:deepslate_gold_ore"),
            "minecraft:gold_ore"
        );
        assert_eq!(
            ore_family_from_block_id("minecraft:nether_gold_ore"),
            "minecraft:gold_ore"
        );
        assert_eq!(
            ore_family_from_block_id("minecraft:ancient_debris"),
            "minecraft:ancient_debris"
        );
        assert_eq!(
            ore_family_from_block_id("othermod:deepslate_tin_ore"),
            "othermod:tin_ore"
        );
        assert_eq!(
            ore_family_from_block_id("othermod:red_sandstone_cobalt_ore"),
            "othermod:cobalt_ore"
        );
        assert_eq!(
            ore_family_from_block_id("othermod:end_mithril_ore"),
            "othermod:mithril_ore"
        );
    }

    #[test]
    fn prefers_and_unifies_convention_ore_family_tags() {
        let c_tags = vec!["c:ores".to_owned(), "c:ores/zinc".to_owned()];
        assert_eq!(
            ore_family_from_tags(&c_tags),
            Some("c:ores/zinc".to_owned())
        );

        let forge_tags = vec!["forge:ores".to_owned(), "forge:ores/zinc".to_owned()];
        assert_eq!(
            ore_family_from_tags(&forge_tags),
            Some("c:ores/zinc".to_owned())
        );

        let unrelated = vec!["minecraft:mineable/pickaxe".to_owned(), "c:ores".to_owned()];
        assert_eq!(ore_family_from_tags(&unrelated), None);
    }

    #[test]
    fn identifies_pickaxe_ids() {
        assert!(is_pickaxe_item_id("minecraft:wooden_pickaxe"));
        assert!(is_pickaxe_item_id("minecraft:copper_pickaxe"));
        assert!(is_pickaxe_item_id("minecraft:netherite_pickaxe"));
        assert!(is_pickaxe_item_id("othermod:cobalt_pickaxe"));
        assert!(!is_pickaxe_item_id("minecraft:diamond_axe"));
        assert!(!is_pickaxe_item_id("minecraft:iron_shovel"));
        assert!(!is_pickaxe_item_id("minecraft:stick"));
    }
}
