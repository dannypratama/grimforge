# AQW Enhancement Handbook (Returning Player Edition)

If you haven't played *AdventureQuest Worlds* in years, the enhancement system can feel overwhelming. This handbook breaks it down into three simple tiers—and explains how **GrimForge's Enhancement Advisor** handles the guesswork for you.

---

## 1. Which Slots Actually Take Enhancements?

Out of your 6 main gear slots, **only 4 take enhancements**:

| Slot | Flash Code (`sES`) | Takes Enhancement? | Notes |
| :--- | :---: | :---: | :--- |
| **Class** | `ar` | **Yes** | Standard only (`Lucky`, `Wizard`, `Thief`, etc.) |
| **Weapon** | `Weapon` | **Yes** | Standard → **Awe** → **Weapon Forge** |
| **Helm** | `he` | **Yes** | Standard → **Helm Forge** |
| **Cape** | `ba` | **Yes** | Standard → **Cape Forge** |
| **Armor** | `co` | **No** | Purely cosmetic + boost tags (`sMeta`); swaps freely! |
| **Pet** | `pe` | **No** | Purely cosmetic + quests + boost tags; swaps freely! |

> **Why `EnhLvl` matters:** Keeping a Class or Weapon at Level 65 when you are Level 92–100 cuts your HP, Attack Power, and Crit Damage massively. GrimForge flags outdated `Weapon`/`Helm`/`Cape` boost gear in the **Audit** and **Loadout** panels so you can enhance it before fighting.

---

## 2. The Three Enhancement Tiers

### Tier 1 — Standard Enhancements (Always Unlocked)
Open **Game Menu → Shops → Enhancements**:
- **Lucky (`EnhPatternID: 9`):** Default meta choice for almost all physical, hybrid, and endgame classes (scales Crit Damage heavily).
- **Wizard (`EnhPatternID: 6`):** Default choice for magic casters (*Blaze Binder*, *LightCaster*, *Legion Revenant*, *ArchMage*, *StoneCrusher*, *Shaman*).
- **Thief (`EnhPatternID: 3`):** Niche dodge-heavy classes (*Chrono Assassin*, *Yami no Ronin*).
- *Skip Fighter (`2`) and Hybrid (`5`)* — in modern AQW, `Lucky` outperforms them on almost every physical class.

### Tier 2 — Awe Enhancements (Weapon Only — Unlock at `/join museum`)
Complete the **Blade of Awe** questline at Valencia in `/join museum` once to unlock four game-changing weapon procs:
- **Health Vamp:** Drains HP on hit — best early farming enhancement for *ArchFiend*, *Vampire Lord*, and survival soloing.
- **Spiral Carve:** Huge Crit Chance & Crit Damage boost — best Awe option for *Void Highlord*, *LightCaster*, and DPS classes.
- **Mana Vamp:** Restores mana on hit — lifesaver for mana-hungry casters (*Shaman*, *Blaze Binder* before Forge).
- **Awe Blast:** Weakens enemy defense & crit — ideal on Ultra Boss supports (*ArchPaladin*, *Lord of Order*, *StoneCrusher*).

### Tier 3 — Forge Enhancements (Endgame Power Spike — `/join forge`)
Requires **Blacksmithing Rep** (Rank 4 for early quests, Rank 10 for endgame weapons) plus dedicated unlock quests:
- **Helm Forge (Highest Early ROI):**
  - **Vim:** Haste + crit + lower mana cost (best early Helm for *VHL*, *ArchFiend*, physical/dodge classes).
  - **Pneuma:** Huge Intellect magic damage spike (*LightCaster*, *Legion Revenant*, *ArchMage*, *Blaze Binder*).
  - **Anima:** Heavy Strength/Physical DPS boost.
  - **Examen:** Mana sustain + crit for casters.
- **Cape Forge:**
  - **Vainglory:** +15% outgoing damage (general farming & soloing).
  - **Lament:** +20% crit chance (low-crit DPS classes).
  - **Penitence:** +25% damage resistance (crucial for Ultra Boss survival).
  - **Absolution:** +50% healing output, -20% physical dmg (supports & healers).
  - **Avarice:** +10% haste, -35% damage resistance (high-speed farming).
- **Extra Helm Forge (Rank 10):**
  - **Hearty:** Massive Endurance/HP scaling for tanking, Ultra survival, and HP-scaling classes.
- **Weapon Forge:**
  - *Early:* **Lacerate** (Skill 2 debuff + guaranteed hit/crit), **Smite** (Skill 5 500% Hybrid burst), **Praxis** (Skill 2 stacking dmg).
  - *Endgame:* **Valiance** (+30% core stats universal BiS), **Elysium** (magic burst + mana regen), **Dauntless** (extreme physical DPS + lifesteal), **Acheron** (dark-box multi-target caster), **Arcana's Concerto** (party-wide +22% incoming damage debuff), and reworked **Ravenous** (Skill 3 execute proc with *Consumed* stacking target debuff).

---

## 3. Telling GrimForge About Your Unlocks

As you unlock Forge enhancements, toggle them in **Options → Account Settings** (saved automatically to your local `preferences.json` under `accounts/`). You can also record manual special-enhancement overrides there if needed.

Changes apply immediately on the next **Sync**—upgrading both your **Audit** report and **Loadout** enhancement plan to your newly unlocked Forge tier.
