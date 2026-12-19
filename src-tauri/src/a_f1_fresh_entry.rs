//! Fixed native root: fresh only when genuinely blank; no partial-state retry.
use super::*;
use std::os::unix::fs::DirBuilderExt;

type DirectoryIdentity = (u64, u64, u32, u32, u32);
fn directory(path: &Path) -> Result<DirectoryIdentity, MigrationError> {
    let m = fs::symlink_metadata(path).map_err(io_fail)?;
    if m.file_type().is_symlink() || !m.is_dir() || m.mode() & 0o7777 != 0o700 {
        return Err(fail("a_fresh_root_preserved"));
    }
    Ok((m.dev(), m.ino(), m.uid(), m.gid(), m.mode()))
}
fn no_history(base: &Path) -> Result<(), MigrationError> {
    for name in [init_repair::RECORD, pending_finish::DIRECTORY] {
        match fs::symlink_metadata(base.join(name)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_fail(e)),
            Ok(_) => return Err(fail("a_fresh_history_preserved")),
        }
    }
    Ok(())
}
fn same_base(base: &Path, expected: DirectoryIdentity) -> Result<(), MigrationError> {
    root_path::check(base, root_path::Stage::Base).map_err(|code| fail(&code))?;
    if directory(base)? != expected {
        return Err(fail("a_fresh_identity_preserved"));
    }
    Ok(())
}

pub(super) async fn entry_with_hook(
    control: &ControlledSyntheticRoot,
    at: &str,
    hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    entry_using(control, at, hook, android_publish::Publisher::system).await
}
async fn entry_using(
    control: &ControlledSyntheticRoot,
    at: &str,
    mut hook: impl FnMut(&str) -> Result<(), MigrationError>,
    platform: impl FnOnce() -> Result<android_publish::Publisher, MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    if !time_ok(at) {
        return Err(fail("a_initialization_input"));
    }
    let base = control
        .root
        .parent()
        .ok_or_else(|| fail("a_fresh_root_preserved"))?;
    if control.root.file_name() != Some(std::ffi::OsStr::new("v15-a")) {
        return Err(fail("a_fresh_root_preserved"));
    }
    root_path::check(base, root_path::Stage::Base).map_err(|code| fail(&code))?;
    let base_identity = directory(base)?;
    let missing = match fs::symlink_metadata(&control.root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(e) => return Err(io_fail(e)),
        Ok(m) => {
            if !m.is_dir() || m.file_type().is_symlink() {
                return pending_finish::entry(control, at).await;
            }
            // Any content routes only to the unchanged, bounded old entry.
            // In particular: never call bootstrap_controlled's sole-lock repair.
            if fs::read_dir(&control.root)
                .map_err(io_fail)?
                .next()
                .is_some()
            {
                return pending_finish::entry(control, at).await;
            }
            false
        }
    };
    no_history(base)?;
    // Resolve support before creating a root/lock/DB. Actual no-replace moves
    // still fail closed on unsupported filesystems; pending bytes are preserved.
    let publication = InitialPublication::Native(platform()?);
    if missing {
        hook("before_root_create")?;
        same_base(base, base_identity)?;
        no_history(base)?;
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&control.root)
            .map_err(io_fail)?;
    }
    let identity = directory(&control.root)?;
    if identity.0 != base_identity.0
        || identity.2 != base_identity.2
        || identity.3 != base_identity.3
    {
        return Err(fail("a_fresh_identity_preserved"));
    }
    let unchanged = || -> Result<(), MigrationError> {
        same_base(base, base_identity)?;
        no_history(base)?;
        root_path::check(&control.root, root_path::Stage::Initialize)
            .map_err(|code| fail(&code))?;
        if directory(&control.root)? != identity {
            return Err(fail("a_fresh_identity_preserved"));
        }
        Ok(())
    };
    if missing {
        hook("after_root_create")?;
        unchanged()?;
    }
    hook("before_initialize")?;
    unchanged()?;
    if fs::read_dir(&control.root)
        .map_err(io_fail)?
        .next()
        .is_some()
    {
        return Err(fail("blocked_publication_preserved"));
    }
    let profile = initialize_using(
        &control.root,
        at,
        |point| {
            unchanged()?;
            hook(point)?;
            unchanged()
        },
        publication,
    )
    .await?;
    unchanged()?;
    preflight(&profile)?;
    Ok(profile)
}

#[cfg(test)]
pub(super) async fn unsupported_fixture(
    control: &ControlledSyntheticRoot,
    at: &str,
) -> Result<SyntheticProfile, MigrationError> {
    entry_using(
        control,
        at,
        |_| panic!("unsupported must not create anything"),
        || Err(fail("a_publish_preserved:platform_unavailable")),
    )
    .await
}
