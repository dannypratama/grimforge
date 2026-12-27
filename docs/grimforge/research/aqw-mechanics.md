# AQW Mechanics & Flash Data Reference

Verified game mechanics, Flash JSON serialization quirks, boost math, enhancement identifiers, and server packet formats used across **GrimForge**.

> **Provenance rule:** Every fact below is marked with how it was verified. Items marked `PENDING LIVE DRY-RUN` must be tested on a single non-critical item in-game before automated batch execution.

---

## 1. Flash JSON Serialization Quirks (`Verified: live dump`)

Objects retrieved via `flash.get_object(...)` (`world.myAvatar.items`, `world.bankinfo.items`, `world.myAvatar.houseitems`) mix types between Inventory and Bank:

- **Mixed Booleans:** `bCoins`, `bEquip`, `bBank`, `bUpg`, `bTemp`, `bHouse`, `bStaff`, `bPTR` appear as either booleans (`true` / `false`) or integers (`1` / `0`). Always coerce `value === true || value === 1 || value === "1"`.
- **Class Points in `iQty`:** For `sType === "Class"` (`sES === "ar"`), `iQty` stores accumulated Class Points (`302500` = Rank 10), not stack count.
- **AC Tag (`bCoins`):** Items with `bCoins == true` occupy **0 Bank slots**. Non-AC items (`bCoins == false`) consume paid Bank slots and must never be auto-banked.

---

## 2. Equipment Slot Codes (`sES`) & Enhanceable Slots (`Verified: live dump`)

| `sES` Code | Meaning | Example `sType` Values | Has `EnhLvl` / `EnhID` / `EnhPatternID`? |
| :--- | :--- | :--- | :--- |
| `Weapon` | Weapon | `Sword`, `Axe`, `Mace`, `Dagger`, `Staff`, `Polearm`, `Bow`, `Gun`, `HandGun`, `Wand`, `Whip`, `Gauntlet` | **Yes** |
| `ar` | Class | `Class` | **Yes** |
| `he` | Helm | `Helm` | **Yes** |
| `ba` | Cape | `Cape` | **Yes** |
| `co` | Armor | `Armor` | **No** (`EnhLvl: undefined`, `EnhID: 0`) |
| `pe` | Pet | `Pet` | **No** (`EnhLvl: undefined`, `EnhID: 0`) |
| `am` | Amulet / Necklace | `Necklace` | **No** |
| `mi` | Misc / Reagent | `Resource`, `Misc`, `Quest Item` | **No** |
| `None` | Non-equippable | `ServerUse`, `Item` (potions), `Note`, `Enhancement` | **No** |

**Design consequence:** Exactly **4 slots** carry enhancements (`ar`, `Weapon`, `he`, `ba`). Swapping `co` (Armor) or `pe` (Pet) for boost gear never reduces stats or overwrites Awe/Forge enhancements.

---

## 3. `sMeta` Boost Tags & Parsing Traps (`Verified: live dump`)

Items expose boost metadata in `sMeta` as comma-separated `key:value` pairs or bare tokens:

- **Valid Boost Multiplier Keys (numeric float > `1.0`):**
  - **Damage All:** `dmgAll` (e.g., `dmgAll:1.15` = +15%, `dmgAll:1.51` = +51%)
  - **Racial Damage:** `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human` (e.g., `Undead:1.75` = +75%)
  - **Resource Multipliers:** `exp`, `cp`, `rep`, `gold` (e.g., `cp:1.25,gold:1.25,rep:1.25,exp:1.25`)
- **Known Non-Boost Traps (MUST IGNORE when parsing boosts):**
  - `anim:<effect>` and `chance:<float>` (e.g., `anim:ef_sb,chance:.3,rep:1.15` — `chance` is animation proc probability, not a boost).
  - Bare numeric strings (e.g., `"24"`, `"207"`, `"1860"`) on Classes/Potions are internal IDs (`metaValues.ref`), not boosts.
  - Bare flags such as `NoSell` or `Bank`.

---

## 4. AQW Boost Stacking Math (`Verified: AQW Wiki & game mechanics`)

