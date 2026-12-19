//! The existing no-symlink ancestor check, with bounded diagnostic identifiers.
//! No canonicalization, fallback path, permissions change, file writes or SQLite.
use std::{fs, io, path::Path};

#[derive(Clone, Copy)]
pub(super) enum Stage { Base, Initialize, Reopen, Preflight }

impl Stage {
    fn tag(self) -> &'static str {
        match self { Self::Base => "b", Self::Initialize => "i", Self::Reopen => "r", Self::Preflight => "p" }
    }
}

pub(super) fn check(root: &Path, stage: Stage) -> Result<(), String> {
    check_with(root, stage, |path| fs::symlink_metadata(path))
}

fn check_with(root: &Path, stage: Stage, mut probe: impl FnMut(&Path) -> io::Result<fs::Metadata>) -> Result<(), String> {
    let reject = |hop: usize, kind: &str| format!("a_root_path_preserved:{}{hop}_{kind}", stage.tag());
    if !root.is_absolute() { return Err(reject(0, "relative")); }
    for (hop, path) in root.ancestors().enumerate() {
        let kind = match probe(path) {
            Ok(m) if m.file_type().is_symlink() => "symlink",
            Ok(m) if !m.is_dir() => "not_dir",
            Ok(_) => continue,
            Err(e) => match e.kind() {
                io::ErrorKind::PermissionDenied => "denied",
                io::ErrorKind::NotFound => "missing",
                _ => "io",
            },
        };
        return Err(reject(hop, kind));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, os::unix::fs::symlink};

    fn legacy(root: &Path) -> bool {
        !root.is_absolute() || root.ancestors().any(|p| fs::symlink_metadata(p)
            .map(|m| !m.is_dir() || m.file_type().is_symlink()).unwrap_or(true))
    }

    #[test]
    fn same_acceptance_and_rejection_as_original_predicate() {
        let root = std::env::temp_dir().join(format!("af1-path-check-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("dir")).unwrap();
        fs::create_dir(root.join("dir/child")).unwrap();
        fs::write(root.join("file"), b"synthetic fixture").unwrap();
        symlink(root.join("dir"), root.join("alias")).unwrap();
        let paths = [root.clone(), root.join("dir"), root.join("file"), root.join("missing"), root.join("alias"), root.join("alias/child"), Path::new("relative").to_path_buf()];
        for path in paths {
            assert_eq!(check(&path, Stage::Base).is_err(), legacy(&path), "{path:?}");
        }
        assert_eq!(check(&root.join("alias"), Stage::Base).unwrap_err(), "a_root_path_preserved:b0_symlink");
        assert_eq!(check(&root.join("alias/child"), Stage::Base).unwrap_err(), "a_root_path_preserved:b1_symlink");
        assert_eq!(check(&root.join("file"), Stage::Reopen).unwrap_err(), "a_root_path_preserved:r0_not_dir");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn denied_ancestor_is_preserved_and_stops_at_the_same_probe() {
        let root = Path::new("/synthetic/private/app");
        let metadata = fs::symlink_metadata(std::env::temp_dir()).unwrap();
        let calls = Cell::new(0);
        let result = check_with(root, Stage::Base, |_| {
            let n = calls.get(); calls.set(n + 1);
            if n == 2 { Err(io::Error::from(io::ErrorKind::PermissionDenied)) } else { Ok(metadata.clone()) }
        });
        assert_eq!(result.unwrap_err(), "a_root_path_preserved:b2_denied");
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn relative_path_never_probes_filesystem() {
        let result = check_with(Path::new("private"), Stage::Initialize, |_| panic!("must not probe"));
        assert_eq!(result.unwrap_err(), "a_root_path_preserved:i0_relative");
    }

    #[test]
    fn diagnostics_never_include_path_or_os_error_message() {
        let result = check_with(Path::new("/synthetic/private/content"), Stage::Preflight,
            |_| Err(io::Error::other("private content and platform error")));
        assert_eq!(result.unwrap_err(), "a_root_path_preserved:p0_io");
    }
}
