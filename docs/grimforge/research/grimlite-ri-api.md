# Grimlite Ri v0.5.2 — Verified Technical Reference

Extracted directly from `Froztt13/Grimlite-Ri` (`v0.5.2` + `main` as of 2026-12-14).

---

## 1. Lua 5.4 Plugin Runtime (`mlua`)
- Plugins are single `.lua` files loaded via **Plugins → Plugin Manager → Browse & Load...**
- Runs on a dedicated worker thread per plugin (`tick_ms` configurable).
- Full Lua 5.4 stdlib (including `io`, `os`, `math`, `string`, `table`).
- Note: `storage` persistent KV API and `list` widget were added after `v0.5.2` (on `main`); in `v0.5.2` binaries, stick to `card`, `row`, `label`, `input`, `checkbox`, `toggle`, `segmented`, `button`, `slider`, `separator`, and standard Lua `io.open` for local files.

### Verified Lua Globals & APIs (`v0.5.2` Binary Verified)
- `log(msg)`, `sleep(ms)`, `ui_state.get(id)`, `ui_state.set(id, val)`
- `player`: `is_logged_in`, `username`, `map`, `cell`, `pad`, `hp`, `max_hp`, `mp`, `max_mp`, `level`, `class_name`, `has_target`, `position`, `join_map`, `jump`, `walk_to`, `set_spawn_point`, `attack`, `set_auto_attack`, `is_auto_attack`, `use_skill`, `force_use_skill`, `skill_available`, `get_aura`, `has_item`, `is_equipped`, `equip_item`, `equip_potion`, `accept_quest`, `complete_quest`
  - **Important `v0.5.2` caveat:** `player.room_id()` does **NOT** exist in `v0.5.2`. To load Bank items into memory without a room ID, call `flash.call("openBank")` (or inspect `flash.get_object("world.curRoom")` if a packet needs room ID).
  - **Important Flash return caveat:** `flash.call(...)` may return `"false"` as a string (truthy in Lua!). Prefer native `player.has_item` / `player.is_equipped` / `player.equip_item` and coerce `flash.call` booleans via `v == true or v == "true" or v == 1 or v == "1"`.
- `options`: `set_infinite_range`, `set_lag_killer`, `set_hide_players`, `set_disable_animations`, `set_provoke_monsters`, `set_enemy_magnet`, `set_skip_cutscenes`, `set_walk_speed`, `set_fps`, `set_low_resource`
- `packet`: `send_server(raw)`, `send_client(raw)`
- `flash`: `call(method, ...args)`, `get_object(path)`

---

## 2. Verified Flash `ExternalInterface` Methods (`Externalizer.as`)
Usable via `flash.call(method, ...args)` in Lua:
- **Inventory / Bank / Equip:**
  - `hasItem(name, qty)`, `hasTempItem(name, qty)`, `hasBankItem(name, qty)`
  - `isEquipped(name)`, `equipItem(name)`, `equipPotion(itemId, desc, file, name)`
  - `openBank()`, `transferToInv(name)`, `transferToBank(name)`
- **Shops & Quests:**
  - `loadShop(shopId)`, `isShopLoaded(shopId)`, `buyItem(shopId, name)`, `buyItemQty(name, qty)`, `buyItemQtyById(qty, itemId, shopItemId)`, `sellItem(name)`
  - `loadQuest(id)`, `isQuestLoaded(id)`, `isQuestCompletedOnce(id)`, `isQuestAvailable(id)`, `acceptQuest(id)`, `completeQuest(id, itemId, qty)`, `isQuestInProgress(id)`, `canCompleteQuest(id)`
- **Combat & World:**
  - `attackMonster(name)`, `attackMonsterByMonMapId(id)`, `findHuntCell(nameFilter, mostMonstersOnly)`
  - `getMonstersInCell(cell)`, `getVisibleMonstersInCell()`
  - `useSkill(index)`, `forceUseSkill(index)`, `skillAvailable(index)`, `getAurasValue(isSelf, auraName)`
  - `cancelTarget()`, `cancelAutoAttack()`, `rest(full)`, `getMapItem(id)`, `rejectDrop(name, id)`

---

