//! Pure Rust Smart Story Resume engine (v0.9 Phase 3).
//!
//! Detects `Q<qid>_<idx>` / `CHK_ACTIVE_Q<qid>` story segments in `.gbot` JSON and prunes
//! segments whose quest IDs are already completed live (`isQuestCompletedOnce`) in memory.
//! Never touches files on disk.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

/// Summary produced by [`prune_completed_story_segments`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryResumeReport {
    pub detected_qids: Vec<i64>,
    pub skipped_qids: Vec<i64>,
    pub resume_qid: Option<i64>,
    pub all_completed: bool,
    pub removed_commands: usize,
}

fn short_type(cmd: &Value) -> &str {
    let full = cmd.get("$type").and_then(Value::as_str).unwrap_or("");
    full.split(',')
        .next()
        .unwrap_or("")
        .rsplit('.')
        .next()
        .unwrap_or(full)
}

fn label_name(cmd: &Value) -> Option<&str> {
    (short_type(cmd) == "CmdLabel")
        .then(|| cmd.get("Name").and_then(Value::as_str))
        .flatten()
}

fn goto_target(cmd: &Value) -> Option<&str> {
    (short_type(cmd) == "CmdGotoLabel")
        .then(|| {
            cmd.get("Label")
                .or_else(|| cmd.get("Name"))
                .and_then(Value::as_str)
        })
        .flatten()
}

/// Parses `Q<qid>_...`, `CHK_ACTIVE_Q<qid>`, or `NEXT_Q<qid>_...` label prefixes.
fn parse_story_label_qid(label: &str) -> Option<(i64, bool)> {
    let trimmed = label.trim();
    if let Some(rest) = trimmed
        .strip_prefix("NEXT_Q")
        .or_else(|| trimmed.strip_prefix("next_q"))
    {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let qid = digits.parse::<i64>().ok().filter(|&id| id > 0)?;
        return Some((qid, true));
    }
    if let Some(rest) = trimmed
        .strip_prefix("CHK_ACTIVE_Q")
        .or_else(|| trimmed.strip_prefix("chk_active_q"))
    {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let qid = digits.parse::<i64>().ok().filter(|&id| id > 0)?;
        return Some((qid, false));
    }
    if let Some(rest) = trimmed
        .strip_prefix('Q')
        .or_else(|| trimmed.strip_prefix('q'))
        && let Some((digits, _)) = rest.split_once('_')
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
    {
        let qid = digits.parse::<i64>().ok().filter(|&id| id > 0)?;
        return Some((qid, false));
    }
    None
}