1. **Same-Category Non-Stacking (Highest Wins):**
   Equipping multiple items in the same boost category (`dmgAll`, any single race, `exp`, `cp`, `rep`, `gold`) applies **only the highest single item** in that category.
   - Example: `Armor of Awe` (+25% XP) + `Cape of Awe` (+25% XP) + `Helm of Awe` (+25% XP) = **+25% XP**, not +75%.
2. **Cross-Category Multiplicative Damage Stacking:**
   The highest `dmgAll` item and the highest matching racial item multiply together:
   $$\text{Effective Damage Multiplier} = \max(\text{dmgAll}) \times \max(\text{Racial}_{\text{target}})$$
   - Example: `+51% dmgAll` weapon (`1.51`) + `+35% Undead` armor (`1.35`) = `2.0385x` (+103.85% damage vs Undead).
3. **Slot Economy Principle:**
   Because resource boosts do not stack with themselves, dedicating a single non-enhanceable slot (e.g., Armor `co` or Pet `pe` if carrying +25%/+30% resource boosts) frees `Weapon`, `he`, and `ba` for `dmgAll`, racial damage, and Forge enhancements.

---

## 5. Standard Enhancement Pattern IDs (`EnhPatternID`) (`Verified: live dump + AQW client enum`)

| `EnhPatternID` | Pattern Name | Notes |
| :---: | :--- | :--- |
| `1` | **Adventurer** | Default / starter Lv 1 enhancement |
| `2` | **Fighter** | Strength / Endurance melee scaling |
| `3` | **Thief** | Dexterity / Evasion / Haste dodge scaling |
| `5` | **Hybrid** | Mixed physical/magical (generally outdated vs Lucky/Wizard) |
| `6` | **Wizard** | Intellect / Wisdom caster scaling |
| `7` | **Healer** | Endurance / Intellect / Wisdom healing scaling |
| `8` | **SpellBreaker** | Hybrid caster + crit scaling |
| `9` | **Lucky** | Primary Luck/Crit meta pattern for most physical & endgame classes |

*(Awe Weapon enhancements and Forge Helm/Cape/Weapon enhancements use distinct `EnhID` values or Forge patterns; exact `EnhID` / Forge detection mappings are tracked in `data/enhancements.json` as verified live.)*

---

## 6. Server Packets Reference

### Bank Loading (`Verified: live Grimlite Ri plugin`)
```text
%xt%zm%loadBank%<roomId>%All%
```
Populates `world.bankinfo.items` when Bank has not yet been opened in the current session.

### Verified Enhancement Shop IDs (`Verified: live dump 2026-12-15`)
- Standard `<= Lv 50` shops (`141`–`147`, e.g., `#147 Lucky Enhancement Shop`) return `items: []` for high-level characters.
- **Level 50+ Standard Shops:**
  - `#763` (`Lvl 50+ Lucky Enh`, **204 items**, `PatternID: 9`) — **Verified Live**
  - `#765` (`Lvl 50+ Wizard Enh`, **204 items**, `PatternID: 6`) — **Verified Live**
  - Mixes `bUpg: false` free-to-play levels (e.g., `88`, `91`, `92`) with `bUpg: true` member levels (`89`, `90`). Always filter `bUpg == false` unless `world.myAvatar.objData.iUpgDays > 0`.
- **Awe Enhancement Shops (`sES: "Weapon"`, all `bUpg: false`, 10-level brackets `1, 10, ..., 90, 100`):**
  - `#639` (`Lucky Awe Enh`, **55 items**, `PatternID: 9`) — **Verified Live**
  - `#636` (`Wizard Awe Enh`, **55 items**, `PatternID: 6`) — **Verified Live**
  - `#633` (`Hybrid Awe Enh`, **55 items**, `PatternID: 5`) — **Verified Live**

### In-Game Shop Enhancement (`Verified: live Grimlite Ri v0.5.2`)
```text
%xt%zm%enhanceItemShop%<world.areaId>%<targetItem.ItemID>%<shopEnh.ItemID>%<shopId>%
```
- Load target shop first (`flash.call("loadShop", shopId)` → wait `1500ms`), select highest eligible `ItemID` matching `sES` (+ `sName` for Awe), `iLvl <= playerLevel`, and `bUpg == false` for non-members.
- Room ID is read directly from `flash.get_object("world.areaId")`.

---

