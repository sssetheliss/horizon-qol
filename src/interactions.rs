//! Double doors, trapdoors, and fence gates synchronization plus container click-through helpers.

use mod_api::{Compound, Tag};

/// Returns `true` for wooden/copper/modded doors eligible for double-door pairing (excludes iron doors).
pub fn is_syncable_door(block_id: &str, in_doors_tag: bool) -> bool {
    in_doors_tag && block_id != "minecraft:iron_door"
}

/// Returns `true` for wooden/copper/modded trapdoors eligible for adjacent syncing (excludes iron trapdoors).
pub fn is_syncable_trapdoor(block_id: &str, in_trapdoors_tag: bool) -> bool {
    in_trapdoors_tag && block_id != "minecraft:iron_trapdoor"
}

/// Horizontal offset to the matching partner of a double door given its `facing` and `hinge`.
pub fn double_door_partner_offset(facing: &str, hinge: &str) -> Option<[i32; 3]> {
    match (facing, hinge) {
        ("north", "left") | ("south", "right") => Some([1, 0, 0]),
        ("north", "right") | ("south", "left") => Some([-1, 0, 0]),
        ("east", "left") | ("west", "right") => Some([0, 0, 1]),
        ("east", "right") | ("west", "left") => Some([0, 0, -1]),
        _ => None,
    }
}

/// Returns the opposite door hinge side (`left` <-> `right`).
pub fn opposite_hinge(hinge: &str) -> Option<&'static str> {
    match hinge {
        "left" => Some("right"),
        "right" => Some("left"),
        _ => None,
    }
}

/// Inverts a block state's `"open"` property string.
pub fn inverted_open(open: &str) -> Option<&'static str> {
    match open {
        "true" => Some("false"),
        "false" => Some("true"),
        _ => None,
    }
}

/// Coplanar horizontal neighbor offsets for syncing adjacent trapdoors.
pub fn adjacent_trapdoor_offsets() -> [[i32; 3]; 4] {
    [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]]
}

/// Neighbor offsets for paired (perpendicular) and vertically stacked fence gates.
pub fn adjacent_fence_gate_offsets(facing: &str) -> Option<[[i32; 3]; 4]> {
    match facing {
        "north" | "south" => Some([[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0]]),
        "east" | "west" => Some([[0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]),
        _ => None,
    }
}

/// Returns `true` if two fence gate facings lie on the same open/close axis.
pub fn same_gate_axis(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("north" | "south", "north" | "south") | ("east" | "west", "east" | "west")
    )
}

/// Offset from a wall sign/banner to the block it is attached to (opposite of `facing`).
pub fn wall_attached_host_offset(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, 1]),
        "south" => Some([0, 0, -1]),
        "east" => Some([-1, 0, 0]),
        "west" => Some([1, 0, 0]),
        _ => None,
    }
}

/// Offset from an item frame to the block it rests on (opposite of NBT `Facing` byte).
pub fn item_frame_host_offset(facing_byte: i8) -> Option<[i32; 3]> {
    match facing_byte {
        0 => Some([0, 1, 0]),  // down -> block above
        1 => Some([0, -1, 0]), // up -> block below
        2 => Some([0, 0, 1]),  // north -> south
        3 => Some([0, 0, -1]), // south -> north
        4 => Some([1, 0, 0]),  // west -> east
        5 => Some([-1, 0, 0]), // east -> west
        _ => None,
    }
}

/// Returns `true` for wall signs, wall hanging signs, and wall banners.
pub fn is_wall_sign_or_banner(block_id: &str) -> bool {
    block_id.ends_with("_wall_sign")
        || block_id.ends_with("_wall_banner")
        || block_id.ends_with("_wall_hanging_sign")
}

/// Returns `true` if holding `item_id` should edit/wax a sign rather than clicking through it.
pub fn is_sign_edit_item(item_id: &str) -> bool {
    item_id.ends_with("_dye")
        || matches!(
            item_id,
            "minecraft:honeycomb" | "minecraft:ink_sac" | "minecraft:glow_ink_sac"
        )
}

/// Returns the `Facing` byte of an item frame only when it currently holds a non-empty item.
pub fn extract_filled_item_frame_facing(nbt: &Compound) -> Option<i8> {
    let item_key = "Item".into();
    let Some(Tag::Compound(item)) = nbt.get(&item_key) else {
        return None;
    };
    let id_key = "id".into();
    let Some(Tag::String(id)) = item.get(&id_key) else {
        return None;
    };
    let id_str = id.to_string_lossy();
    if id_str.is_empty() || id_str == "minecraft:air" {
        return None;
    }
    let facing_key = "Facing".into();
    match nbt.get(&facing_key) {
        Some(Tag::Byte(facing)) => Some(*facing),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn door_and_trapdoor_eligibility_excludes_iron() {
        assert!(is_syncable_door("minecraft:oak_door", true));
        assert!(!is_syncable_door("minecraft:iron_door", true));
        assert!(!is_syncable_door("minecraft:oak_planks", false));
        assert!(is_syncable_trapdoor("minecraft:spruce_trapdoor", true));
        assert!(!is_syncable_trapdoor("minecraft:iron_trapdoor", true));
    }

    #[test]
    fn computes_double_door_and_gate_offsets() {
        assert_eq!(double_door_partner_offset("north", "left"), Some([1, 0, 0]));
        assert_eq!(
            double_door_partner_offset("south", "left"),
            Some([-1, 0, 0])
        );
        assert_eq!(
            double_door_partner_offset("east", "right"),
            Some([0, 0, -1])
        );
        assert_eq!(opposite_hinge("left"), Some("right"));
        assert_eq!(inverted_open("false"), Some("true"));
        assert!(same_gate_axis("north", "south"));
        assert!(!same_gate_axis("north", "east"));
        assert_eq!(
            adjacent_fence_gate_offsets("north"),
            Some([[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0]])
        );
    }

    #[test]
    fn resolves_sign_banner_and_item_frame_click_through() {
        assert!(is_wall_sign_or_banner("minecraft:oak_wall_sign"));
        assert!(is_wall_sign_or_banner("minecraft:red_wall_banner"));
        assert!(is_wall_sign_or_banner("minecraft:spruce_wall_hanging_sign"));
        assert!(!is_wall_sign_or_banner("minecraft:oak_sign"));

        assert!(is_sign_edit_item("minecraft:glow_ink_sac"));
        assert!(is_sign_edit_item("minecraft:red_dye"));
        assert!(is_sign_edit_item("minecraft:honeycomb"));
        assert!(!is_sign_edit_item("minecraft:iron_pickaxe"));

        assert_eq!(wall_attached_host_offset("north"), Some([0, 0, 1]));
        assert_eq!(item_frame_host_offset(2), Some([0, 0, 1]));
        assert_eq!(item_frame_host_offset(1), Some([0, -1, 0]));

        let mut frame = Compound::new();
        frame.insert("Facing".into(), Tag::Byte(2));
        assert_eq!(extract_filled_item_frame_facing(&frame), None);

        let mut item = Compound::new();
        item.insert("id".into(), Tag::String("minecraft:diamond".into()));
        frame.insert("Item".into(), Tag::Compound(item));
        assert_eq!(extract_filled_item_frame_facing(&frame), Some(2));
    }
}
