# Grimlite Ri + GrimForge Beginner Quickstart

New to **Grimlite Ri** or returning to *AdventureQuest Worlds* after years away? This guide explains every moving piece in plain English so you can go from zero to running optimized loadouts and bots in under 5 minutes.

---

## 1. The Two Automation Tools Inside Grimlite Ri

Grimlite Ri (`grimlite-ri.exe`) replaces the Artix Game Launcher and includes two distinct automation systems:

1. **Bot Manager (`.gbot` files) — AFK Autopilot**
   - A `.gbot` file is a step-by-step recipe: join a map → move to a room (`cell`) → accept quests → cast class skills → pick up drops → turn in quests → repeat automatically.
   - **How to run one:** Open the **Bot** tab → **Load** a `.gbot` from `accounts/<username>/bots/` → click **Start**.
2. **Plugin Manager (`.lua` files) — Smart Control Panel**
   - A `.lua` plugin adds a clickable side panel inside Grimlite Ri (`Plugins → Plugin Manager → Browse & Load...`).
   - GrimForge ships **one all-in-one plugin**: `plugins/grimforge.lua`.

*(Extra Grimlite Ri features for multi-account play: **Multi-Tab** runs 2+ accounts side-by-side in one window, and **Maid Remake** lets an alt account follow, heal, and sync combat with your main account.)*

---

## 2. Everyday 3-Step GrimForge Workflow (Zero Terminal Flash)

### Step A — Start the Silent Background Watcher (Optional, Recommended)
Open a terminal in your `grimforge/` folder once per session:
```bash
npm run grimforge -- watch
```
Now GrimForge silently watches `accounts/*/raw/` in the background. *(If you skip this, you can still click **Dump + Run CLI Sync** inside the plugin, which briefly opens a console window for ~1 second.)*

### Step B — Capture & Sync in Grimlite Ri
1. Launch `runtime/grimlite-ri/grimlite-ri.exe` and log in.
2. Open **Plugins → Plugin Manager → Browse & Load...** and select `plugins/grimforge.lua`.
3. Click **`Dump Profile (Silent)`**.
   - GrimForge auto-loads your Bank, saves your telemetry locally to `accounts/<username>/raw/`, and `grimforge watch` updates `audit.md` + `loadouts.lua` within ~1 second.
   - `plugins/grimforge.lua` automatically hot-reloads the fresh `loadouts.lua` manifest.

### Step C — Equip Optimal Gear or Run a Tailored Bot
- **Manual / Bossing / Map-Hopping:**
  - Click any **Smart Loadout** preset button (`All`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `XP / CP`, `Rep`, `Gold`) to pull the best safe gear from your Bank and equip it automatically.
  - Or enable **`Auto-Match Map Monster Race`** so GrimForge switches your boost gear whenever you `/join` a new map.
  - Use **Role Presets** (`Farm`, `Solo`, `Support`) when you want to switch both your Class and boost gear in one click.
- **AFK Grinding / Quests:**
  - Generate an account-adapted `.gbot`:
    ```bash
    # List built-in declarative missions
    npm run grimforge -- bot list

    # Compile a built-in mission for your account
    npm run grimforge -- bot compile <username> shadowbattleon-exp

    # Or adapt ANY upstream or community .gbot to your account's classes, gear, and server
    npm run grimforge -- bot patch <username> "runtime/grimlite-ri/bots/LOO/1 Heart of Servitude.gbot" --role solo
    ```
  - In Grimlite Ri, **Load** the resulting file from `accounts/<username>/bots/` and click **Start**.

---

## 3. Useful Grimlite Ri Bot Settings Explained

| Setting | What It Does | Recommended |
| :--- | :--- | :---: |
| **Infinite Attack Range** | Lets your character hit monsters anywhere in the current room without walking across the screen. | **ON** |
| **Skip Cutscenes** | Skips repetitive story cutscenes during quest loops. | **ON** |
| **Auto Relogin** | Automatically reconnects and resumes the bot if AQW disconnects you. | **ON** |
| **Lag Killer** | Hides map artwork to reduce CPU/GPU usage during long AFK sessions. | **ON** (AFK) |
| **Enable Pickup (Drops)** | Automatically accepts drops listed in the bot's `Drops` whitelist. | **ON** |
| **Provoke Monsters** | Aggros all monsters in the room to attack you automatically (great for AoE farmers, risky on fragile classes). | **Situational** |
