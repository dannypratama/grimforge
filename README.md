<div align="center">

<img src="assets/brand/grimforge-emblem-256.png" alt="GrimForge Emblem" width="112" />

<br />

<img src="assets/brand/grimforge-wordmark-gold.png" alt="GrimForge" width="320" />

<p>
  <strong>Native Rust + Ruffle (<code>ruffle-aqw</code>) + <code>egui</code> AdventureQuest Worlds Client &amp; Offline Progression Companion</strong><br />
  Official support for <strong>Windows (x64)</strong> and <strong>Android (<code>arm64-v8a</code>)</strong> — no Adobe Flash Player, no AI API keys, no backend server.
</p>

<p>
  <strong>🇬🇧 English</strong> &nbsp;·&nbsp; <a href="README.id.md">🇮🇩 Bahasa Indonesia</a>
</p>

<p>
  <a href="https://github.com/dannypratama/grimforge/releases/latest">
    <img src="https://img.shields.io/github/v/release/dannypratama/grimforge?display_name=tag&style=for-the-badge&color=C99A3B&labelColor=14161D" alt="Latest Release" />
  </a>
  <a href="https://github.com/dannypratama/grimforge/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/dannypratama/grimforge/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=14161D" alt="CI Status" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--3.0-C99A3B?style=for-the-badge&labelColor=14161D" alt="License GPL-3.0" />
  </a>
  <img src="https://img.shields.io/badge/Platforms-Windows%20x64%20%7C%20Android%20arm64-2B5B84?style=for-the-badge&labelColor=14161D" alt="Platforms" />
</p>

<p>
  <a href="https://github.com/dannypratama/grimforge/releases/latest">Download Latest Release</a> &nbsp;·&nbsp;
  <a href="docs/grimforge/guides/grimlite-quickstart.md">Quickstart Guide</a> &nbsp;·&nbsp;
  <a href="docs/grimforge/README.md">Documentation</a> &nbsp;·&nbsp;
  <a href="SECURITY.md">Security &amp; Verification</a> &nbsp;·&nbsp;
  <a href="https://github.com/dannypratama/grimforge/issues">Report a Bug</a>
</p>

</div>

---

## What is GrimForge?

**GrimForge** is a downstream open-source fork of [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri) that pairs its native Rust / Ruffle (`ruffle-aqw`) multi-tab client and bot engine (`.gbot`, Maid Remake, Packet tools, Lua 5.4 plugins) with a built-in, AQW-styled **Left Rail Progression Companion**.

Everything runs **natively, offline, and deterministically**:
- **Zero Adobe Flash Player** — powered by `ruffle-aqw` and GPU-accelerated `wgpu` rendering.
- **Zero AI API Keys / Zero Cloud Tracking** — all account auditing, boost stacking, enhancement planning, and hard-farm calculations run locally from embedded AQW catalogs.
- **100% Local Account Data** — character snapshots and settings stay on your own device (`%APPDATA%/GrimForge` on Windows, app-private storage on Android) and are never uploaded anywhere.
- **Full Bilingual UI** — live `en-US` and `id-ID` switching across every panel and the built-in **GrimForge Codex** guide.

---

## Core Features

