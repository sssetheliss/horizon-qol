# Horizon QoL

A native Rust Quality-of-Life mod for [Horizon](https://github.com/horizon-rust/horizon) built on `horizon-mod-api`.

> **Pinned Horizon build:** `0632bb9`, Minecraft 26.4.1, 2027-01-01 ([SDK release](https://github.com/horizon-rust/horizon/releases/tag/sdk-0632bb989214233e82dcd837950a521c15d97d02)).

## Features

- **Tree Felling**
  - Breaks connected same-species logs/stems upward from the chopped block (`dy >= 0`, so buried roots and wooden floors are untouched).
  - Supports all vanilla logs (oak, spruce, birch, jungle, acacia, dark oak, mangrove, cherry, pale oak), Nether crimson and warped stems, and (optionally) non-stripped modded logs in `#minecraft:logs`.
  - Uses `PlayerRef::destroy_block`, preserving vanilla tool durability, enchantments, loot tables, statistics, exhaustion, and spawn protection.
  - Optional axe requirement (stops cleanly if your axe breaks mid-tree).
  - Optional natural canopy check (matching non-persistent leaves or Nether wart blocks, or `#minecraft:leaves` for modded trees) so log cabins are not accidentally felled.
  - Merges drops and XP at the chopped base block.
  - Configurable sneak mode: hold Sneak to single-chop, hold Sneak to fell, or always fell (default).
- **Sapling Auto-Replant**
  - Replants matching saplings, propagules, or Nether fungi at felled 1×1 and 2×2 trunk bases over valid soil by consuming one sapling from felled drops or player inventory.
  - Automatically plants dropped saplings resting on valid soil right before they despawn (`Hooks::item_expire`).
- **Fast Leaf Decay**
  - Queues broken log positions (both from full tree felling and single-log chops).
  - After a short configurable delay, flood-fills unsupported non-persistent leaves (`persistent = false`, `distance = 7`) within a configurable radius and per-tick budget.
  - Preserves player-placed leaves and re-checks each leaf before breaking it.
- **Vein Mining Enchantment**
  - Data-driven non-treasure enchantment (`horizon_qol:vein_mining`, Levels I–V) for pickaxes only (`#minecraft:pickaxes`), available from the enchanting table, villagers, and loot chests.
  - Compatible with Efficiency, Unbreaking, Mending, Fortune, and Silk Touch.
  - Breaks connected same-family ore blocks only (`#c:ores`, `#forge:ores`, vanilla ore tags, `#horizon_qol:vein_mineable_ores`, optional `_ore` suffix fallback; excludes `#horizon_qol:vein_mining_blacklist`).
  - Level caps (including the mined origin block): **I: 8, II: 16, III: 32, IV: 48, V: 64**.
  - Strictly enforces pickaxe mining level on both the origin and every candidate ore (e.g. a wooden pickaxe will not vein-mine diamond ore).
  - Uses `PlayerRef::destroy_block`, preserving durability, enchantments, loot tables, XP, statistics, and spawn protection. Stops cleanly if the pickaxe breaks mid-vein.
  - No sneak toggle and no 1-durability safety stop; managing durability is part of survival balance.
- **Realistic Ore Veins**
  - Native worldgen feature (`horizon_qol:ore_veins`) running in `underground_decoration` (immediately after `underground_ores`) across every biome via `BiomeSelector::everywhere()`.
  - Automatically discovers and reshapes both vanilla and modded ores (`#c:ores`, `#forge:ores`, vanilla ore tags, `#horizon_qol:vein_mineable_ores`, optional `_ore` suffix fallback; excludes `#horizon_qol:vein_mining_blacklist`).
  - Preserves original spawning Y-levels, biome restrictions, dimensions, and rarity, clamping each vein to `[seed.min_y - max_y_drift, seed.max_y + max_y_drift]`.
  - Produces sinuous, pinch-and-swell, branching veins aligned to a deterministic world-space 3D geological fracture field while writing strictly inside each chunk.
  - Slightly richer net (default richness `1.75`) while thinning redundant tiny blobs when 3+ clusters of the same ore share a Y-band (rare 1–2 cluster ores are never dissolved).
  - Braids nearby distinct ore families along shared fracture corridors, skips vanilla `OreVeinifier` mega-veins, swaps stone/deepslate variants across Y=0, never overwrites caves/fluids/bedrock/structures, and keeps `minecraft:ancient_debris` strictly buried.
  - Applies only to newly generated chunks; existing chunks remain untouched.
- **Auto-Smelt Enchantment**
  - Data-driven non-treasure enchantment (`horizon_qol:auto_smelt`, Level I) for pickaxes, shovels, and axes (`#horizon_qol:auto_smelt_tools`), available from the enchanting table, villagers, and loot chests.
  - Mutually exclusive with Silk Touch (`#horizon_qol:exclusive_set/auto_smelt`); optional Fortune synergy (enabled by default).
  - Looks up live `minecraft:smelting` recipes dynamically at runtime (no hardcoded vanilla tables; works with modded ores and blocks automatically) and awards recipe XP with fractional accumulation.
  - Stacks seamlessly with **Vein Mining** and **Tree Felling** so bulk-mined drops smelt and merge at the origin block.
- **Granular Mob Griefing Controls**
  - Replaces vanilla's all-or-nothing `mobGriefing` game rule with individual toggles for Creepers (default on), Endermen (default on), Ghasts, Withers, Silverfish, and Zombies (`Hooks::entity_mob_griefing`).
  - Preserves Creeper/Ghast player damage and knockback, and leaves villagers, sheep, allays, piglins, and foxes untouched.
- **Death Recovery Comfort**
  - Whispers your exact death coordinates and dimension in chat on death (`Hooks::player_died`).
  - Protects player death drops with a configurable despawn timer (vanilla 5m, 15m, 30m, or unlimited by default) and optional owner-only pickup (`Hooks::living_drops`).
- **Grindstone Enchantment Extraction**
  - Place an enchanted item (or multi-enchanted book) in the top Grindstone slot and a plain Book in the bottom slot to extract enchantments onto an Enchanted Book (`Hooks::grindstone_place` / `grindstone_take`).
  - Supports extracting either one enchantment at a time (default) or all eligible enchantments at once, optional source-item consumption, and optional curse extraction; awards `0` XP.
- **Soulbound Enchantment**
  - Data-driven rare enchantment (`horizon_qol:soulbound`, Levels I–III) for durable gear (`#minecraft:enchantable/durability`), mutually exclusive with Curse of Vanishing.
  - Saves Soulbound items on death (`Hooks::living_drops`) and restores them on respawn (`Hooks::player_respawned`), with configurable level decrement (default on) and durability penalty (default `10%`, never breaking items).
- **Pet & Villager Protection**
  - Blocks accidental attacks on your tamed pets (optionally all tamed pets), villagers, and wandering traders (`Hooks::attack_entity`). Hold Sneak to intentionally bypass protection.
- **Farmland Trample Protection**
  - Prevents trampling farmland back into dirt (`Hooks::farmland_trample`). Defaults to protecting players wearing Feather Falling boots and all mobs, with modes for always protecting players or everyone.
- **Expanded Bonemeal**
  - Lets bonemeal grow Sugar Cane, Cactus (up to a configurable max height, default `3`), and Nether Wart, and replicate `#minecraft:small_flowers` and lily pads (`Hooks::bonemeal`).
- **Anvil QoL**
  - Caps anvil XP costs at `anvil.max_cost` (`10`–`39`, default `39`), keeps pure item renames at `1` level without increasing `minecraft:repair_cost`, and caps output prior-work penalties (default `15`) via `Hooks::anvil_update`.
  - *Multiplayer note:* Because Horizon QoL remains `side = "server"`, Anvil QoL works seamlessly in singleplayer and LAN worlds. On a dedicated server with unmodified clients, the client GUI may still show vanilla's `"Too Expensive!"` indicator when vanilla would compute `>= 40` levels even though the server caps the cost (`<= 39`).
- **Silk Touch Extras & Single-Slab Breaking**
  - Allows Silk Touch tools to drop Budding Amethyst (default on), Reinforced Deepslate (default off), and Spawners (default off, awards `0` XP) in `Hooks::block_drops`.
  - Breaking a double slab while not sneaking raycasts your look vector to break only the aimed top or bottom half, leaving the other half intact.
- **XP & Mending QoL**
  - Clumps merging XP orbs into fewer higher-value orbs to cut farm/mining entity lag (`Hooks::experience_orb_merge`).
  - Sneak + right-click an Enchanting Table with a Glass Bottle to fill a Bottle o' Enchanting (`xp_mending.bottle_xp_cost`, default `11` XP).
  - Configurable Mending repair multiplier (`1.0x`–`3.0x`, default `1.0x`) via `Hooks::player_item_mend`.
- **Smart Multiplayer Sleep & Phantom Controls**
  - Configurable multiplayer sleep threshold (`percentage`, default `50%`, or `single_player`) via `Hooks::sleepers_needed`.
  - Optional Phantom insomnia control (`vanilla`, `capped` group size `1`–`4`, or `disabled`) via `Hooks::player_spawn_phantoms`.
- **Auto-Hotbar Refill**
  - Server-side hotbar refill from main inventory (`9..36`) when placing the last block, eating the last food item, or breaking a tool in the main hand (`Hooks::player_inventory_changed`, `Hooks::player_destroy_item`), suppressed while containers are open or right after tossing items.
- **Right-Click Crop Harvest**
  - Right-click mature vanilla or modded `age`-based crops to drop loot (preserving Fortune), deduct 1 seed (optional, default on), and replant at `age = 0` (preserving `facing` on cocoa) via `Hooks::right_click_block`. Supports optional 3×3 AoE with iron/diamond/netherite (or modded higher-tier) hoes.
- **Double Doors & Container Click-Through**
  - Toggles paired doors (excluding `minecraft:iron_door`), adjacent coplanar trapdoors (excluding iron), and paired/stacked fence gates in sync (bounded to `16`; hold Sneak for single).
  - Opens chests, ender chests, and other container block entities right through attached wall signs/banners (unless holding dyes, ink sacs, or honeycomb) or filled item frames (`Hooks::right_click_block`, `Hooks::entity_interact`).
- **In-Game Settings**
  - All 86 options are registered under **Options > Mods > Horizon QoL > Config** with English translations in `assets/horizon_qol/lang/en_us.json`.
  - Full feature guides, enchantment tables, and configuration reference are available on the [Horizon QoL Wiki](https://github.com/sssetheliss/horizon-qol/wiki).

## Development

### Prerequisites

1. [Rust](https://rustup.rs) (`cargo`) and `wasm32-unknown-unknown` target.
2. Install `cargo-horizon-mod` from the pinned Horizon commit:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev 0632bb989214233e82dcd837950a521c15d97d02 cargo-horizon-mod
```

### Build, test, and check

```sh
rustup target add wasm32-unknown-unknown

# Fetch and verify the signed SDK into .horizon/sdk/
cargo horizon-mod check

# Lint and run unit tests
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test

# Pack and verify target/horizon-mod/horizon_qol.hmod
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/horizon_qol.hmod
```

### Updating to a newer Horizon Nightly

```sh
python3 tools/update_pin.py            # current Nightly
python3 tools/update_pin.py <commit>   # or a specific SDK commit
python3 tools/update_pin.py --check    # verify pins match .horizon/sdk/sdk.json
```

## Testing in the Horizon Launcher

From source:
```sh
horizon-launcher native-build . --instance "My Instance" --trust-native-code
```

Or add the GitHub repository URL via the launcher's **Add from source** option (with native code trust enabled).

## Publishing to `horizon-mods`

1. Run `cargo horizon-mod check target/horizon-mod/horizon_qol.hmod`.
2. Attach `horizon_qol-<version>.hmod` and `horizon_qol-<version>.hmod.minisig` to a GitHub Release on this repository.
3. Open a pull request on [horizon-rust/horizon-mods](https://github.com/horizon-rust/horizon-mods) updating `mods/horizon_qol.toml` with the version, filename, SHA-256 hash, minisign `key` (once), and each version's `signature` block from `<asset>.minisig`.

### Release Signing (minisign)

Releases are signed with Ed25519 [minisign](https://jedisct1.github.io/minisign/) keys (the format verified by the Horizon mod registry and launcher):

- Public key file: `horizon_qol.pub` (key ID `DA848F6F52F0CEB4`)
- Public key value: `RWS0zvBSb4+E2gT2nuCEXA0HHNdRJu2AlJvFLaEMl/IMYApzRrDGD2WE`

Verify a downloaded release locally:

```sh
minisign -Vm horizon_qol-<version>.hmod -p horizon_qol.pub
```

#### GitHub Actions setup

Under **Settings → Secrets and variables → Actions** in this repository, configure:

- `MINISIGN_SECRET_KEY` (required): full contents of your minisign secret `.key` file (the base64 line alone is also accepted).
- `MINISIGN_PASSWORD` (optional): passphrase for the secret key, if it is encrypted.

Workflows:

- **Automated releases (`.github/workflows/release.yml`)**: on `v*` tag pushes (or manual dispatch), builds, checks, signs with `tools/sign_hmod.py`, verifies with `cargo horizon-mod check --key --signature`, attaches both `.hmod` and `.hmod.minisig`, and includes the TOML `signature` block in the release notes.
- **Retroactive signing (`.github/workflows/sign-release.yml`)**: manual **Sign Existing Release** workflow that downloads an already-published `.hmod` release asset, signs and verifies it without rebuilding or replacing the `.hmod`, uploads `<asset>.minisig`, and prints the TOML snippet in the job summary.

## License

[MIT](LICENSE)
