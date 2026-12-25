# GrimForge Design System & UI Guidelines

Canonical UI, branding, responsive layout, typography, and copy guidelines for the native Rust/`egui` GrimForge desktop shell (`grimforge_ui/`).

---

## 1. Visual Language (Authentic AQW Chrome)

- **Obsidian / Charcoal Surface Palette (Zero Blue-Slate Tint):**
  - Chrome layers: `#333333`, `#262626`, `#1C1C1C`, `#151515`, `#0D0D0D`, `#000000`.
- **Metallic AQW Gold Accents & Frames:**
  - Highlight-to-bronze scale: `#FFF2A6`, `#FCDB5D`, `#DBA730`, `#C8962E`, `#9F6915`, `#5D3218`.
  - Used for panel frames, section headers, active dividers, and emblem/wordmark gradients.
- **Interactive Controls (`grimforge_ui/src/theme.rs`):**
  - **Primary Buttons (Glossy Crimson):** `#B81A14` → `#8A0000` → `#D41818` → `#EF463E`, gold border (`#C8962E`), high-contrast white text with dark outline.
  - **Secondary Buttons:** Obsidian fill with metallic gold border.
  - **Inactive / `OFF` Buttons:** Gunmetal steel fill.
  - **Zero-Overflow Guarantee:** Prefer auto-sized `aqw_primary_btn`, `aqw_secondary_btn`, and `aqw_steel_btn` (which measure pixel width via `measure_button_width`). Every button clips text strictly inside its padded rect with `...` ellipsis + hover tooltip if constrained, and renders dimmed visuals with default cursor when disabled (`!ui.is_enabled()`).
  - **Shared Badges (`aqw_pill`):** Single unified badge primitive across all panels.
  - **Pixel-Measured `kv_row`:** Measures actual label + value pixel width against `ui.available_width()`, staying crisp single-line when space allows and stacking cleanly when narrow.
  - **Checkboxes (`aqw_checkbox`):** Square ruby-gold style with wrapping labels.
  - **Active Tabs:** Bronze-gold gradient (`#634020` → `#34200E`).
  - **Scrollbars:** Ruby-gold (`#CE0000` thumb with gold rim).

---

## 2. Layout & Navigation (Unified Compact / Wide Slide-Over Dock)

- **Zero Modals & Zero Tier Badges:** Keep workflows inline inside the slide-over dock (only the `About` credits dialog and `Codex` quickstart drawer float above the stage). Never add `PRO`/`CORE` labels or tier badges anywhere in the UI.
- **Row 1 — Multi-Account Tab Bar (`28px`):** Compact account tabs with `+` button for multi-tab play.
- **Row 2 — AQW Command Bar (`38px`):** Emblem + metallic gold wordmark, GrimForge quick actions (`Sync`, `Enhance`, `Loadout`), live character status + ping, `Start Bot`/`Botting`, `Auto Attack`, `Maid` toggle, `Cell`/`Pad` quick-jump + refresh, `Bank`, and `Accounts`. Gracefully wraps on narrower windows (`< 920px`).
- **Main Split:**
  - `64px` **Left Rail** (`RAIL_WIDTH`) beside a collapsible slide-over dock, leaving the AQW Flash viewport unobstructed on the right.
  - **Zen Mode (`Ctrl+F12`):** Hides the Left Rail (`0px` occupied width) and restores the previous dock state on exit.
- **Unified Per-Panel Compact (`480px`) & Wide (`760px`) Modes:**
  - **All 8 Left Rail panels** expose the exact same consistent header toolbar (`Sync`, `Wide`/`Compact`, `Pin`, `Close`) with per-panel width memory (`panel_wide_modes: [bool; 8]`).
  - **Smart Defaults:** `Bot` and `Packets` default to **Wide (`760px`)**; `Audit`, `Loadout`, `Party`, `Tools`, `Maid`, and `Options` default to **Compact (`480px`)**. Switching panels never overwrites the user's chosen mode on another panel.
  - **Responsive 2-Column Wide Grids (`responsive_two_columns`):** In Wide mode (`>= 600px` body width), `Audit`, `Loadout`, `Party`, and `Options` automatically transition into balanced 2-column layouts; in Compact mode they stack cleanly into 1 column.
  - **Strict Footer Allocation & Compact Inline Hosting:** The dock reserves a dedicated `24px` bottom footer (`footer_h`) outside the clipped body rect so inline-hosted tools (`Bot`, `Packets`, `Tools`, `Maid`, `Options -> Advanced`) can never overlap the footer. In Compact mode, `Bot Manager` switches to an `Explorer | Builder` toggle view and wider tools wrap in horizontal scroll areas rather than clipping.