## 7. Inbound SmartFox JSON Packets & `bot/src/capture` Spike (`OSS-12` / `OSS-13`)

### Read-Only Spike Result (`bot/src/network/capture.rs` & `bot/src/lib.rs`)
- `Bot::new()` unconditionally calls `capture.start()` at startup.
- `bot.capture` (`Arc<CaptureProxy>`) exposes `add_interceptor(Arc<dyn Interceptor>)` and `remove_interceptor(&Arc<dyn Interceptor>)` publicly.
- `CaptureProxy::process` automatically zlib-inflates inbound server packets (`outbound == false`) and invokes every registered `Interceptor` even while Sniffer UI logging is OFF.
- **Architectural consequence:** GrimForge can attach a zero-mutation, wait-free `Interceptor` (skipping `outbound == true` and substring pre-filtering `"addGoldExp"` / `"dropItem"` before JSON deserialization, sending via bounded `try_send`) with **0 modifications** to `bot/`, **0 Npcap**, and clean unregister in `Drop`.

### Inbound JSON Telemetry Envelopes (`Verified: bot/src/game/state.rs` & `Shell1010/aqw-utils` MIT)
SmartFox JSON packets arrive wrapped as `{"t":"xt","b":{"r":<roomId>,"o":{"cmd":"<cmd>", ...}}}`:
- **`addGoldExp`**: `{ "cmd": "addGoldExp", "intGold": <i64>, "intExp": <i64>, "iRep": <i64>, "typ": "m" | "q" }`
  - `typ == "m"` indicates a monster death / kill; `typ == "q"` (or omitted) indicates quest turn-in rewards.
- **`dropItem`**: `{ "cmd": "dropItem", "items": { "<ItemID>": { "ItemID": <i64>, "sName": "<name>", "iQty": <i64>, "bCoins": 0|1 } } }`
- **Additional Power-User JSON Commands (reference only):** `sAct` (live class skills/passives), `stu` (stat update), `aura+p` (passive aura), `ct` (combat tick).

### Verified Flash Object Paths for Live Protocol Recording (`OSS-21`, read-only verified in `bot/src/game/grabber.rs` & `GrimliteRev` CC0)
- `world.shopinfo` — active shop metadata (`ShopID`, `sName`, `Location`, `items[]` with `ItemID`, `ShopItemID`, `EnhID`, `EnhPatternID`, `ProcID`, `bCoins`, `iCost`).
- `world.questTree` — loaded quest tree keyed by Quest ID (`QuestID`, `sName`, `iSlot`, `iValue`). *(Note: path is `world.questTree`, not `world.quests`.)*
- `world.myAvatar.items` — inventory items carrying live `EnhID`, `EnhPatternID`, `ProcID`, and `EnhLvl` on equipped/owned Forge & Awe gear.

---

## 8. Combat Stat Models, DoT Scaling & Consumables Reference (`Advisory: AQW Hub / AQWDex, Oct 2026`)

Clean-room reference summary from **AQW Hub** (`aqwhub.com/aqwdex` & `Forge Guide`, updated through Oct 2026) to guide Ultra War Room advice (`v0.11`) and the planned **In-App Build / DPS Expected-Value Estimator** (`OSS-27`, `v0.12`).

> **Provenance note:** All numbers and formulas below are advisory game-mechanics references (`verified: false` for server packets). Do **not** treat Forge entries as verified `ShopID`/`ProcID`/`EnhPatternID` values for Auto-Enhance until confirmed via live dump.

### 8.1 Eight Class Stat Models
AQW classes distribute base stats (`STR`, `INT`, `DEX`, `WIS`, `END`, `LUK`) according to 8 archetypes:
1. **Tank Melee** — high `STR`/`END` survivability and steady physical scaling.
2. **Dodge Melee** — high `DEX`/`LUK` evasion and haste (e.g., solo dodge specialists).
3. **Power Melee** — offensive `STR`/`LUK` physical burst scaling.
4. **Offensive Caster** — high `INT`/`LUK` magical damage and crit pressure.
5. **Defensive Caster** — balanced `INT`/`END`/`WIS` sustain and mitigation.
6. **Power Caster** — maximized `INT` spell-power scaling.
7. **Luck Hybrid** — `LUK`-heavy mixed AP/SP crit scaling (dominant endgame DPS model).
8. **Full Hybrid** — balanced physical/magical distribution (`STR`/`INT`/`DEX`/`WIS`/`END`/`LUK`).

