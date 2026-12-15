# Vision — GrimForge

## Problem Statement
Playing *AdventureQuest Worlds* (AQW) efficiently across one or multiple accounts—especially after a multi-year break—creates severe cognitive overhead:
- Thousands of items sit scattered across Inventory, Bank, House, Badges, Book of Lore, and Reputations.
- Modern AQW progression depends on interlocking systems: **Book of Lore Years Played rewards**, **Standard / Awe / Forge Enhancements**, **multiplicative Boost Gear stacking**, **Support & Endgame Classes**, **Ultra Bosses**, and **rotating seasonal events**.
- Public `.gbot` scripts assume specific endgame classes and servers, ignore what a given account owns in its Bank, and break when run on mid-level or differently geared accounts.
- New Grimlite Ri users struggle with fragmented workflows (loading multiple plugins, understanding bot flags, and manually managing banks and enhancements).

## Vision
Build **GrimForge** (`github.com/dannypratama/grimforge`): a **standalone, deterministic, open-source progression intelligence and automation engine** for AQW on Grimlite Ri—requiring **zero AI agents or API keys** for end users, while remaining AI-agent ready for contributors.

### Two-Stage Evolution
1. **Stage 1 — Companion Engine & All-in-One Plugin (`dannypratama/grimforge`, MIT):**
   - Pure TypeScript core (`src/`) + language-agnostic verified AQW knowledge catalogs (`data/*.json`) + a single all-in-one Grimlite Ri Lua plugin (`plugins/grimforge.lua`).
   - Users load **one plugin** in Grimlite Ri and click **Sync Account**, **Auto-Enhance**, or **Smart Loadout** without touching a terminal.
   - CLI (`grimforge`) powers headless sync, auditing, `.gbot` patching/compilation, and multi-account synergy.
2. **Stage 2 / Phase 4 — Branded Desktop Client (`dannypratama/grimforge-client`, GPL-3.0) — *Implemented & Hardened*:**
   - A dedicated downstream fork of [Grimlite Ri](https://github.com/Froztt13/Grimlite-Ri) (`GPL-3.0-or-later`, with full upstream attribution and root `LICENSE`) that embeds `grimforge_core` and `grimforge_ui` natively as a 64px Left Rail + slide-over dock—eliminating manual plugin loading and Node.js installation entirely.
   - Keeps upstream `ruffle/`, `host/`, `bot/`, and `frontend/` untouched for clean upstream merges.

## Core Pillars
| Pillar | Responsibility |
| :--- | :--- |
| **1. Telemetry & Snapshots** | 1-click capture of `objData`, `factions`, `items`, `bankinfo.items`, `houseitems`, plus optional CharPage badges and dated progress snapshots. |
| **2. Progression Auditor & Account-Aware Secrets** | Audits Book of Lore rewards, `EnhLvl` gaps across all 4 enhanceable slots, Forge/Rep/Class gaps, IoDA anti-regret checks, and high-ROI community shortcuts filtered to the account's actual ownership. |
| **3. Enhancement Advisor & Auto-Enhancer** | Selects the strongest unlocked enhancement recipe per Class/Role (Standard → Awe → Forge) with explicit 1-click in-game application. |
| **4. Smart Loadout Solver & `grimforge.lua`** | Computes optimal boost stacks across Inv + Bank with strict `EnhLvl` safety, protected AC-only auto-bank, optional Role Presets, and Auto-Match Map Race. |
| **5. Universal `.gbot` Compiler & Patcher** | Adapts any upstream or community `.gbot` to an account's real classes, gear, and server, or compiles declarative mission specs into validated `.gbot` files. |
| **6. Multi-Account Synergy & Beginner Guides** | Coordinates N accounts (Multi-Tab / Maid Remake) and ships plain-language guides so newcomers understand Grimlite Ri, Enhancements, IoDA, and AQW shortcuts quickly. |

## Explicit Non-Goals (Stages 1–3)
- Forking or distributing a custom Rust/Ruffle executable before the GrimForge engine, catalogs, and UX stabilize (deferred cleanly to Phase 4 in `dannypratama/grimforge-client`).
- Committing real account credentials, private keys, usernames, or raw dumps to Git.
- Copying unlicensed third-party bot script codebases; all game facts are independently verified and cleanly authored.
