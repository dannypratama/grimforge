//! Pure-Rust SWF login-title patcher for `grimlite.swf` (zero I/O, zero upstream edits).
//!
//! Replaces the fixed 40-byte ABC string constant `'<font color="#E63946">Grimlite Ri</font>'`
//! inside the decompressed SWF payload with an exact 40-byte replacement (either AQW's live
//! `api/data/gameversion` `sTitle` or a gold `GrimForge` fallback), preserving every ABC & SWF
//! tag offset byte-for-byte.

use serde_json::Value;

/// Exact 40-byte ABC string constant embedded in `bot/assets/grimlite.swf`.
pub const LEGACY_LOGIN_TITLE: &[u8] = br##"<font color="#E63946">Grimlite Ri</font>"##;

/// Exact 40-byte gold `GrimForge` fallback displayed when offline or `gameversion` has no title.
pub const FALLBACK_LOGIN_TITLE: &[u8] = br##"<font color="#FCDB5D">GrimForge  </font>"##;

/// Extracts the live AQW release title (`sTitle`) from `https://game.aq.com/game/api/data/gameversion`.
#[must_use]
pub fn parse_gameversion_title(raw_json: &str) -> Option<String> {
    let parsed: Value = serde_json::from_str(raw_json).ok()?;
    let raw_title = parsed.get("sTitle")?.as_str()?;
    let cleaned = sanitize_html_text(raw_title);
    (!cleaned.is_empty()).then_some(cleaned)
}

fn sanitize_html_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if in_tag => {}
            '&' | '"' | '\r' | '\n' | '\t' => out.push(' '),
            c if !c.is_control() => out.push(c),
            _ => {}
        }
    }
    let collapsed: Vec<&str> = out.split_whitespace().collect();
    collapsed.join(" ")
}

/// Formats `live_title` (or fallback `GrimForge`) into an exact 40-byte UTF-8 slot matching
/// [`LEGACY_LOGIN_TITLE`].
#[must_use]
pub fn format_login_title_slot(live_title: Option<&str>) -> [u8; 40] {
    let mut slot = [b' '; 40];
    let Some(raw) = live_title else {
        slot.copy_from_slice(FALLBACK_LOGIN_TITLE);
        return slot;
    };
    let clean = sanitize_html_text(raw);
    if clean.is_empty() {
        slot.copy_from_slice(FALLBACK_LOGIN_TITLE);
        return slot;
    }

    // Truncate cleanly on a UTF-8 character boundary to at most 40 bytes.
    let mut end = 0usize;
    for (idx, ch) in clean.char_indices() {
        let next = idx + ch.len_utf8();
        if next > slot.len() {
            break;
        }
        end = next;
    }
    let bytes = &clean.as_bytes()[..end];
    slot[..bytes.len()].copy_from_slice(bytes);
    slot
}

/// Replaces all exact occurrences of [`LEGACY_LOGIN_TITLE`] inside `decompressed_payload`
/// with [`format_login_title_slot`]. Returns `true` if at least one occurrence was patched.
pub fn patch_swf_payload_login_title(
    decompressed_payload: &mut [u8],
    live_title: Option<&str>,
) -> bool {
    let needle = LEGACY_LOGIN_TITLE;
    if decompressed_payload.len() < needle.len() {
        return false;
    }
    let replacement = format_login_title_slot(live_title);
    let mut patched = false;
    let mut i = 0usize;
    let limit = decompressed_payload.len() - needle.len();
    while i <= limit {
        if &decompressed_payload[i..i + needle.len()] == needle {
            decompressed_payload[i..i + needle.len()].copy_from_slice(&replacement);
            patched = true;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    patched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_exact_40_bytes() {
        assert_eq!(LEGACY_LOGIN_TITLE.len(), 40);
        assert_eq!(FALLBACK_LOGIN_TITLE.len(), 40);
    }

    #[test]
    fn parses_gameversion_title_and_strips_html() {
        let raw = r#"{"sFile":"Game3089.swf","sTitle":"<b>Frostval 2026:</b> Ice Finale"}"#;
        assert_eq!(
            parse_gameversion_title(raw).as_deref(),
            Some("Frostval 2026: Ice Finale")
        );
        assert_eq!(parse_gameversion_title(r#"{"sTitle":"   "}"#), None);
        assert_eq!(parse_gameversion_title("not json"), None);
    }

    #[test]
    fn patches_payload_in_place_without_changing_length() {
        let mut payload = Vec::new();
        payload.extend_from_slice(b"\x01\x02\x28");
        payload.extend_from_slice(LEGACY_LOGIN_TITLE);
        payload.extend_from_slice(b"\x00\xff");
        let orig_len = payload.len();

        assert!(patch_swf_payload_login_title(
            &mut payload,
            Some("Frostval 2026")
        ));
        assert_eq!(payload.len(), orig_len);
        assert!(payload.windows(13).any(|w| w == b"Frostval 2026"));
        assert!(!payload.windows(11).any(|w| w == b"Grimlite Ri"));

        // Offline fallback uses gold GrimForge.
        let mut fallback_payload = Vec::from(LEGACY_LOGIN_TITLE);
        assert!(patch_swf_payload_login_title(&mut fallback_payload, None));
        assert_eq!(fallback_payload.as_slice(), FALLBACK_LOGIN_TITLE);
    }
}