### 8.2 Damage Functions, Expected Value & DoT Scaling
- **Primary Scaling Bases:** `AP` (Attack Power, physical), `SP` (Spell Power, magical), and `AP+SP` (hybrid skills), combined with Weapon DPS and weapon range.
- **Skill Damage Types:** `Physical`, `Magical`, `True` (bypasses normal defense/resist layers), and `DoT` (Damage over Time).
- **Expected-Value (EV) DPS Weighting:**
  $$\text{EV}_{\text{hit}} = p_{\text{hit}} \cdot \Big( (1 - p_{\text{crit}}) \cdot D_{\text{normal}} + p_{\text{crit}} \cdot D_{\text{crit}} \Big)$$
  where forced-hit / forced-crit skills clamp `p_hit` or `p_crit` to `1.0` before factoring cooldown (capped by haste), mana cost/refund, and stacking aura multipliers.
- **DoT Scaling Behavior:** Standard DoT ticks **cannot crit** and scale from skill coefficient + `AP`/`SP` (and `All`/`Racial` outgoing boosts & DoT-specific modifiers) rather than Crit Multiplier; DoT effects apply reliably through high-defense/dodge encounters.

### 8.3 Forge Enhancements & Stat Progression Summary (19 Enhancements)
- **Helm Forge (5):** `Vim` (high `DEX`/`WIS`, haste & `-33%` mana cost via *Ether*), `Pneuma` (high `INT`, `+10%` Hit via *Clairvoyance*), `Anima` (high `STR`, `+10%` Hit via *Clairvoyance*), `Examen` (high `WIS`/`INT`, `-33%` mana cost via *Ether*), `Hearty` (massive `END`/HP scaling for tanking & HP-scaling classes).
- **Cape Forge (5):** `Vainglory` (`+15%` outgoing dmg, `-50%` healing intake), `Lament` (`+20%` Crit Chance, `-5%` Haste), `Penitence` (`+25%` Damage Resistance, `-25%` DoT), `Avarice` (`+10%` Haste, `-35%` Damage Resistance), `Absolution` (`+50%` Healing output, `-20%` physical dmg).
- **Weapon Forge (9):** Early (`Lacerate`, `Smite`, `Praxis`) and Endgame (`Valiance`, `Elysium`, `Arcana's Concerto`, `Dauntless`, `Acheron`, and reworked **`Ravenous`** — Skill 3 execute proc with *Consumed* stacking target debuff).
- **Protocol Guard:** Every Forge `ShopID`, `EnhPatternID`, and `ProcID` remains `verified: false` in `data/enhancements.json` until proven by live capture.

### 8.4 Consumable Buff Presets (31 Tonics / Elixirs / Philtres / Scrolls)
AQWDex catalogs **31 stat-buff consumables** across 4 mutually complementary slots (verify exact live item values before hard-coding DPS math in `OSS-27`):
- **Tonics (Stat Base):** e.g., `Fate Tonic` (+LUK), `Sage Tonic` (+INT), `Might Tonic` (+STR), `Body Tonic` (+END), `Judgement Tonic` (+WIS), `Velocity Tonic` (+DEX) — plus *Unstable* variants.
- **Elixirs (Combat Multipliers):** e.g., `Potent Battle Elixir` (+Phys dmg), `Potent Malevolence Elixir` (+Mag dmg), `Potent Destruction Elixir` (+Crit dmg), `Potent Revitalize Elixir` (+HoT), `Divine/Keen/Velocity Elixirs` — plus *Unstable* variants.
- **Potions / Philtres (Short Burst):** e.g., `Potent Honor Potion` / `Potent Malice Potion` (+all outgoing dmg burst), `Felicitous Philtre` (+LUK burst safe against *Noxious Decay*), `Velocity/Focus/Shielding` potions.
- **Utility Scrolls (Spellcrafting):** e.g., `Scroll of Enrage` (mandatory Ultra taunt), `Scroll of Life Steal` (safe sustain without active heal inversion), `Scroll of Decay` (heal-block backup).