/// Extracts ordered unique story quest IDs referenced by segment labels in `gbot`.
#[must_use]
pub fn detect_story_segment_qids(gbot: &Value) -> Vec<i64> {
    let Some(cmds) = gbot
        .get("Commands")
        .and_then(|c| c.get("$values"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut qids = Vec::new();
    for cmd in cmds {
        if let Some(name) = label_name(cmd)
            && let Some((qid, false)) = parse_story_label_qid(name)
            && seen.insert(qid)
        {
            qids.push(qid);
        }
    }
    qids
}

/// Prunes completed story quest segments in-memory from `gbot` without touching disk.
///
/// Safety guard: never removes a command range if a `CmdGotoLabel` *outside* the removed
/// segment jumps to a `CmdLabel` inside it.
pub fn prune_completed_story_segments(
    gbot: &mut Value,
    completed_qids: &HashSet<i64>,
) -> StoryResumeReport {
    let detected_qids = detect_story_segment_qids(gbot);
    if detected_qids.is_empty() || completed_qids.is_empty() {
        return StoryResumeReport {
            resume_qid: detected_qids.first().copied(),
            detected_qids,
            ..StoryResumeReport::default()
        };
    }

    let skipped_qids: Vec<i64> = detected_qids
        .iter()
        .copied()
        .filter(|q| completed_qids.contains(q))
        .collect();
    let resume_qid = detected_qids
        .iter()
        .copied()
        .find(|q| !completed_qids.contains(q));
    let all_completed = resume_qid.is_none() && !detected_qids.is_empty();

    if skipped_qids.is_empty() {
        return StoryResumeReport {
            detected_qids,
            skipped_qids,
            resume_qid,
            all_completed,
            removed_commands: 0,
        };
    }

    let Some(cmds) = gbot
        .get("Commands")
        .and_then(|c| c.get("$values"))
        .and_then(Value::as_array)
        .cloned()
    else {
        return StoryResumeReport {
            detected_qids,
            skipped_qids,
            resume_qid,
            all_completed,
            removed_commands: 0,
        };
    };

    // Build contiguous segment spans `[start, end)` for each story segment label.
    let mut remove_mask = vec![false; cmds.len()];
    let mut i = 0usize;
    while i < cmds.len() {
        let Some(name) = label_name(&cmds[i]) else {
            i += 1;
            continue;
        };
        let Some((qid, is_next_marker)) = parse_story_label_qid(name) else {
            i += 1;
            continue;
        };
        if is_next_marker || !completed_qids.contains(&qid) {
            i += 1;
            continue;
        }

        // Find end of this segment: corresponding `NEXT_Q<qid>*` (exclusive) or next story label.
        let mut end = cmds.len();
        for (j, cand) in cmds.iter().enumerate().skip(i + 1) {
            if let Some(lbl) = label_name(cand)
                && let Some((other_qid, other_is_next)) = parse_story_label_qid(lbl)
            {
                if other_is_next && other_qid == qid {
                    end = j;
                    break;
                }
                if !other_is_next && other_qid != qid {
                    end = j;
                    break;
                }
            }
        }

        // Safety guard: skip pruning if any external CmdGotoLabel jumps into `[i, end)`.
        let internal_labels: HashSet<String> = cmds[i..end]
            .iter()
            .filter_map(label_name)
            .map(|s| s.to_ascii_lowercase())
            .collect();
        let has_external_jump = cmds.iter().enumerate().any(|(idx, c)| {
            if idx >= i && idx < end {
                return false;
            }
            goto_target(c).is_some_and(|tgt| internal_labels.contains(&tgt.to_ascii_lowercase()))
        });

        if !has_external_jump {
            for slot in &mut remove_mask[i..end] {
                *slot = true;
            }
        }

        i = end;
    }

    let kept: Vec<Value> = cmds
        .into_iter()
        .enumerate()
        .filter_map(|(idx, cmd)| (!remove_mask[idx]).then_some(cmd))
        .collect();
    let removed_commands = remove_mask.iter().filter(|&&b| b).count();

    if removed_commands > 0
        && !kept.is_empty()
        && let Some(cmds_obj) = gbot.get_mut("Commands").and_then(Value::as_object_mut)
    {
        cmds_obj.insert("$values".to_string(), Value::Array(kept));
    }

    StoryResumeReport {
        detected_qids,
        skipped_qids,
        resume_qid,
        all_completed,
        removed_commands,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_and_prunes_completed_story_segments_without_breaking_external_jumps() {
        let mut gbot = json!({
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "Q101_0" },
                    { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "Goblin" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "NEXT_Q101_0" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "Q102_1" },
                    { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "Slime" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "NEXT_Q102_1" }
                ]
            }
        });

        let qids = detect_story_segment_qids(&gbot);
        assert_eq!(qids, vec![101, 102]);

        let done: HashSet<i64> = [101].into_iter().collect();
        let report = prune_completed_story_segments(&mut gbot, &done);
        assert_eq!(report.skipped_qids, vec![101]);
        assert_eq!(report.resume_qid, Some(102));
        assert!(!report.all_completed);
        assert_eq!(report.removed_commands, 2);

        let cmds = gbot["Commands"]["$values"].as_array().unwrap();
        assert!(
            !cmds
                .iter()
                .any(|c| c.get("Monster").and_then(Value::as_str) == Some("Goblin"))
        );
        assert!(
            cmds.iter()
                .any(|c| c.get("Monster").and_then(Value::as_str) == Some("Slime"))
        );

        // Mark remaining quest done -> all_completed = true.
        let all_done: HashSet<i64> = [101, 102].into_iter().collect();
        let r2 = prune_completed_story_segments(&mut gbot, &all_done);
        assert!(r2.all_completed);
    }
}
