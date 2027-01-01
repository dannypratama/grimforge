# GrimForge Beginner Quickstart (Windows x64 & Android)

New to **GrimForge v1.0.0** or returning to *AdventureQuest Worlds* after years away? This guide walks you from first launch to running synced 5-slot loadouts, verified enhancements, Ultra Boss prep, and account-tailored bots in under 5 minutes—with **zero terminal commands** and **zero manual plugin setup**.

---

## 1. Launching, Language & Workspace Layout

- **Windows (x64):** Extract `grimforge-v1.0.0-windows-x64.zip` and run **`GrimForge.exe`**.
- **Android (`arm64-v8a`):** Install `grimforge-v1.0.0-android-arm64-v8a.apk` (`com.grimforge.client`, side-by-side installable). Tap the collapsible Left Rail toggle for all 8 panels plus the Android-exclusive **Quick Command Deck** (`RailPanel::Quick` — 2×2 hero touch controls, Floating Keys toggle, Cell/Pad Jump, and 1-tap Hot Maps). Future signed releases update directly via the **in-app APK updater** (SHA-256 verified) without uninstalling.

1. Log in to your AQW account (or click **Accounts** in the top bar to save login profiles for one-click sign-in). Click **`+`** in the top tab bar anytime to open multiple accounts side-by-side.
2. **Live Language Switching:** Open **`Options` → `GrimForge`** to switch between **English (`en-US`)** and **Bahasa Indonesia (`id-ID`)** live without restarting.
3. **Compact (`480px`) & Wide (`760px`) Dock Modes:** Click **`Wide`** / **`Compact`** in any panel header to switch between a compact sidebar and a full 2-column workspace. GrimForge remembers your preferred width independently for each of the 8 panels (`Bot` and `Packets` start Wide; the other 6 start Compact).
4. **Zen Mode (`Ctrl+F12`):** Press **`Ctrl+F12`** (or click **`Zen`** at the bottom of the Left Rail) to hide the entire sidebar for an unobstructed game viewport; click the floating exit pill or press **`Ctrl+F12`** again to restore your dock.

---

## 2. Everyday 4-Step GrimForge Workflow

### Step A — Click `Sync` (Top Command Bar)
1. Once your character is standing in a map (e.g., `/join battleon`), click **`Sync`** in the top AQW command bar.
2. GrimForge silently captures your character data, Inventory, Bank, House items, Factions, and cached CharPage badges locally into `%APPDATA%/GrimForge` (never uploaded or committed to Git).
3. Your preferences and last snapshot reload automatically on your next launch.

### Step B — Audit & Plan (`Audit` on the Left Rail)
- **Today in AQW:** See live EST Daily/Weekly reset countdowns, active Artix server boosts (with **4x Boost Stacker** alerts), and current seasonal reminders.
- **Overview & Farm Monitor:** Track real-time Gold/XP/Rep/Drop rates, Near-Cap alerts (`90M+` Gold or `>=95%` stack), Enhancement Level gaps, and owned meta classes.
- **Book of Lore & Account Value (3 Sub-Tabs):**
  - **`Badges & Years`:** Track **1–18 Years Played** milestones (free ACs, boost capes, `/join nostalgiaquest`, 15-Year IoDA) and browse the **Badge Vault** with category/unclaimed filters plus on-demand **`Load CharPage Badges`**.
  - **`Account Value`:** Track **Wheel of Doom → WIoDA** (`Treasure Potion / 1,000`), **Bonus Package Advisor**, **Free 1,500 AC/yr & Honourable Hero**, **Free Valencia Codes** (`/join museum`), and **Membership & Total AC Milestones**.
  - **`IoDA Advisor`:** Anti-regret rules and curated IoDA picks filtered against owned items.
- **Hard-Farms, 47 Factions & Dependency Tree:** Track **32 iconic Hard-Farms** (Inv + Bank Wiki-normalized material calculator), the **47-Faction roadmap**, and your **21 Tri-State Endgame Dependency Trees** (`Satisfied` / `Missing` / `Manual Check`).
- **Builder v2 & AI Strategy Assistant:** Compile any of the 26 built-in multi-stage missions into an account-tailored `.gbot`, or copy your visible account context to any external AI and paste back a validated JSON plan.

### Step C — Gear Up & Enhance (`Loadout` on the Left Rail)
- Pick any **Boost Preset** (`All`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `XP / CP`, `Rep`, `Gold`) or **Role Preset** (`Farm`, `Solo`, `Support`) and click **Equip Loadout**—GrimForge optimizes **all 5 slots** (`Weapon`, `Armor`, `Helm`, `Cape`, `Pet`) simultaneously, safely moves unprotected unequipped AC gear to Bank if bag space is needed, unbanks your optimal boost stack, and equips it.
- Toggle **Auto-Match Map Race** to switch racial boost gear automatically when changing maps, or use **Sweep Unprotected AC** to clear bag space safely.
- Review the **Enhancement Advisor** (`Standard` → `Awe` → 19 Forge BiS recipes across 66 curated classes) and use **Enhance All** (runs only on verified shops while out of combat with sufficient Gold, never overwriting Forge procs).
- Need to adjust Forge unlocks, Preferred Server, or Custom Bot Pack folder? Click **Account Settings** in the top summary bar (or open **`Options` → `GrimForge`**).

### Step D — Run Smart Bots & Coordinate Ultras (`Bot`, `Ultra & Party`, & `Tools`)
- **1-Click GrimForge-Pack Manager (`Bot` → `Bot Manager`):** Click **`Install`** to download all **1,367** optimized `.gbot` scripts (~3.1 MB, SHA-256 verified) directly inside Windows or Android—zero manual extraction needed.
- **Smart Bot Library (`Bot` → `Smart Bot`):** Browse indexed `.gbot` scripts from `GrimForge-Pack`, local `bots/`, or SAF folders, patch any community `.gbot` to your owned classes, use **Crash Recovery**, or enable **Story Resume**. Every `.gbot` passes through GrimForge's strict validator & Options Guard before running.
- **Ultra & Party (`Ultra & Party`):** Check 4-player comps across **13 Ultra Boss encounters**, verify consumable & Scroll of Enrage stock (with 1-click unbank), inspect taunt charts, copy formatted LFG callouts, or push **Maid Remake** configs directly to open follower tabs.
- **Server Sniper, Precision Fast Travel & Protocol Recorder (`Tools` & `Packets`):** Auto-retry full servers safely, jump directly to curated `Map + Cell + Pad` farm spots (public or private `-9999`), search Quest/Shop IDs using **137 AQW acronyms**, use Loaders with ID `-/+` steppers, or record verified shop/quest IDs cleanly.

---

## 3. Recommended Settings (`Options` → `Gameplay & Render`)

| Setting | What It Does | Recommended |
| :--- | :--- | :---: |
| **Infinite Attack Range** | Hits monsters anywhere in the current room without walking across the screen. | **ON** |
| **Skip Cutscenes** | Skips repetitive story cutscenes during quest loops (automatically guarded on Story bots). | **ON** |
| **Auto Relogin (Disconnect-Only)** | Reconnects through tiered fallback servers only on genuine disconnect (never interrupts manual stop). | **ON** |
| **Lag Killer** | Hides map artwork to reduce CPU/GPU usage during long AFK or multi-tab sessions. | **ON** (AFK) |
| **Provoke Monsters** | Aggros all monsters in the room automatically (great for AoE farmers, risky on fragile classes). | **Situational** |
