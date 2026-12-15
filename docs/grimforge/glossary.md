# GrimForge

Multi-account AdventureQuest Worlds progression intelligence, enhancement planning, boost-loadout optimization, and bot compilation for Grimlite Ri.

## Language

### Telemetry & Account State

**Account Workspace**:
A player-specific local directory under `accounts/` storing one character's preferences (`preferences.json`), gzipped last snapshot (`last_snapshot.json.gz`), CharPage cache, and exported reports or bots.
_Avoid_: Profile folder, account repo, user directory

**Telemetry Dump**:
The raw, unnormalized character state captured directly from a live game session across avatar data, reputations, inventory, bank, and house items.
_Avoid_: Raw export, scrape, save file

**Normalized Snapshot**:
A dated, cleaned representation of an account's state derived from a Telemetry Dump and optional public badge data, used to compute progression diffs over time.
_Avoid_: Cached state, dump copy, profile backup

**Account Preferences**:
Non-secret, player-owned configuration for an Account Workspace, such as preferred server, favorite classes per role, pinned items, and manual enhancement overrides.
_Avoid_: User settings, profile metadata

### Equipment, Boosts & Enhancements

**Equipment Slot**:
One of the character's equippable gear positions: Weapon, Class, Armor, Helm, Cape, Pet, or Amulet.
_Avoid_: Gear slot, item category

**Enhanceable Slot**:
One of the four Equipment Slots that carry an enhancement level and pattern: Class, Weapon, Helm, and Cape. Armor and Pet are excluded.
_Avoid_: Stat gear, upgradeable slot

**Boost Category**:
A single bonus dimension carried by gear, either universal damage (`dmgAll`), a specific monster race (`Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`), or a resource rate (`exp`, `cp`, `rep`, `gold`).
_Avoid_: Bonus type, multiplier group, stat tag

**Boost Stack**:
A complete combination of equipped items across Equipment Slots evaluated under AQW's stacking rules (highest single value per Boost Category, with universal damage multiplying against matching racial damage).
_Avoid_: Gear combo, stat set, equipment build

**Enhancement Pattern**:
One of AQW's standard stat templates applied to an Enhanceable Slot (Adventurer, Fighter, Thief, Hybrid, Wizard, Healer, SpellBreaker, or Lucky).
_Avoid_: Stat template, enhancement class

**Enhancement Recipe**:
A target enhancement setup for a specific class or combat role across Class, Weapon, Helm, and Cape, ordered from unlocked Standard and Awe options up to Endgame Forge tiers.
_Avoid_: Build guide, enh setup

**Enhancement Plan**:
A concrete, account-specific list of Enhanceable Slot upgrades comparing an item's current enhancement level and pattern against its recommended Enhancement Recipe, gated to enhancements already unlocked on that account.
_Avoid_: Upgrade list, auto-enhance script

**Protection Policy**:
The safety rule determining which unequipped AC-tagged items may never be moved automatically to the Bank when freeing inventory space (favorite classes, utility pets, consumable boosts, quest reagents, and player-pinned items).
_Avoid_: Safe list, bank filter, exclusion list

### Loadouts, Auditing & Knowledge

**Loadout Bundle**:
A precomputed, account-specific collection of optimal Boost Stacks, Role Presets, Protection Policy exclusions, and Enhancement Plans produced by `grimforge_core` for direct execution by `FlashBridge` inside `GrimForge.exe`.
_Avoid_: Gear config, preset dump, loadout cache

**Role Preset**:
An optional combat loadout combining a target Class with its optimal Boost Stack for a gameplay role such as Farm, Solo, or Support.
_Avoid_: Class build, combat profile

**Audit Report**:
A deterministic progression analysis rendered in the native `Audit` panel (and optionally exported to Markdown) covering unclaimed Book of Lore milestones, enhancement level gaps, boost gear needing enhancement, Forge and reputation gaps, progression diffs, and Account-Aware Secrets.
_Avoid_: Account summary, status doc

**Account-Aware Secret**:
A high-ROI community shortcut, IoDA rule, or hidden freebie paired with an ownership condition so it is surfaced only when relevant to a specific account.
_Avoid_: Tip, wiki note, guide item

**Catalog Entry**:
A verified, language-agnostic game fact (class, enhancement, milestone, shop, mission, or secret) carrying provenance metadata about how and when it was verified.
_Avoid_: Hardcoded item, wiki fact

### Bots & Multi-Account Synergy

**Mission Spec**:
A concise, account-independent description of a farming or questing objective (maps, cells, quest IDs, target drops, monster race, and combat role) compiled into a runnable bot.
_Avoid_: Bot template, quest script

**Compiled Bot**:
A validated, account-adapted bot produced either by patching an existing upstream/community bot or by compiling a Mission Spec with the account's best owned class, preferred server, and Pre-Flight Block.
_Avoid_: Patched bot, custom script

**Pre-Flight Block**:
The opening sequence of commands injected into a Compiled Bot to unbank, equip, and activate the account's optimal Boost Stack and consumables before combat begins.
_Avoid_: Setup commands, startup routine

**Synergy Plan**:
A multi-account coordination plan mapping complementary classes, Forge priorities, and party/follower roles across two or more Account Workspaces.
_Avoid_: Duo guide, party config