| Panel / Module | What It Does |
| :--- | :--- |
| **Account Audit & Daily Hub** | 1-click live sync (`Inventory`, `Bank`, `House`, `Factions`, `CharPage`) for Book of Lore Years Played milestones, `EnhLvl` gaps, Tri-State Endgame Dependency Trees, **32-target Hard-Farm Material Calculator** (Inv + Bank Wiki-normalized counting + collection filters), **47-Faction roadmap**, IoDA anti-regret picks, EST reset countdowns, and Artix 4x Boost Stacker. |
| **Smart Loadout & Auto-Bank** | Solves optimal multiplicative `max(dmgAll) × max(racial)` boost stacks across Inventory & Bank, protects favorite classes/pets/reagents/pinned items when sweeping AC gear, and auto-matches current map monster races. |
| **Enhancement Advisor** | Recommends Standard → Awe → 19 Forge enhancement recipes per class & combat role, and executes verified enhancement shops safely with live room, Gold, and non-combat guards. |
| **Smart Bot Library & Guards** | Indexes local/community `.gbot` packs (including Android SAF folders), compiles built-in missions or patches `.gbot` scripts for your owned classes, enforces a strict `.gbot` validator/normalizer load gate, Story Resume, Live Farm Monitor (90% CDF ETA & Near-Cap alerts), and disconnect-only tiered Auto-Relogin. |
| **Ultra War Room & Multi-Tab Party** | Multi-comp 4-player Ultra strategies, consumable & Scroll of Enrage stock tracker, taunt rotation charts, 1-click LFG callouts, and direct **Maid Remake** config pushes across open account tabs. |
| **Power Tools & Upstream Engine** | Acronym-aware Quest & Shop ID Lookup (`Live-Verified` vs `Advisory`), safe `%xt%` Packet Presets, Precision Fast Travel, Live Protocol Recorder, Packet Sniffer/Spammer/Tamperer, Lua 5.4 plugins, **Zen Mode (`Ctrl+F12`)**, and built-in **GrimForge Codex**. |
| **Verified Updates (Desktop & Android)** | Non-blocking GitHub Release notifier with `SHA256SUMS.txt` verification — plus a **verified in-app APK updater** on Android for signed, zero-uninstall updates. |

---

## Platform Support

| Platform | Support Tier | Release Artifact |
| :--- | :---: | :--- |
| **Windows (x64 Desktop)** | **Official (Tier-1)** | `grimforge-v*-windows-x64.zip` (`GrimForge.exe` + `bots/` + licenses) |
| **Android (`arm64-v8a`)** | **Official (Full Suite)** | `grimforge-v*-android-arm64-v8a.apk` (`com.grimforge.client`, side-by-side installable) |
| **macOS / Linux (Desktop)** | **Experimental** | Build from source (or opt-in via manual GitHub Actions dispatch) |
| **Headless** | **Upstream-Only** | Retained unmodified from `Froztt13/Grimlite-Ri` for clean upstream merges |

---

## Quick Start

