# GrimForge Beginner Quickstart (`GrimForge.exe`)

New to **GrimForge** or returning to *AdventureQuest Worlds* after years away? This guide walks you from first launch to running synced loadouts, verified enhancements, Ultra Boss prep, and account-tailored bots in under 5 minutes—with **zero terminal commands** and **zero manual plugin setup**.

---

## 1. Launching, Language & Workspace Layout

1. Extract your Windows x64 release archive (`grimforge-*-windows-x64.zip`) and run **`GrimForge.exe`**.
2. Log in to your AQW account (or click **Accounts** in the top bar to save login profiles for one-click sign-in). Click **`+`** in the top tab bar anytime to open multiple accounts side-by-side.
3. **Live Language Switching:** Open **`Options` → `GrimForge`** (or the desktop menu) to switch between **English (`en-US`)** and **Bahasa Indonesia (`id-ID`)** live without restarting.
4. **Compact (`480px`) & Wide (`760px`) Dock Modes:** Click **`Wide`** / **`Compact`** in any panel header to switch between a compact sidebar and a full 2-column workspace. GrimForge remembers your preferred width independently for each of the 8 panels (`Bot` and `Packets` start Wide; the other 6 start Compact).
5. **Zen Mode (`Ctrl+F12`):** Press **`Ctrl+F12`** (or click **`Zen`** at the bottom of the Left Rail) to hide the entire sidebar for an unobstructed game viewport; click the floating exit pill or press **`Ctrl+F12`** again to restore your dock.

---

## 2. Everyday 4-Step GrimForge Workflow

### Step A — Click `Sync` (Top Command Bar)
1. Once your character is standing in a map (e.g., `/join battleon`), click **`Sync`** in the top AQW command bar.
2. GrimForge silently captures your character data, Inventory, Bank, House items, Factions, and cached CharPage badges locally into `%APPDATA%/GrimForge` (never uploaded or committed to Git).
3. Your preferences and last snapshot reload automatically on your next launch.

### Step B — Audit & Plan (`Audit` on the Left Rail)
- **Today in AQW:** See live EST Daily/Weekly reset countdowns, active Artix server boosts (with **4x Boost Stacker** alerts), and current seasonal reminders.
- **Overview & Farm Monitor:** Track real-time Gold/XP/Rep/Drop rates, Near-Cap alerts (`90M+` Gold or `>=95%` stack), Enhancement Level gaps, and owned meta classes.
- **Book of Lore & Gaps:** Claim missed Years Played milestones (free ACs, boost capes, `/join nostalgiaquest`, 15-Year IoDA), check IoDA Anti-Regret picks, and inspect your **Tri-State Endgame Dependency Tree** (`[✓]` / `[✗]` / `[?]`).
- **Builder & AI Strategy Assistant:** Compile any of the 26 built-in missions into an account-tailored `.gbot`, or copy your visible account context to any external AI and paste back a validated JSON plan.

### Step C — Gear Up & Enhance (`Loadout` on the Left Rail)
- Pick any **Boost Preset** (`All`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `XP / CP`, `Rep`, `Gold`) or **Role Preset** (`Farm`, `Solo`, `Support`) and click **Equip Loadout**—GrimForge safely moves unprotected unequipped AC gear to Bank if bag space is needed, unbanks your optimal boost stack, and equips it.
- Toggle **Auto-Match Map Race** to switch racial boost gear automatically when changing maps, or use **Sweep Unprotected AC** to clear bag space safely.
- Review the **Enhancement Advisor** (`Standard` → `Awe` → `Forge`) and click **Auto-Enhance** (runs only on verified shops while out of combat with sufficient Gold).
- Need to adjust Forge unlocks, Preferred Server, or Custom Bot Pack folder? Click **Account Settings** in the top summary bar (or open **`Options` → `GrimForge`**).

### Step D — Run Smart Bots & Coordinate Ultras (`Bot`, `Party`, & `Tools`)
- **Smart Bot Library (`Bot`):** Browse indexed `.gbot` scripts from `bots/` or your custom pack folder, use **Crash Recovery** to reload your last bot safely, or enable **Story Resume** to skip completed segments. Every `.gbot` passes through GrimForge's strict validator & Options Guard before running.
- **Ultra War Room & Multi-Tab Synergy (`Party`):** Check 4-player Ultra comps, verify consumable & Scroll of Enrage stock (with 1-click unbank), inspect taunt charts, copy formatted LFG callouts, patch any community `.gbot` to your owned classes, or push **Maid Remake** configs directly to open follower tabs.
- **Precision Fast Travel & Protocol Recorder (`Tools` & `Packets`):** Jump directly to curated `Map + Cell + Pad` farm spots (public or private `-9999`), use Loaders/Grabbers, or record verified shop/quest IDs cleanly.

---

## 3. Recommended Settings (`Options` on the Left Rail)

| Setting | What It Does | Recommended |
| :--- | :--- | :---: |
| **Infinite Attack Range** | Hits monsters anywhere in the current room without walking across the screen. | **ON** |
| **Skip Cutscenes** | Skips repetitive story cutscenes during quest loops (automatically guarded on Story bots). | **ON** |
| **Auto Relogin (Disconnect-Only)** | Reconnects through tiered fallback servers only on genuine disconnect (never interrupts manual stop). | **ON** |
| **Lag Killer** | Hides map artwork to reduce CPU/GPU usage during long AFK or multi-tab sessions. | **ON** (AFK) |
| **Provoke Monsters** | Aggros all monsters in the room automatically (great for AoE farmers, risky on fragile classes). | **Situational** |
