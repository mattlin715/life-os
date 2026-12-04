//! Founder-scoped completion of the failed synthetic lock-only initialization.
use super::*;
pub(super) const RECORD: &str = "v15-a-init-repair-20261205.jsonl";

pub(super) async fn complete_with_hook(
    controlled: &ControlledSyntheticRoot,
    _at: &str,
    _hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    // Baseline delegation: retain the existing refusal before adding completion.
    reopen_controlled_profile(controlled)
}
