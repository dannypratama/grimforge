---
status: accepted
---

# Data-Driven Clean-Room Game Catalogs

All AQW domain knowledge (Book of Lore milestones, enhancement patterns/recipes/shop IDs, class metadata and skill rotations, mission specs, and account-aware community secrets) lives in language-agnostic JSON catalogs under `data/` with verification provenance (`verified`, `source`, `verifiedAt`), authored clean-room from AQW Wiki and live game dumps rather than copied from third-party bot script repositories.

## Considered Options

- **Hardcoded TypeScript tables inside `src/`:** Faster to prototype, but blocks community PRs from non-TS contributors and forces duplication when porting to Phase 4 Rust.
- **Importing third-party C# script repositories (e.g., Skua scripts):** Many community script repos have no open-source license (All Rights Reserved) and target incompatible client APIs, creating legal and maintenance risk for a public MIT repository.

## Consequences

- End users get full deterministic auditing, enhancement guidance, loadout optimization, and bot generation with zero AI dependency—and adding new classes, missions, or secrets requires only a schema-validated JSON edit.
- Any Shop ID, Quest ID, or packet not yet validated in a live Grimlite Ri session must remain marked `"verified": false` until dry-run verification passes.
