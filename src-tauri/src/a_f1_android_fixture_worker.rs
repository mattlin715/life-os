//! Test-owned worker preparation only; never a product IPC/admission path.
use super::*;

pub(super) fn case_names(scope: &str) -> Option<&'static [&'static str]> {
    match scope {
        "all" => Some(&["R01", "R02", "R03", "R04", "R05_OS", "R05_SQLITE", "R06_FK", "R06_PROJECTION", "R06_RECEIPT", "R06_GRAPH", "R07_MIXED", "R07_RACE", "B1_OWNER", "B1_RECEIPT", "B1_PENDING"]),
        "remaining" => Some(&["R07_RACE", "B1_OWNER", "B1_RECEIPT", "B1_PENDING"]),
        _ => None,
    }
}
pub(super) fn profile(root: &Path, mode: &str) -> Result<Option<SyntheticProfile>, MigrationError> {
    // Only the fixed negative producer races the reader's cooperative OS lock.
    // It receives this test package's fresh fixture root, never a product handle.
    // The actual reader still performs its complete normal admission and refuses.
    if mode == "raw_hot_race" { return Ok(None); }
    reopen_controlled_profile(&ControlledSyntheticRoot { root: root.into() }).map(Some)
}
