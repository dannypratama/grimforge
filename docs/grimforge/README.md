# GrimForge Documentation Hub

Welcome to the GrimForge documentation index (`dannypratama/grimforge-client`). Every document here stays strictly isolated from upstream `Froztt13/Grimlite-Ri` docs (`docs/ARCHITECTURE.md`, `docs/PLUGINS.md`).

---

## Start Here

- **[Beginner Quickstart (`GrimForge.exe`)](guides/grimlite-quickstart.md)** — Launch, sync, audit, equip optimal boost stacks, run Smart Bot Library scripts, and coordinate Ultra rooms in under 5 minutes.
- **[Architecture Blueprint](architecture.md)** — Complete native Rust workspace map (`grimforge_core`, `grimforge_ui`, `data/`, thin `app/` & `egui_ui/` seams) and verification gates.
- **[Design System & UI Guidelines](DESIGN_SYSTEM.md)** — Authentic AQW obsidian/gold/crimson palette, unified `480px` Compact / `760px` Wide per-panel dock system, zero-overflow button rules, and `en-US` / `id-ID` copy standards.
- **[Domain Glossary](glossary.md)** — Canonical AQW and GrimForge terminology.
- **[Landing Page Context Brief](LANDING_PAGE_BRIEF.md)** — Complete brand identity, AQW palette tokens, v0.10 feature inventory, and starter prompt for building the official GrimForge website.

---

## Roadmaps & Release Blueprints

| Document | Scope | Status |
| :--- | :--- | :---: |
| [V07_BLUEPRINT.md](V07_BLUEPRINT.md) | Native AQW Left Rail Companion, Account Audit, Boost Stack Solver, Verified Auto-Enhance, `.gbot` Compiler/Patcher, Multi-Tab Synergy | Completed |
| [V08_BLUEPRINT.md](V08_BLUEPRINT.md) | 2026 Meta Core, Live Server Boosts & 4x Stacker, Protocol Recorder, Precision Fast Travel, Live Farm Monitor & Near-Cap Alerts, Tri-State Dependency Tree, Ultra War Room, Actionable Dailies & Zen Mode | Completed |
| [V09_BLUEPRINT.md](V09_BLUEPRINT.md) | Account-Aware Smart Bot Library, Strict `.gbot` Validator/Normalizer, Load Gate, Options Guard, Disconnect-Only Tiered Auto-Relogin, Story Resume & Auto Re-Audit | Completed |
| [V10_BLUEPRINT.md](V10_BLUEPRINT.md) | Hard-Farm Material Calculator & Collection Filter (`OSS-03`/`04`/`05`), GitHub Release Notifier + SHA-256 (`OSS-16`), Quest & Shop ID Lookup (`OSS-19`), User-Friendly Packet Presets (`OSS-20`) | Completed |
| [ANDROID_BLUEPRINT.md](ANDROID_BLUEPRINT.md) | Full Native GrimForge Android (`com.grimforge.client`, arm64-v8a), Collapsible Mobile Rail, Touch Dock, SAF Bot Packs, Guarded Host & Cloud APK CI | Completed |
| [master-plan.md](master-plan.md) & [vision.md](vision.md) | Long-term product direction and platform roadmap | Reference |

---

## Player Guides & Mechanics Reference

- **[Enhancement Handbook](guides/enhancement-handbook.md)** — Standard, Awe, and 19 Forge enhancement proc breakdowns and progression order.
- **[Hidden Secrets & High-ROI Unlocks](guides/hidden-secrets.md)** — Veteran milestones, AC-saving shortcuts, and missed farmable upgrades.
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
