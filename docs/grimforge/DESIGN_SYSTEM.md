# GrimForge Design System & UI Guidelines

Canonical UI, branding, typography, and copy guidelines for the native Rust/`egui` GrimForge desktop shell (`grimforge_ui/`).

---

## 1. Visual Language (Authentic AQW Chrome)

- **Obsidian / Charcoal Surface Palette (Zero Blue-Slate Tint):**
  - Chrome layers: `#333333`, `#262626`, `#1C1C1C`, `#151515`, `#0D0D0D`, `#000000`.
- **Metallic AQW Gold Accents & Frames:**
  - Highlight-to-bronze scale: `#FFF2A6`, `#FCDB5D`, `#DBA730`, `#C8962E`, `#9F6915`, `#5D3218`.
  - Used for panel frames, section headers, active dividers, and emblem/wordmark gradients.
- **Interactive Controls:**
  - **Primary Buttons (Glossy Crimson):** `#B81A14` → `#8A0000` → `#D41818` → `#EF463E`, gold border (`#C8962E`), high-contrast white text with dark outline.
  - **Secondary Buttons:** Obsidian fill with metallic gold border.
  - **Inactive / `OFF` Buttons:** Gunmetal steel fill.
  - **Checkboxes:** Square ruby-gold style.
  - **Active Tabs:** Bronze-gold gradient (`#634020` → `#34200E`).
  - **Scrollbars:** Ruby-gold (`#CE0000` thumb with gold rim).

---

## 2. Layout & Navigation (Split Left Rail, Zero Modals)

- **Zero Modals & Zero Tier Badges:** Keep workflows inline inside the slide-over dock. Never add `PRO`/`CORE` labels or tier badges anywhere in the UI.
- **Row 1 — Multi-Account Tab Bar (`28px`):** Compact account tabs with `+` button for multi-tab play.
- **Row 2 — AQW Command Bar (`38px`):** Emblem + metallic gold wordmark, GrimForge quick actions (`Sync`, `Enhance`, `Loadout`), live character status + ping, `Start Bot`/`Botting`, `Auto Attack`, `Maid` toggle, `Cell`/`Pad` quick-jump + refresh, and `Bank`.
- **Main Split:**
  - `64px` **Left Rail** (`LEFT_RAIL_WIDTH`) beside an auto-closing collapsible slide-over dock (`455px` default; `760px` wide on `Bot`, `Packets`, `Tools`, `Maid`, `Options`), leaving the AQW Flash viewport unobstructed on the right.
- **8 Split 1-Click Left Rail Panels** (separated into two groups by a single subtle thin gold divider):
  1. `Audit` — Account telemetry, Enhancement Level audit, Tier 0 Book of Lore checks, progression gaps & milestones (direct `Build .gbot` action), plus inline Account-Tailored `.gbot` Generator (`Steps` / `.gbot JSON` preview, `EnhLvl` warning, `Save .gbot`, 1-click `Load into Bot`).
  2. `Loadout` — Target Goal & Role Preset (`Farm`, `Solo`, `Support`), AC-only safe Auto-Bank, Auto-Match Map Race, Inventory & Bank Boost Stack Solver, Enhancement Advisor (`Standard` / `Awe` / `Forge`), and 1-click `Auto-Enhance All 4 Slots`.
  3. `Party` — Universal `.gbot` Patcher & Multi-Account Synergy / Maid coordinator.
  4. *(thin gold divider)* `Bot` — Dedicated Bot Manager (`.gbot` loader/saver, runner controls, `Commands` / `Skills` / `Quests` / `Drops` / `Items` explorer, Command Builder).
  5. `Packets` — Packet Suite (Sniffer with click-to-copy, Spammer & Raw Sender, Tamperer & Interceptor).
  6. `Tools` — Loaders & Grabbers (`Shop`, `Quest`, `SWF`, `Grab Map`, `Grab Quests`, `Grab Inventory & Bank`), Fast Travel, Lua Plugins, Hotkeys, Cosmetics, Logs.
  7. `Maid` — Maid Remake controller, safety rules, Smart Combat & Aura triggers.
  8. `Options` — Searchable gameplay toggles, Walk Speed & Stage FPS sliders, Low Resource Mode, GrimForge account preferences, and advanced options.

---

## 3. Language & Copy Standards

- **Default Language:** English (`en-US`), with live switching to Indonesian (`id-ID`) integrated with the desktop locale system (`app/src/gui/locale.rs` and `grimforge_ui/src/i18n.rs`).
- **No Arbitrary Abbreviations:** Always use clear full labels (`Packets`, `Options`, `Commands`, `Loadout`, `Disconnect`, `Effects & Animations`, `All Damage`, `Years`, `Inventory`, `Reputation`). Only standard AQW/technical abbreviations are allowed (`Lv`, `HP`, `MP`, `XP`, `AC`, `FPS`, `ID`, `.gbot`, `SWF`, `ms`).
- **Tone:** Direct, human-readable prose with zero filler or AI clichés in both English and Indonesian.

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
