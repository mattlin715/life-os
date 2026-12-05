//! This operation is limited to the separately authorized existing pending pair.
use super::*;
pub(super) const DIRECTORY:&str="v15-a-publish-finish-20261206";
pub(super) async fn complete_with_hook(control:&ControlledSyntheticRoot,_at:&str,_hook:impl FnMut(&str)->Result<(),MigrationError>)->Result<SyntheticProfile,MigrationError>{
    // Baseline delegates to the actual prior blocked-publication predicate.
    reopen_controlled_profile(control)
}