## 3. Verified Flash Object Paths (`flash.get_object(...)`)
- `world.myAvatar.objData` — Username, Level, Gold, ACs (`intCoins`), Account creation (`dCreated`), quest progress bitstrings (`ia0`, `ia1`, `id0`, etc.), equipped metadata
- `world.myAvatar.factions` — All faction reputations & rank points
- `world.myAvatar.items` — Full Inventory array (`sName`, `sType`, `iQty`, `iStk`, `bCoins`, `bUpg`, `bEquip`, `sMeta`, `EnhID`, `EnhLvl`, `EnhPatternID`, `ItemID`)
- `world.bankinfo.items` — Full Bank array (same schema; requires Bank to be loaded once or `%xt%zm%loadBank%<roomId>%All%`)
- `world.myAvatar.houseitems` — House inventory array
- `world.monsters` — Active monsters in map including `objData.sRace` (`Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, etc.)

---

## 4. `.gbot` Capabilities (`v0.5.2` Binary & Upstream Verified)
- **Pre-Flight Loadout Commands:**
  - Unbank from Bank: `{"$type":"Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire","TransferFromBank":true,"ItemName":"<name>"}`
  - Bank to Bank: `{"$type":"Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire","ItemName":"<name>"}`
  - Equip item/class: `{"$type":"Grimoire.Botting.Commands.Item.CmdEquip, Grimoire","ItemName":"<name>"}`
- **Combat & Flow:** `CmdKill`, `CmdKillFor`, `CmdShortHunt`, `CmdQuestHunt`, `CmdRest`, `CmdJoin`, `CmdMoveToCell`, `CmdAcceptQuest`, `CmdCompleteQuest`, `CmdMapItem`, `CmdLabel`, `CmdGotoLabel`, `CmdLoadBot`, `CmdReturn`, conditional `Statements` (`CmdMapIsNot`, `CmdCellIsNot`, `CmdNotInInventory`, `CmdInBank`, etc.).
- **Servers (`v0.5.2`):** `Artix`, `Gravelyn`, `Yorumi`, `Espada`, `Twilly`, `Twig`, `Sepulchure`, `Safiria`, `Galanoth`, `Alteon`, `Swordhaven (EU)`, `Sir Ver`, `Yokai (SEA)`.
- **Auto Quest:** Grimlite Ri `v0.5.2` automatically serializes quest accept-first priority before running the first bot command.

---

## 5. v0.9 Phase 1 Read-Only Upstream Audit Findings (2026-12-22)
- **`ExitCombatBeforeQuest` (`bot/src/commands/quest.rs:484-529`):** Safe. `exit_combat_in_place` calls `cancelTarget` and `moveToCell` using the player's **current cell** (fallback `"Enter"`) and current pad (fallback `"Spawn"`), **never** fake cell `"Blank"`. Skipped cleanly when Maid is running. Per Q12, `normalize_gbot_for_engine` preserves `ExitCombatBeforeQuest`.
- **`CmdQuestCompleted` (`bot/src/commands/statements.rs:102-109`):** Evaluates Flash `canCompleteQuest(quest_id)` (ready to turn in), **not** `isQuestCompletedOnce(quest_id)` (completed historically). Safe for `CmdKillFor` empty-`ItemName` loop expansion.
- **`CmdQuestHunt` (`bot/src/commands/combat.rs:208-248`):** Accepts `quest_id` if `> 0`, ensures map/cell/pad, loops kills until `canCompleteQuest(quest_id)` (or item quantities when `quest_id <= 0`), then calls `complete_quest(quest_id, -1, 1)`.
- **`StatementCommand` consumption (`bot/src/commands/mod.rs:214-226`):** Returns `idx + 1` when true, `idx + 2` when false (always consumes exactly one following command). When normalizing a `CmdKillFor` loop that immediately follows a statement, GrimForge wraps it in a `CmdGotoLabel <uniq>_START` / `CmdGotoLabel <uniq>_END` pair so conditional skipping remains exact without inverting the statement.
- **`CmdGotoLabel` field name (`bot/src/engine/gbot.rs:1379-1381`):** Upstream reads `"Label"` only (not `"Name"`). Fixed in `compile_mission_spec` and normalized for legacy scripts.
- **`CmdStop` (`bot/src/engine/gbot.rs:1458`):** Upstream recognizes `"CmdStop"` only (`"CmdStopBot"` became `BotCommand::Unknown`). Fixed in `compile_daily_bundle` and normalized in `normalize_gbot_for_engine`.
- **Note on `exit_combat_to_blank` (`bot/src/commands/mod.rs:117-129`):** Only used before `Join` map transitions in upstream (read-only, untouched).
