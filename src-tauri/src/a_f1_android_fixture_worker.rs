//! Test-owned worker preparation only; never a product IPC/admission path.
use super::*;
pub(super) fn profile(root: &Path, mode: &str) -> Result<Option<SyntheticProfile>, MigrationError> {
    // Only the fixed negative producer races the reader's cooperative OS lock.
    // It receives this test package's fresh fixture root, never a product handle.
    // The actual reader still performs its complete normal admission and refuses.
    if mode == "raw_hot_race" { return Ok(None); }
    reopen_controlled_profile(&ControlledSyntheticRoot { root: root.into() }).map(Some)
}
