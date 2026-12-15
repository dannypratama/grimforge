# Vision — GrimForge

## Problem Statement
Playing *AdventureQuest Worlds* (AQW) efficiently across one or multiple accounts—especially after a multi-year break—creates heavy cognitive overhead:
- Thousands of items sit scattered across Inventory, Bank, House, Badges, Book of Lore, and Reputations.
- Modern AQW progression depends on interlocking systems: **Book of Lore Years Played rewards**, **Standard / Awe / Forge Enhancements**, **multiplicative Boost Gear stacking**, **Support & Endgame Classes**, **Ultra Bosses**, and **rotating seasonal events**.
- Public `.gbot` scripts assume specific endgame classes and servers, ignore what a given account owns in its Bank, and break when run on mid-level or differently geared accounts.
- New Grimlite Ri users struggle with fragmented workflows (juggling plugins, bot flags, bank management, and enhancement upgrades).

## Vision
Build **GrimForge** (`github.com/dannypratama/grimforge-client`, `GPL-3.0-or-later`): a **native, deterministic, open-source AQW desktop client and progression companion** built on [Grimlite Ri](https://github.com/Froztt13/Grimlite-Ri)—requiring **zero AI agents, zero API keys, and zero external runtimes** for end users.

### Native Rust Architecture
- **Pure Rust Domain Engine (`grimforge_core`)** + **Curated Knowledge Catalogs (`data/*.json`)** + **Native AQW `egui` Shell & Async Bridge (`grimforge_ui`)**.
- Integrated directly into `GrimForge.exe` (Windows x64 Tier-1) as a **64px Left Rail + collapsible slide-over dock**, eliminating manual plugin loading and separate CLI tooling.
- Keeps upstream `ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, and `headless/` untouched for clean upstream merges from `Froztt13/Grimlite-Ri`.

## Core Pillars
| Pillar | Responsibility |
| :--- | :--- |
| **1. Telemetry & Snapshots** | 1-click live capture of `objData`, `factions`, `items`, `bankinfo.items`, `houseitems`, plus cached CharPage badges and atomic local snapshot persistence (`storage.rs`). |
| **2. Progression Auditor & Account-Aware Secrets** | Audits Book of Lore rewards, `EnhLvl` gaps across all 4 enhanceable slots, Forge/Rep/Class gaps, IoDA anti-regret checks, and dynamic account-aware recommendations filtered to actual ownership. |
| **3. Enhancement Advisor & Verified Auto-Enhancer** | Selects the strongest unlocked enhancement recipe per Class/Mode (Standard → Awe → Forge) with Forge protection and explicit 1-click in-game application on verified shops. |
| **4. Smart Loadout Solver & Prepare-and-Equip** | Computes optimal boost stacks across Inventory + Bank with enhancement readiness checks, protected AC-only auto-bank, Role Presets, and Auto-Match Map Race. |
| **5. Universal `.gbot` Compiler & Patcher** | Adapts any upstream or community `.gbot` to an account's real classes, gear, boosts, and server, or compiles declarative mission specs directly into the built-in Bot Manager. |
| **6. Multi-Tab Synergy & In-App Guidance** | Coordinates open account tabs into Ultra Boss party comps via Maid Remake and embeds clear bilingual (`en-US` / `id-ID`) AQW guidance inside the client. |

## Explicit Non-Goals
- Requiring LLM API keys, cloud accounts, or paid subscriptions to run GrimForge features.
- Committing real account credentials, private keys, usernames, or raw dumps to Git.
- Modifying upstream `ruffle/`, `host/`, `bot/`, or `frontend/` internals for GrimForge-specific features.
- Guessing unverified server protocol IDs (`ShopID`, `ProcID`, `EnhPatternID`) for automated enhancement packets.
