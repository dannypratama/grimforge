#!/usr/bin/env python3
"""GrimForge-Pack Safe Speedup Optimizer & Release Packager.

Cleans, optimizes, validates, and packages `bots/GrimForge-Pack/` into:
  - `dist/GrimForge-Pack.zip`
  - `dist/pack-manifest.json`

Safe Speedup rules (non-destructive to bot logic):
  1. Removes `10. GrimForge Originals` if present.
  2. Sets `ExitCombatBeforeQuest = False` for non-story bots and `InfiniteAttackRange = True`.
  3. Caps `BotDelay <= 250` and `SkillDelay <= 150`.
  4. Trims excessive `CmdDelay >= 1500` down to:
     - `1000` when immediately following `CmdJoin`, `CmdCompleteQuest`, `CmdAcceptQuest`,
       or inside `01. Storylines` (prevents AQW packet-spam disconnects / cutscene races).
     - `600` otherwise.
  5. Prunes noisy Skua-conversion `CmdLog` boilerplate (empty/decorative banner logs).
  6. Validates 100% of `.gbot` files (JSON parse, non-empty commands, no broken static GotoLabel).
  7. Excludes dev reports (`*.md`, `*.csv`, `_quarantine/`) from the release zip.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import shutil
import sys
import zipfile
from pathlib import Path

BREATHER_PREDECESSORS = {
    "CmdJoin",
    "CmdCompleteQuest",
    "CmdAcceptQuest",
    "CmdMapItem",
    "CmdPacket",
}

EXCLUDED_TOP_DIRS = {
    "10. GrimForge Originals",
    "10_GrimForge_Originals",
    "_quarantine",
}


def cmd_short_type(cmd: dict) -> str:
    raw = str(cmd.get("$type", ""))
    return raw.split(",")[0].split(".")[-1]


def is_noisy_log(cmd: dict) -> bool:
    if cmd_short_type(cmd) != "CmdLog":
        return False
    text = str(cmd.get("Text", "")).strip()
    if not text:
        return True
    # Decorative separators like "======", "------", "******"
    if len(set(text)) <= 2 and all(ch in "=-*_~# " for ch in text):
        return True
    low = text.lower()
    noisy_markers = (
        "converted from skua",
        "auto-converted",
        "skua converter",
        "made by ",
        "discord.gg/",
    )
    return any(m in low for m in noisy_markers)


def optimize_gbot(data: dict, is_story: bool) -> tuple[dict, dict[str, int]]:
    changes = {
        "exit_combat": 0,
        "inf_range": 0,
        "bot_delay": 0,
        "skill_delay": 0,
        "cmd_delay_trimmed": 0,
        "logs_pruned": 0,
    }

    if not is_story and data.get("ExitCombatBeforeQuest") is True:
        data["ExitCombatBeforeQuest"] = False
        changes["exit_combat"] = 1

    if data.get("InfiniteAttackRange") is not True:
        data["InfiniteAttackRange"] = True
        changes["inf_range"] = 1

    if isinstance(data.get("BotDelay"), (int, float)) and data["BotDelay"] > 250:
        data["BotDelay"] = 250
        changes["bot_delay"] = 1

    if isinstance(data.get("SkillDelay"), (int, float)) and data["SkillDelay"] > 150:
        data["SkillDelay"] = 150
        changes["skill_delay"] = 1

    cmds_obj = data.get("Commands")
    if isinstance(cmds_obj, dict) and isinstance(cmds_obj.get("$values"), list):
        old_cmds: list[dict] = cmds_obj["$values"]
        new_cmds: list[dict] = []
        prev_type = ""
        for cmd in old_cmds:
            if not isinstance(cmd, dict):
                continue
            ctype = cmd_short_type(cmd)
            if is_noisy_log(cmd):
                changes["logs_pruned"] += 1
                continue
            if ctype == "CmdDelay":
                delay = cmd.get("Delay")
                if isinstance(delay, (int, float)) and delay >= 1500:
                    target = 1000 if (is_story or prev_type in BREATHER_PREDECESSORS) else 600
                    cmd["Delay"] = target
                    changes["cmd_delay_trimmed"] += 1
            new_cmds.append(cmd)
            prev_type = ctype
        cmds_obj["$values"] = new_cmds

    return data, changes


def validate_gbot_basic(data: dict) -> list[str]:
    errors: list[str] = []
    cmds_obj = data.get("Commands")
    if not isinstance(cmds_obj, dict) or not isinstance(cmds_obj.get("$values"), list):
        return ["missing Commands.$values list"]
    cmds = cmds_obj["$values"]
    if not cmds:
        return ["empty Commands list"]

    labels: set[str] = set()
    gotos: list[str] = []
    for cmd in cmds:
        if not isinstance(cmd, dict):
            continue
        ctype = cmd_short_type(cmd)
        if ctype == "CmdLabel":
            name = str(cmd.get("Name", "")).strip()
            if name:
                labels.add(name.lower())
        elif ctype == "CmdGotoLabel":
            label = str(cmd.get("Label", "")).strip()
            if label and not (label.startswith("[") and label.endswith("]")):
                gotos.append(label)

    for g in gotos:
        if g.lower() not in labels:
            errors.append(f"missing CmdLabel target '{g}'")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description="Optimize and package GrimForge-Pack.")
    parser.add_argument("--pack-dir", default="bots/GrimForge-Pack")
    parser.add_argument("--out-dir", default="dist")
    parser.add_argument("--version", default="1.0.0")
    parser.add_argument(
        "--download-url",
        default="https://github.com/dannypratama/grimforge/releases/download/bot-pack-latest/GrimForge-Pack.zip",
    )
    parser.add_argument(
        "--changelog",
        default="Safe Speedup Pack v1.0.0: removed Originals duplicate folder, optimized ExitCombatBeforeQuest, capped BotDelay/SkillDelay, trimmed excessive CmdDelay, and pruned noisy logs.",
    )
    parser.add_argument("--in-place", action="store_true", help="Write optimized JSON back into pack-dir")
    args = parser.parse_args()

    pack_dir = Path(args.pack_dir)
    out_dir = Path(args.out_dir)
    if not pack_dir.is_dir():
        print(f"ERROR: pack directory not found: {pack_dir}", file=sys.stderr)
        return 1

    # Remove retired Originals folder if in-place
    if args.in_place:
        for retired in ("10. GrimForge Originals", "10_GrimForge_Originals"):
            retired_path = pack_dir / retired
            if retired_path.exists():
                shutil.rmtree(retired_path)
                print(f"Removed retired folder: {retired_path}")

    totals = {
        "files": 0,
        "modified_files": 0,
        "exit_combat": 0,
        "inf_range": 0,
        "bot_delay": 0,
        "skill_delay": 0,
        "cmd_delay_trimmed": 0,
        "logs_pruned": 0,
        "validation_errors": 0,
    }

    out_dir.mkdir(parents=True, exist_ok=True)
    zip_path = out_dir / "GrimForge-Pack.zip"
    manifest_path = out_dir / "pack-manifest.json"

    gbot_files: list[Path] = []
    for root, dirs, files in os.walk(pack_dir):
        rel_root = Path(root).relative_to(pack_dir)
        # Skip excluded top-level directories
        dirs[:] = sorted(
            d for d in dirs if not (rel_root == Path(".") and d in EXCLUDED_TOP_DIRS)
        )
        for fname in sorted(files):
            if fname.lower().endswith(".gbot"):
                gbot_files.append(Path(root) / fname)

    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for path in gbot_files:
            rel = path.relative_to(pack_dir)
            rel_posix = rel.as_posix()
            is_story = rel.parts[0].lower().startswith("01.") if rel.parts else False

            try:
                raw = path.read_text(encoding="utf-8-sig")
                data = json.loads(raw)
            except Exception as exc:
                print(f"VALIDATION ERROR (JSON): {rel_posix}: {exc}", file=sys.stderr)
                totals["validation_errors"] += 1
                continue

            optimized, changes = optimize_gbot(data, is_story=is_story)
            errs = validate_gbot_basic(optimized)
            if errs:
                print(f"VALIDATION ERROR: {rel_posix}: {'; '.join(errs)}", file=sys.stderr)
                totals["validation_errors"] += 1
                continue

            totals["files"] += 1
            if any(changes.values()):
                totals["modified_files"] += 1
            for k, v in changes.items():
                totals[k] += v

            # Compact JSON inside zip (faster parse + smaller download), pretty JSON on disk if --in-place
            compact_json = json.dumps(optimized, ensure_ascii=False, separators=(",", ":"))
            if args.in_place:
                pretty_json = json.dumps(optimized, ensure_ascii=False, indent=2)
                path.write_text(pretty_json, encoding="utf-8")

            zi = zipfile.ZipInfo(rel_posix, date_time=(2026, 12, 31, 0, 0, 0))
            zi.compress_type = zipfile.ZIP_DEFLATED
            zf.writestr(zi, compact_json.encode("utf-8"))

    if totals["validation_errors"] > 0:
        print(f"FAILED: {totals['validation_errors']} validation error(s).", file=sys.stderr)
        return 2

    zip_bytes = zip_path.stat().st_size
    sha256_hex = hashlib.sha256(zip_path.read_bytes()).hexdigest()

    manifest = {
        "schemaVersion": 1,
        "version": args.version,
        "botCount": totals["files"],
        "zipBytes": zip_bytes,
        "sha256": sha256_hex,
        "downloadUrl": args.download_url,
        "releasedAt": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "changelog": args.changelog,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    print(f"Packaged {totals['files']} bots -> {zip_path} ({zip_bytes / (1024 * 1024):.2f} MB)")
    print(f"SHA-256: {sha256_hex}")
    print(f"Manifest: {manifest_path}")
    print(f"Optimization stats: {json.dumps(totals)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