### Windows (x64)
1. Download `grimforge-*-windows-x64.zip` and `SHA256SUMS.txt` from [**Releases**](https://github.com/dannypratama/grimforge/releases/latest).
2. *(Recommended)* Verify the file checksum in PowerShell:
   ```powershell
   Get-FileHash .\grimforge-*-windows-x64.zip -Algorithm SHA256
   ```
   Confirm the hash matches the entry in `SHA256SUMS.txt`.
3. Extract the `.zip` and launch **`GrimForge.exe`**.
4. Log in to AQW, then click **`Sync`** in the Left Rail to run your first Account Audit & Loadout scan.

### Android (`arm64-v8a`)
1. Download `grimforge-*-android-arm64-v8a.apk` from [**Releases**](https://github.com/dannypratama/grimforge/releases/latest).
2. Install the APK (enable *"Install unknown apps"* for your browser/file manager if prompted).
3. Tap the collapsible Left Rail toggle to access all 8 GrimForge panels, SAF `.gbot` folders, and touch controls.
4. Future releases signed with the official keystore can be updated directly via the **in-app APK updater** (with automatic SHA-256 verification) without uninstalling.

> See [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) for a full walkthrough.

---

## Security & Privacy

- **100% Open Source (`GPL-3.0-or-later`)** — every line of code is inspectable.
- **Automated Cloud Builds** — official Windows and Android releases are compiled directly on GitHub Actions runners ([`.github/workflows/build.yml`](.github/workflows/build.yml)) with `SHA256SUMS.txt`, `ANDROID-SIGNING-SHA256.txt`, and Sigstore Build Provenance Attestation on public releases.
- **No Telemetry / No Cloud Account Sync** — your AQW credentials and account snapshots never leave your device.

Read [SECURITY.md](SECURITY.md) for full verification steps and vulnerability reporting guidelines.

---

<details>
<summary><strong>Build from Source &amp; Development Checks</strong></summary>

<br />

Requires **Rust** (pinned via [`rust-toolchain.toml`](rust-toolchain.toml)), **Git with submodules**, and **MSVC Build Tools + LLVM/Clang (`LIBCLANG_PATH`)** on Windows.

```powershell
# Clone with the ruffle-aqw submodule
git clone --recursive https://github.com/dannypratama/grimforge.git
cd grimforge

# Build & package Windows x64 release
./scripts/build-windows-exe.ps1 -Profile release -Target app -Zip

# Or build directly with Cargo
cargo build --release -p grimlite-ri --no-default-features --features software_video,external_video,lzma,jpegxr
```

**Verification Gate (Format, Clippy & Tests):**

```powershell
cargo fmt --check -p grimforge_core -p grimforge_ui
cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
```

- **macOS (Apple Silicon — experimental):** `./scripts/build-macos-app.sh --release`
- **Linux (x64 — experimental):** Install packages from `.github/linux-dependencies.txt`, then run `./scripts/build-linux.sh --release --target app`

</details>

<details>
<summary><strong>Workspace Architecture</strong></summary>

<br />

GrimForge strictly isolates upstream Grimlite Ri crates so upstream Ruffle/engine fixes remain easy to merge:

- **`grimforge_core/`** — 100% pure Rust domain engine (zero UI, zero Ruffle, zero I/O): telemetry, enhancements, loadout solver, auditor, dependency trees, hard-farm calculator, war room, events/4x boost stacker, session monitor, protocol recorder, lookup/packet presets, release semver/SHA-256 updater, `.gbot` validator/compiler/patcher, bot pack resolver, story resume, relogin planner, and multi-tab synergy.
- **`grimforge_ui/`** — Native AQW-styled `egui` shell (Desktop + Mobile), per-tab async `FlashBridge`, atomic `storage.rs` & `bot_pack_index.rs`, `release_checker.rs`, `gbot_gate.rs` & `guarded_host.rs`, complete `en-US`/`id-ID` localization, 8 Left Rail panels, and built-in Codex.
- **`data/`** — Embedded, provenance-tracked AQW knowledge catalogs (`classes.json`, `enhancements.json`, `shops.json`, `milestones.json`, `secrets.json`, `ioda-picks.json`, `prerequisites.json`, `hard-farms.json`, `ultras.json`, `factions.json`, `acronyms.json`, `missions/*.json`, etc.).
- **Thin Integration Seams:** `app/src/gui.rs`, `egui_ui/src/`, and `android/src/lib.rs`.
- **Upstream Crates (Read-Only):** `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`.

See [docs/grimforge/architecture.md](docs/grimforge/architecture.md) and [docs/grimforge/RELEASE_GUIDE.md](docs/grimforge/RELEASE_GUIDE.md) for full technical documentation.

</details>

---

## Attribution & Credits

GrimForge is created and maintained by **Danny Pratama (`@dannypratama`)** and builds directly upon these open-source projects:

- [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri) by `Froztt13` — Upstream Rust / Ruffle / `egui` client and bot engine.
- [**Grimlite-Li**](https://github.com/Grimlite-Li) & **grimlite-li-swf** — Base bot architecture and ActionScript 3 host SWF.
- [**ruffle-aqw**](https://github.com/muktiarafi/ruffle-aqw) (incorporating **Mugetsu** and **Turu** patches) — AQW-compatible Ruffle runtime and socket hooks.
- [**Ruffle**](https://github.com/ruffle-rs/ruffle) — Open-source Flash Player emulator in Rust (MIT / Apache-2.0).
- [**egui**](https://github.com/emilk/egui) & [**wgpu**](https://github.com/gfx-rs/wgpu) — Immediate-mode GUI and GPU rendering stack (MIT / Apache-2.0).

## License & Disclaimer

- **GrimForge** is licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — see [LICENSE](LICENSE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- *AdventureQuest Worlds* (AQW) and all related assets are trademarks and copyrights of **Artix Entertainment, LLC**. GrimForge is an independent, unofficial open-source project and is not affiliated with, endorsed by, or supported by Artix Entertainment, LLC.
