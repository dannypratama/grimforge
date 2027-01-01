//! Pure Rust GitHub Release Update Notifier parser & SHA-256 matcher (`OSS-16`).
//!
//! Zero network or filesystem I/O: parses GitHub Releases API JSON, compares semver
//! versions, extracts matching `SHA256SUMS.txt` hashes, and decides whether to surface
//! a non-blocking update notification badge.

use serde::{Deserialize, Serialize};

/// Canonical GrimForge release version (independent of upstream `Cargo.toml` crate version).
pub const GRIMFORGE_RELEASE_VERSION: &str = "1.0.0";

/// Official GitHub Releases API endpoint for GrimForge.
pub const GRIMFORGE_RELEASES_API: &str =
    "https://api.github.com/repos/dannypratama/grimforge/releases/latest";

/// Official GitHub Releases HTML page for GrimForge.
pub const GRIMFORGE_RELEASES_PAGE: &str =
    "https://github.com/dannypratama/grimforge/releases/latest";

/// Parsed summary of a GitHub Release relevant to GrimForge Desktop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubReleaseSummary {
    pub tag_name: String,
    pub version: String,
    pub title: String,
    pub html_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    pub notes_excerpt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_download_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256_asset_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_asset_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_asset_download_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_sha256_asset_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_sha256_hex: Option<String>,
}

/// Decision returned by [`evaluate_release_update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseUpdateDecision {
    UpToDate,
    Skipped(String),
    UpdateAvailable(Box<GitHubReleaseSummary>),
}

#[derive(Debug, Deserialize)]
struct RawGitHubRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<RawGitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct RawGitHubAsset {
    name: String,
    browser_download_url: String,
}

