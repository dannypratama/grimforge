# GrimForge Beginner Quickstart (`GrimForge.exe`)

New to **GrimForge** or returning to *AdventureQuest Worlds* after years away? This guide walks you from first launch to running synced loadouts, verified enhancements, and account-tailored bots in under 5 minutes—with **zero terminal commands** and **zero manual plugin setup**.

---

## 1. Launching & Logging In

1. Extract your Windows x64 release archive (`grimforge-*-windows-x64.zip`) and run **`GrimForge.exe`**.
2. Log in to your AQW account as usual (or open **Accounts** in the top bar to save login profiles for one-click sign-in).
3. Want to run multiple accounts together? Click **`+`** in the top tab bar to open additional tabs side-by-side.

---

## 2. Everyday 3-Step GrimForge Workflow

### Step A — Click `Sync` (Top Command Bar)
1. Once your character is standing in a map (e.g., `/join battleon`), click **`Sync`** in the top AQW command bar.
2. GrimForge captures your character data, Inventory, Bank, House items, Factions, and cached CharPage badges locally into `accounts/` (never uploaded or committed to Git).
3. Your preferences and last snapshot persist automatically between restarts.

### Step B — Audit & Gear Up (`Audit` & `Loadout` on the Left Rail)
- Open **`Audit`** (first icon on the 64px Left Rail):
  - Check **Tier 0 Book of Lore** unclaimed Years Played milestones (free ACs, boost capes, `/join nostalgiaquest`, 15-Year IoDA).
  - Review **Enhancement Gaps**, **Owned Meta Classes**, **IoDA Anti-Regret Picks**, and **Account-Aware Secrets**.
- Open **`Loadout`** (second icon on the Left Rail):
  - Pick any **Boost Preset** (`All`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `XP / CP`, `Rep`, `Gold`) or **Role Preset** (`Farm`, `Solo`, `Support`) and click **Equip Loadout**—GrimForge safely moves unprotected unequipped AC gear to Bank if bag space is needed, pulls the optimal boost stack, and equips it.
  - Toggle **Auto-Match Map Race** to switch racial boost gear automatically when changing maps.
  - Review the **Enhancement Advisor** and use **Auto-Enhance** (only runs on verified shops while out of combat with sufficient Gold).

### Step C — Run an Account-Tailored `.gbot` (`Audit`, `Party`, & `Bot`)
- **Built-In Missions (`Audit` → `.gbot` Generator):**
  1. Pick a mission card (e.g., `shadowbattleon-exp`) and click **Build `.gbot`**.
  2. Inspect the generated steps/JSON preview, then click **Load into Bot** (1-click) or **Save `.gbot`**.
  3. Click **Start Bot** in the top bar.
- **Community / Upstream `.gbot` Files (`Party` → Universal `.gbot` Patcher):**
  1. Load any existing `.gbot` from `bots/` or your PC.
  2. GrimForge injects your account's optimal Pre-Flight gear & owned class skills automatically.
  3. Click **Load into Bot** and **Start Bot**.
- **Multi-Tab Party Play (`Party` + `Maid`):**
  - Open 2+ tabs, click **Sync** on each tab, open **`Party`** to generate a complementary Ultra/Party plan, and push **Maid Remake** configs directly to follower tabs.

---

## 3. Useful Gameplay & Bot Settings (`Options` on the Left Rail)

| Setting | What It Does | Recommended |
| :--- | :--- | :---: |
| **Infinite Attack Range** | Hits monsters anywhere in the current room without walking across the screen. | **ON** |
| **Skip Cutscenes** | Skips repetitive story cutscenes during quest loops. | **ON** |
| **Auto Relogin** | Automatically reconnects and resumes your bot if AQW disconnects you. | **ON** |
| **Lag Killer** | Hides map artwork to reduce CPU/GPU usage during long AFK or multi-tab sessions. | **ON** (AFK) |
| **Enable Pickup (Drops)** | Automatically accepts drops listed in the active bot's whitelist. | **ON** |
| **Provoke Monsters** | Aggros all monsters in the room automatically (great for AoE farmers, risky on fragile classes). | **Situational** |
