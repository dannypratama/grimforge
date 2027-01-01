# GrimForge Documentation Hub

Welcome to the GrimForge documentation index (`dannypratama/grimforge`). Every document here stays strictly isolated from upstream `Froztt13/Grimlite-Ri` docs (`docs/ARCHITECTURE.md`, `docs/PLUGINS.md`).

---

## Start Here

- **[Beginner Quickstart (`GrimForge.exe`)](guides/grimlite-quickstart.md)** — Launch, sync, audit, equip optimal boost stacks, run Smart Bot Library scripts, and coordinate Ultra rooms in under 5 minutes.
- **[Architecture Blueprint](architecture.md)** — Complete native Rust workspace map (`grimforge_core`, `grimforge_ui`, `data/`, thin `app/` & `egui_ui/` seams) and verification gates.
- **[Design System & UI Guidelines](DESIGN_SYSTEM.md)** — Authentic AQW obsidian/gold/crimson palette, unified `480px` Compact / `760px` Wide per-panel dock system, zero-overflow button rules, and `en-US` / `id-ID` copy standards.
- **[Domain Glossary](glossary.md)** — Canonical AQW and GrimForge terminology.
- **[Versioning & Release Guide](RELEASE_GUIDE.md)** — Semantic Versioning rules, clean `v1.0.0` launch checklist, Android `versionCode` & keystore signing, and GPL-3.0 release compliance.
- **[Landing Page Context Brief](LANDING_PAGE_BRIEF.md)** — Complete brand identity, AQW palette tokens, v1.0.0 feature inventory, and starter prompt for building the official GrimForge website.

---

## Roadmaps & Release Blueprints

| Document | Scope | Status |
| :--- | :--- | :---: |
| [archive/V07_BLUEPRINT.md](archive/V07_BLUEPRINT.md) | Native AQW Left Rail Companion, Account Audit, Boost Stack Solver, Verified Auto-Enhance, `.gbot` Compiler/Patcher, Multi-Tab Synergy | Archived |
| [archive/V08_BLUEPRINT.md](archive/V08_BLUEPRINT.md) | 2026 Meta Core, Live Server Boosts & 4x Stacker, Protocol Recorder, Precision Fast Travel, Live Farm Monitor & Near-Cap Alerts, Tri-State Dependency Tree, Ultra War Room, Actionable Dailies & Zen Mode | Archived |
| [archive/V09_BLUEPRINT.md](archive/V09_BLUEPRINT.md) | Account-Aware Smart Bot Library, Strict `.gbot` Validator/Normalizer, Load Gate, Options Guard, Disconnect-Only Tiered Auto-Relogin, Story Resume & Auto Re-Audit | Archived |
| [archive/V10_BLUEPRINT.md](archive/V10_BLUEPRINT.md) | Hard-Farm Material Calculator & Collection Filter (`OSS-03`/`04`/`05`), GitHub Release Notifier + SHA-256 (`OSS-16`), Quest & Shop ID Lookup (`OSS-19`), User-Friendly Packet Presets (`OSS-20`) | Archived |
| [archive/V11_BLUEPRINT.md](archive/V11_BLUEPRINT.md) | AQW Hub & AQWG Knowledge Expansion (32 Hard-Farms, 47 Factions, Nation Reagent Matrix, Membership-Active Secrets), Acronym Alias Search (`data/acronyms.json`), Multi-Comp Ultra War Room, Android/Desktop UI Stability & 14-Chapter Categorized Codex | Archived |
| [archive/V12_BLUEPRINT.md](archive/V12_BLUEPRINT.md) | Comprehensive QA & UX Overhaul: Desktop Maximize Fix, Instant Lag Killer & Unified Gameplay/Render, Server Sniper, Android Performance & External Browser Support, Dynamic Login Title Patcher, Full 5-Slot Loadout Stacking, 2025/2026 Forge BiS Meta + Auto-Detect, 1-Click Enhance All, Multi-Stage Builder & AI v2, Categorized Tool Launcher & Compact/Wide Polish | Archived |
| [archive/V13_BLUEPRINT.md](archive/V13_BLUEPRINT.md) | GrimForge-Pack Optimizer & 1-Click In-App Pack Manager (Windows & Android, SHA-256 verified) + Book of Lore & Account Value Overhaul (Badge Vault, Wheel of Doom WIoDA Tracker, Bonus Package Advisor, Free 1,500 AC/yr, Valencia Codes, Membership/AC Milestones) | Archived |
| [ANDROID_BLUEPRINT.md](ANDROID_BLUEPRINT.md) | Full Native GrimForge Android (`com.grimforge.client`, arm64-v8a), Collapsible Mobile Rail, Touch Dock, SAF Bot Packs, Guarded Host & Cloud APK CI | Completed |
| [master-plan.md](master-plan.md) & [vision.md](vision.md) | Long-term product direction and platform roadmap | Reference |

> **Parallel-Chat Collision Guard:** Check [RELEASE_GUIDE.md](RELEASE_GUIDE.md) or any active blueprint before modifying overlapping `data/`, `grimforge_core/`, or `grimforge_ui/` files in another chat session.

---

## Player Guides & Mechanics Reference

- **[Enhancement Handbook](guides/enhancement-handbook.md)** — Standard, Awe, and 19 Forge enhancement proc breakdowns (incl. reworked Ravenous & Hearty) and progression order.
- **[Chronomancer, Combat Models & Ultra Guide](guides/chrono-and-combat-guide.md)** — HeroMart Chronomancer comparison, TCM hourglass modes, 8 class stat models, DoT rules, consumables, and multi-comp Ultra strategies.
- **[Nation Reagent Matrix & 47-Faction Guide](guides/nation-and-reputation-guide.md)** — F2P vs Pet Nulgath reagent caps/routes and full 47-faction priority roadmap.
- **[Hidden Secrets & High-ROI Unlocks](guides/hidden-secrets.md)** — Veteran milestones, Membership-active checklist, Bonus Packages, free 1,500 ACs/year, and Wheel of Doom math.
- **[IoDA Anti-Regret Guide](guides/ioda-guide.md)** — High-ROI Item of Donated Awesomeness picks and unlock traps to avoid.
- **[Seasonal Events Reference](events.md)** — AQW monthly seasonal calendar and limited-time farmable items.

---

## Technical Research & Architecture Decision Records (ADRs)

- **[AQW Mechanics Research](research/aqw-mechanics.md)** — Boost stacking math, `%xt%` packet structures, and enhancement rules.
- **[Grimlite Ri Internal API](research/grimlite-ri-api.md)** — `grimlite_bot` engine hooks and Ruffle Flash bridge reference.
- **[OSS Ecosystem Research](research/oss-ecosystem-research.md)** — Audited AQW open-source feature research (`OSS-01` through `OSS-26`).
- **Architecture Decision Records (`adr/`):**
  - [0001 — Hybrid Manifest & Thin Lua Executor](adr/0001-hybrid-manifest-and-thin-lua-executor.md)
  - [0002 — Two-Repo Port-Ready Architecture](adr/0002-two-repo-port-ready-architecture.md)
  - [0003 — Public-Safe Account Isolation](adr/0003-public-safe-account-isolation.md)
  - [0004 — Data-Driven Clean-Room Catalog](adr/0004-data-driven-clean-room-catalog.md)
