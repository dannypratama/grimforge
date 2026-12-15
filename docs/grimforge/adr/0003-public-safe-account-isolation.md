---
status: accepted
---

# Public-Safe Account Isolation in Git

All real player workspaces under `accounts/*` (raw telemetry, dated snapshots, audits, roadmaps, configs, compiled loadouts, and account bots) are gitignored; only the anonymized `accounts/_example/` template and synthetic `tests/fixtures/` files are tracked in Git.

## Considered Options

- **Commit personal `audit.md`, `roadmap.md`, and `bots/`:** Convenient for tracking personal progression in Git history, but exposes real AQW character names and `ccid` values in a public automation repository, creating direct account-ban risk.
- **Private mirror repo from Day 1:** Adds multi-repo friction before the core engine exists.

## Consequences

- `dannypratama/grimforge` can be published safely as a public GitHub repository without leaking player identities or credentials.
- Automated tests run exclusively against synthetic anonymized fixtures (`tests/fixtures/`), while local `accounts/<username>/` snapshots provide dated progression diffs on disk.
