//! Red regression seam: delegate the unchanged vc9 entry until fresh is wired.
use super::*;

pub(super) async fn entry_with_hook(
    control: &ControlledSyntheticRoot,
    at: &str,
    _hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    pending_finish::entry(control, at).await
}