/// Parses a semver string such as `"v0.10.1"` or `"1.2.3-rc.1"` into `(major, minor, patch)`.
#[must_use]
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed
        .split(['-', '+'])
        .next()
        .map(str::trim)
        .unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` when `latest` is strictly newer than `current` under semver ordering.
#[must_use]
pub fn is_newer_semver(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Parses a GitHub `/releases/latest` JSON response into [`GitHubReleaseSummary`].
pub fn parse_github_release_json(raw_json: &str) -> Result<GitHubReleaseSummary, String> {
    let raw: RawGitHubRelease =
        serde_json::from_str(raw_json).map_err(|e| format!("invalid release JSON: {e}"))?;
    if raw.draft || raw.prerelease {
        return Err("release is a draft or prerelease".to_string());
    }
    let version = raw
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    if parse_semver(&version).is_none() {
        return Err(format!("unrecognized semver tag '{}'", raw.tag_name));
    }

    // Pick Windows x64 zip/exe asset if present (excluding headless archive).
    let windows_asset = raw
        .assets
        .iter()
        .find(|a| {
            let low = a.name.to_ascii_lowercase();
            low.contains("windows")
                && !low.contains("headless")
                && (low.ends_with(".zip") || low.ends_with(".exe"))
        })
        .or_else(|| {
            raw.assets.iter().find(|a| {
                let low = a.name.to_ascii_lowercase();
                !low.contains("headless") && (low.ends_with(".zip") || low.ends_with(".exe"))
            })
        });

    let sha_asset = raw
        .assets
        .iter()
        .find(|a| {
            let low = a.name.to_ascii_lowercase();
            (low.contains("sha256") || low.ends_with(".sha256")) && !low.contains("android")
        })
        .or_else(|| {
            raw.assets.iter().find(|a| {
                let low = a.name.to_ascii_lowercase();
                low.contains("sha256") || low.ends_with(".sha256")
            })
        });

    // Pick Android arm64-v8a APK asset if present.
    let android_asset = raw
        .assets
        .iter()
        .find(|a| {
            let low = a.name.to_ascii_lowercase();
            low.ends_with(".apk") && (low.contains("arm64-v8a") || low.contains("android"))
        })
        .or_else(|| {
            raw.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".apk"))
        });

    let android_sha_asset = raw
        .assets
        .iter()
        .find(|a| {
            let low = a.name.to_ascii_lowercase();
            low.contains("sha256") && low.contains("android")
        })
        .or(sha_asset);

    let notes_excerpt = raw
        .body
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(6)
        .collect::<Vec<_>>()
        .join("\n");

    let html_url = raw
        .html_url
        .filter(|u| u.starts_with("https://github.com/"))
        .unwrap_or_else(|| GRIMFORGE_RELEASES_PAGE.to_string());

    Ok(GitHubReleaseSummary {
        tag_name: raw.tag_name.trim().to_string(),
        version,
        title: raw
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| raw.tag_name.trim().to_string()),
        html_url,
        published_at: raw.published_at,
        notes_excerpt,
        asset_name: windows_asset.map(|a| a.name.clone()),
        asset_download_url: windows_asset.map(|a| a.browser_download_url.clone()),
        sha256_asset_url: sha_asset.map(|a| a.browser_download_url.clone()),
        sha256_hex: None,
        android_asset_name: android_asset.map(|a| a.name.clone()),
        android_asset_download_url: android_asset.map(|a| a.browser_download_url.clone()),
        android_sha256_asset_url: android_sha_asset.map(|a| a.browser_download_url.clone()),
        android_sha256_hex: None,
    })
}

/// Extracts a verified 64-character lowercase SHA-256 hex digest for `asset_name` from a
/// standard `SHA256SUMS.txt` manifest (`<64hex>  <filename>` or `<64hex> *<filename>`).
#[must_use]
pub fn parse_sha256_for_asset(manifest: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.trim().to_ascii_lowercase();
    if target.is_empty() {
        return None;
    }

    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let rest = parts.next()?;
        let filename = rest
            .trim_start_matches('*')
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(rest)
            .to_ascii_lowercase();
        if filename == target && is_valid_sha256_hex(hash) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Returns `true` if `s` is a valid 64-character hexadecimal SHA-256 digest.
#[must_use]
pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Evaluates whether a fetched release should show an update notification badge.
#[must_use]
pub fn evaluate_release_update(
    current_version: &str,
    latest: &GitHubReleaseSummary,
    skipped_version: Option<&str>,
) -> ReleaseUpdateDecision {
    if !is_newer_semver(&latest.version, current_version) {
        return ReleaseUpdateDecision::UpToDate;
    }
    if let Some(skipped) = skipped_version {
        let s_norm = skipped.trim().trim_start_matches(['v', 'V']);
        if s_norm.eq_ignore_ascii_case(&latest.version)
            || parse_semver(s_norm).is_some_and(|sv| parse_semver(&latest.version) == Some(sv))
        {
            return ReleaseUpdateDecision::Skipped(latest.version.clone());
        }
    }
    ReleaseUpdateDecision::UpdateAvailable(Box::new(latest.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parsing_and_comparison_work() {
        assert_eq!(parse_semver("v0.10.0"), Some((0, 10, 0)));
        assert_eq!(parse_semver("1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_semver("invalid"), None);
        assert!(is_newer_semver("v0.10.1", "0.10.0"));
        assert!(is_newer_semver("1.0.0", "0.10.9"));
        assert!(!is_newer_semver("0.10.0", "0.10.0"));
        assert!(!is_newer_semver("0.9.5", "0.10.0"));
    }

    #[test]
    fn parses_github_release_and_sha256_manifest() {
        let json = r#"{
            "tag_name": "v0.11.0",
            "name": "GrimForge v0.11.0",
            "html_url": "https://github.com/dannypratama/grimforge/releases/tag/v0.11.0",
            "published_at": "2026-12-30T10:00:00Z",
            "body": "Highlights:\n- Android support\n- Bug fixes",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "grimforge-headless-v0.11.0-windows-x64.zip",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/grimforge-headless-v0.11.0-windows-x64.zip"
                },
                {
                    "name": "grimforge-v0.11.0-windows-x64.zip",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/grimforge-v0.11.0-windows-x64.zip"
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/SHA256SUMS.txt"
                }
            ]
        }"#;

        let mut summary = parse_github_release_json(json).expect("valid release");
        assert_eq!(summary.version, "0.11.0");
        assert_eq!(
            summary.asset_name.as_deref(),
            Some("grimforge-v0.11.0-windows-x64.zip")
        );
        assert!(summary.sha256_asset_url.is_some());

        let manifest = "a".repeat(64) + "  grimforge-v0.11.0-windows-x64.zip\n";
        summary.sha256_hex =
            parse_sha256_for_asset(&manifest, summary.asset_name.as_deref().unwrap_or(""));
        assert_eq!(summary.sha256_hex.as_deref(), Some("a".repeat(64).as_str()));

        assert!(matches!(
            evaluate_release_update("0.10.0", &summary, None),
            ReleaseUpdateDecision::UpdateAvailable(_)
        ));
        assert_eq!(
            evaluate_release_update("0.10.0", &summary, Some("v0.11.0")),
            ReleaseUpdateDecision::Skipped("0.11.0".to_string())
        );
        assert_eq!(
            evaluate_release_update("0.11.0", &summary, None),
            ReleaseUpdateDecision::UpToDate
        );
    }

    #[test]
    fn parses_android_apk_and_android_sha256_assets() {
        let json = r#"{
            "tag_name": "v0.11.0",
            "name": "GrimForge v0.11.0",
            "html_url": "https://github.com/dannypratama/grimforge/releases/tag/v0.11.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "grimforge-headless-v0.11.0-windows-x64.zip",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/grimforge-headless-v0.11.0-windows-x64.zip"
                },
                {
                    "name": "grimforge-v0.11.0-windows-x64.zip",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/grimforge-v0.11.0-windows-x64.zip"
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/SHA256SUMS.txt"
                },
                {
                    "name": "grimforge-v0.11.0-android-arm64-v8a.apk",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/grimforge-v0.11.0-android-arm64-v8a.apk"
                },
                {
                    "name": "SHA256SUMS-android.txt",
                    "browser_download_url": "https://github.com/dannypratama/grimforge/releases/download/v0.11.0/SHA256SUMS-android.txt"
                }
            ]
        }"#;

        let mut summary = parse_github_release_json(json).expect("valid release");
        assert_eq!(
            summary.android_asset_name.as_deref(),
            Some("grimforge-v0.11.0-android-arm64-v8a.apk")
        );
        assert!(
            summary
                .android_sha256_asset_url
                .as_deref()
                .is_some_and(|u| u.ends_with("SHA256SUMS-android.txt"))
        );
        assert!(
            summary
                .sha256_asset_url
                .as_deref()
                .is_some_and(|u| u.ends_with("SHA256SUMS.txt"))
        );

        let android_manifest = "b".repeat(64) + "  grimforge-v0.11.0-android-arm64-v8a.apk\n";
        summary.android_sha256_hex = parse_sha256_for_asset(
            &android_manifest,
            summary.android_asset_name.as_deref().unwrap_or(""),
        );
        assert_eq!(
            summary.android_sha256_hex.as_deref(),
            Some("b".repeat(64).as_str())
        );
    }
}
