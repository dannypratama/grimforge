//! Grimlite Ri application state and embedded host SWF extraction.

use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Grimlite-Ri")
}

/// Ensures the patched host SWF is written to the data directory and returns its path.
/// Uses `grimforge_ui::host_swf::prepare_patched_host_swf` to replace the legacy login title
/// cleanly at runtime without modifying upstream `host/` or `bot/`.
pub fn ensure_host_swf() -> PathBuf {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("grimlite.swf");
    let patched = grimforge_ui::host_swf::prepare_patched_host_swf(grimlite_bot::HOST_SWF);
    let up_to_date = std::fs::read(&path).is_ok_and(|b| b == patched);
    if !up_to_date {
        let _ = std::fs::write(&path, &patched);
    }
    path
}