- **8 Split 1-Click Left Rail Panels** (separated into two groups by a single subtle thin gold divider):
  1. `Audit` — Today in AQW (EST reset countdown, active server boosts + 4x stacker, seasonal reminders), Live Farm Monitor, Account Overview, Book of Lore & IoDA Advisor, Tri-State Prerequisite Tree & Missing Meta Gaps, and `.gbot` Mission Builder + AI Strategy Assistant.
  2. `Loadout` — Compact Account Settings summary bar (1-click jump to `Options -> GrimForge`), Target Goal & Role Presets (`Farm`, `Solo`, `Support`), AC-only safe Auto-Bank & Sweep, Auto-Match Map Race, Boost Stack Solver, Enhancement Advisor (`Standard` / `Awe` / `Forge`), and 1-click `Auto-Enhance All 4 Slots`.
  3. `Party` — Ultra War Room (4-player comp, consumable stock check, attack/taunt chart, 1-click Copy LFG), Universal `.gbot` Patcher, and Multi-Account Synergy / Maid coordinator.
  4. *(thin gold divider)* `Bot` — Smart Bot Library (depth-4 indexed packs, Quick-Load, Crash Recovery, Story Resume) + inline Bot Manager.
  5. `Packets` — Protocol Recorder + Packet Suite (Sniffer, Spammer & Raw Sender, Tamperer & Interceptor).
  6. `Tools` — Precision Fast Travel (`Map + Cell + Pad + Private`), Loaders & Grabbers (`Shop`, `Quest`, `SWF`, `Grab Map`, `Grab Quests`, `Grab Inventory & Bank`), Lua Plugins, Hotkeys, Cosmetics, Logs.
  7. `Maid` — Maid Remake controller, safety rules, Smart Combat & Aura triggers.
  8. `Options` — Searchable Gameplay toggles, Walk Speed & Stage FPS sliders, Low Resource Mode, single-source-of-truth **GrimForge Account Preferences** (preferred server, CharPage/Calendar toggles, 19-Forge unlock checklist with proc tooltips, custom bot pack path), and Advanced options.

---

## 3. Language & Copy Standards

- **Default Language:** English (`en-US`), with live switching to fluent, natural Bahasa Indonesia (`id-ID`) integrated with the desktop locale system (`app/src/gui/locale.rs` and `grimforge_ui/src/i18n.rs`).
- **Complete Localization:** Every user-facing label, rail button, dock header control, panel sub-tab, tooltip, toast, and Codex action button resolves through `i18n::Strings`.
- **Natural Indonesian Gaming UX Copy:** Keep standard AQW proper nouns & game terms (`Farm`, `Solo`, `Support`, `Ultra`, `Boost`, `Loadout`, `Forge`, `Awe`, `Bank`, `Inventory`, `Relogin`, `Smart Combat`, `.gbot`, `Book of Lore`, `IoDA`) consistent, avoid informal slang (`Kentang`) or awkward word-for-word calques (`Penasihiat`, `Lompat Cepat`, `Peta Jalan`), and never use em-dashes in UI labels (enforced by automated unit tests in `grimforge_ui/src/i18n.rs`).
- **No Arbitrary Abbreviations:** Always use clear full labels (`Packets`, `Options`, `Commands`, `Loadout`, `Disconnect`, `Effects & Animations`, `All Damage`, `Years`, `Inventory`, `Reputation`). Only standard AQW/technical abbreviations are allowed (`Lv`, `HP`, `MP`, `XP`, `AC`, `FPS`, `ID`, `.gbot`, `SWF`, `ms`).

---

## 4. Brand Assets, Typography & Attribution

- **Emblem:** `assets/brand/grimforge-emblem.png` (32-bit transparent ARGB) and embedded `assets/brand/grimforge-emblem-256.png` / `grimforge-emblem-64.rgba` / `grimforge.ico`.
- **Wordmark:** `assets/brand/grimforge-wordmark.svg` and `assets/brand/grimforge-wordmark-gold.png` (metallic gold gradient `#FFF2A6` → `#FCDB5D` → `#DBA730` → `#9F6915` with `#261404` dark bronze outline; never plain white).
- **Fonts:**
  - Panel & dialog titles: `BlackChancery` (loaded from OS user/system font directories when installed, fallback `Palatino Linotype, Georgia, serif`; do not bundle third-party font files without license verification).
  - UI body, controls, and tabular numbers: clean proportional sans-serif (`Segoe UI` / `egui` proportional sans).
  - Packets, `.gbot`, logs, and JSON: `Consolas` / `egui` monospace.
- **Author & Upstream Attribution (About Dialog & Releases):**
  - Author: `Danny Pratama (@dannypratama / dansverine)`
  - Repository: `github.com/dannypratama/grimforge-client`
  - Upstream Attribution: `Froztt13/Grimlite-Ri`, `ruffle-aqw`, and `Ruffle` (`GPL-3.0-or-later`).
