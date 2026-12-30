//! Runtime `grimlite.swf` login-title patcher (zero upstream `host/` or `bot/` modifications).
//!
//! Fetches AQW's live release title (`sTitle`) from `api/data/gameversion` once per process
//! (short timeout, non-fatal fallback to gold `GrimForge`), inflates `CWS` SWF bytes, patches
//! the 40-byte login title slot via `grimforge_core::patch_swf_payload_login_title`, and returns
//! a valid uncompressed `FWS` SWF payload ready for Ruffle on Windows and Android.

use flate2::read::ZlibDecoder;
use grimforge_core::{parse_gameversion_title, patch_swf_payload_login_title};
use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;

const GAMEVERSION_URL: &str = "https://game.aq.com/game/api/data/gameversion";

fn cached_live_aqw_title() -> Option<&'static str> {
    static TITLE: OnceLock<Option<String>> = OnceLock::new();
    TITLE
        .get_or_init(|| {
            let client = reqwest::blocking::Client::builder()
                .timeout(Duration::from_millis(1800))
                .user_agent("GrimForge")
                .build()
                .ok()?;
            let body = client.get(GAMEVERSION_URL).send().ok()?.text().ok()?;
            parse_gameversion_title(&body)
        })
        .as_deref()
}

/// Decompresses `raw_swf` (`CWS`) if needed, replaces the embedded login title slot with
/// `live_title` (or gold `GrimForge` when `None`), and returns valid `FWS` bytes.
/// Falls back cleanly to `raw_swf.to_vec()` on any unexpected format error (never panics).
#[must_use]
pub fn patch_host_swf_bytes(raw_swf: &[u8], live_title: Option<&str>) -> Vec<u8> {
    if raw_swf.len() < 9 {
        return raw_swf.to_vec();
    }
    let sig = &raw_swf[0..3];
    let version = raw_swf[3];
    let mut payload = if sig == b"CWS" {
        let mut decoder = ZlibDecoder::new(&raw_swf[8..]);
        let mut decompressed = Vec::with_capacity(40_960);
        if decoder.read_to_end(&mut decompressed).is_err() {
            return raw_swf.to_vec();
        }
        decompressed
    } else if sig == b"FWS" {
        raw_swf[8..].to_vec()
    } else {
        return raw_swf.to_vec();
    };

    if !patch_swf_payload_login_title(&mut payload, live_title) {
        return raw_swf.to_vec();
    }

    let total_len = match u32::try_from(payload.len().saturating_add(8)) {
        Ok(n) => n,
        Err(_) => return raw_swf.to_vec(),
    };
    let mut out = Vec::with_capacity(payload.len() + 8);
    out.extend_from_slice(b"FWS");
    out.push(version);
    out.extend_from_slice(&total_len.to_le_bytes());
    out.extend_from_slice(&payload);
    out
}

/// Returns `grimlite.swf` bytes patched with AQW's live release title (falling back to gold
/// `GrimForge` if offline).
#[must_use]
pub fn prepare_patched_host_swf(raw_swf: &[u8]) -> Vec<u8> {
    patch_host_swf_bytes(raw_swf, cached_live_aqw_title())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_embedded_host_swf_without_legacy_title() {
        let patched_live = patch_host_swf_bytes(grimlite_bot::HOST_SWF, Some("Frostval Finale"));
        assert_eq!(&patched_live[0..3], b"FWS");
        let declared_len = u32::from_le_bytes([
            patched_live[4],
            patched_live[5],
            patched_live[6],
            patched_live[7],
        ]) as usize;
        assert_eq!(declared_len, patched_live.len());
        assert!(patched_live.windows(15).any(|w| w == b"Frostval Finale"));
        assert!(!patched_live.windows(11).any(|w| w == b"Grimlite Ri"));

        let patched_fallback = patch_host_swf_bytes(grimlite_bot::HOST_SWF, None);
        assert_eq!(&patched_fallback[0..3], b"FWS");
        assert!(patched_fallback.windows(9).any(|w| w == b"GrimForge"));
        assert!(!patched_fallback.windows(11).any(|w| w == b"Grimlite Ri"));
    }
}
