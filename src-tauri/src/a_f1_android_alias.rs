//! Native-context spelling of one OS-owned Android alias, never a new root.
//! No generic canonicalization, renderer paths, filesystem writes or DB opens.
use super::{root_path, APP};
use std::{fs, io, path::{Path, PathBuf}};
use std::os::unix::fs::MetadataExt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind { Directory, Symlink, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry { kind: Kind, uid: u32, gid: u32, mode: u32, device: u64, inode: u64 }
impl From<fs::Metadata> for Entry {
    fn from(m: fs::Metadata) -> Self {
        Self { kind: if m.file_type().is_symlink() { Kind::Symlink } else if m.is_dir() { Kind::Directory } else { Kind::Other }, uid: m.uid(), gid: m.gid(), mode: m.mode(), device: m.dev(), inode: m.ino() }
    }
}

pub(super) fn native_base(base: &Path) -> Result<PathBuf, String> {
    normalize_with(base, root_path::check(base, root_path::Stage::Base),
        |p| fs::symlink_metadata(p).map(Entry::from), |p| fs::read_link(p),
        |p| root_path::check(p, root_path::Stage::Base))
}

fn normalize_with(base: &Path, initial: Result<(), String>,
    mut metadata: impl FnMut(&Path) -> io::Result<Entry>,
    mut read_link: impl FnMut(&Path) -> io::Result<PathBuf>,
    mut strict: impl FnMut(&Path) -> Result<(), String>) -> Result<PathBuf, String> {
    if base.file_name() != Some(std::ffi::OsStr::new(APP)) {
        return Err("a_application_identity_preserved".into());
    }
    let original = match initial { Ok(()) => return Ok(base.into()), Err(e) => e };
    // Only a native AppHandle's exact primary-user OS spelling qualifies.
    // All other failures and namespaces retain their original rejection.
    if original != "a_root_path_preserved:b1_symlink" || base != Path::new("/data/user/0").join(APP) {
        return Err(original);
    }
    let first = verify_alias(base, &mut metadata, &mut read_link)?;
    strict(&first.path).map_err(|e| format!("a_android_system_alias_target:{e}"))?;
    let second = verify_alias(base, &mut metadata, &mut read_link)?;
    if first != second { return Err("a_android_system_alias_changed_preserved".into()); }
    Ok(first.path)
}

#[derive(Debug, PartialEq, Eq)]
struct VerifiedBase { path: PathBuf, facts: Vec<Entry> }

fn observe(metadata: &mut impl FnMut(&Path) -> io::Result<Entry>, path: &Path, tag: &str) -> Result<Entry, String> {
    metadata(path).map_err(|e| {
        let kind = match e.kind() { io::ErrorKind::PermissionDenied => "denied", io::ErrorKind::NotFound => "missing", _ => "io" };
        format!("a_android_system_alias_{tag}_{kind}")
    })
}

fn verify_alias(base: &Path, metadata: &mut impl FnMut(&Path) -> io::Result<Entry>,
    read_link: &mut impl FnMut(&Path) -> io::Result<PathBuf>) -> Result<VerifiedBase, String> {
    let mut facts = Vec::new();
    for (path, tag) in [("/data", "data"), ("/data/user", "user"), ("/data/data", "target_parent")] {
        let m = observe(metadata, Path::new(path), tag)?;
        // Root/system are already the authority behind native Android context.
        // World-writable or app/shell-writable system namespaces never qualify.
        if m.kind != Kind::Directory || !matches!(m.uid, 0 | 1000) || m.mode & 0o002 != 0
            || (m.mode & 0o020 != 0 && !matches!(m.gid, 0 | 1000)) {
            return Err(format!("a_android_system_alias_{tag}_shape_preserved"));
        }
        facts.push(m);
    }
    let link = observe(metadata, Path::new("/data/user/0"), "link")?;
    if link.kind != Kind::Symlink || !matches!(link.uid, 0 | 1000) {
        return Err("a_android_system_alias_link_shape_preserved".into());
    }
    let target = read_link(Path::new("/data/user/0")).map_err(|_| "a_android_system_alias_link_unreadable")?;
    if target != Path::new("/data/data") { return Err("a_android_system_alias_target_preserved".into()); }
    let physical = target.join(APP);
    let source = observe(metadata, base, "source")?;
    let resolved = observe(metadata, &physical, "target")?;
    if source.kind != Kind::Directory || source != resolved {
        return Err("a_android_system_alias_identity_preserved".into());
    }
    facts.extend([link, source, resolved]);
    Ok(VerifiedBase { path: physical, facts })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, cell::Cell};

    fn base() -> PathBuf { Path::new("/data/user/0").join(APP) }
    fn physical() -> PathBuf { Path::new("/data/data").join(APP) }
    fn entry(kind: Kind, uid: u32, gid: u32, mode: u32, inode: u64) -> Entry {
        Entry { kind, uid, gid, mode, device: 7, inode }
    }
    fn facts() -> BTreeMap<PathBuf, Entry> {
        let mut map = BTreeMap::new();
        for p in ["/data", "/data/user", "/data/data"] { map.insert(p.into(), entry(Kind::Directory, 1000, 1000, 0o771, 1)); }
        map.insert("/data/user/0".into(), entry(Kind::Symlink, 0, 0, 0o777, 2));
        let app = entry(Kind::Directory, 10234, 10234, 0o700, 123);
        map.insert(base(), app); map.insert(physical(), app); map
    }
    fn resolve(map: &BTreeMap<PathBuf, Entry>, link: &str) -> Result<PathBuf, String> {
        normalize_with(&base(), Err("a_root_path_preserved:b1_symlink".into()),
            |p| map.get(p).copied().ok_or_else(|| io::ErrorKind::NotFound.into()),
            |_| Ok(link.into()), |_| Ok(()))
    }

    #[test]
    fn qualified_os_alias_keeps_exact_same_directory_identity() {
        let map = facts(); assert_eq!(map[&base()], map[&physical()]);
        assert_eq!(resolve(&map, "/data/data").unwrap(), physical());
    }
    #[test]
    fn normal_strict_path_needs_no_alias_reads() {
        let p = Path::new("/native/private").join(APP);
        let result = normalize_with(&p, Ok(()), |_| panic!("no alias metadata"), |_| panic!("no alias link"), |_| panic!("already strict"));
        assert_eq!(result.unwrap(), p);
    }
    #[test]
    fn unknown_namespace_and_non_parent_rejection_never_normalize() {
        for (path, code) in [(Path::new("/other/0").join(APP), "a_root_path_preserved:b1_symlink"), (base(), "a_root_path_preserved:b0_symlink"), (base(), "a_root_path_preserved:b2_denied")] {
            assert!(normalize_with(&path, Err(code.into()), |_| panic!("must not read alias"), |_| panic!("must not read link"), |_| panic!("must not change root")).is_err());
        }
    }
    #[test]
    fn wrong_link_target_owner_or_system_permissions_refuse() {
        assert!(resolve(&facts(), "/other").is_err());
        assert!(resolve(&facts(), "../../data").is_err());
        for (path, replacement) in [("/data/user/0", entry(Kind::Symlink, 10234, 10234, 0o777, 2)), ("/data/user", entry(Kind::Directory, 1000, 1000, 0o777, 1)), ("/data", entry(Kind::Directory, 10234, 10234, 0o711, 1)), ("/data/data", entry(Kind::Directory, 1000, 2000, 0o771, 1))] {
            let mut map = facts(); map.insert(path.into(), replacement); assert!(resolve(&map, "/data/data").is_err());
        }
    }
    #[test]
    fn mismatched_inode_device_uid_or_app_symlink_refuse() {
        for changed in [Entry { inode: 999, ..facts()[&base()] }, Entry { device: 999, ..facts()[&base()] }, Entry { uid: 999, ..facts()[&base()] }, Entry { kind: Kind::Symlink, ..facts()[&base()] }] {
            let mut map=facts(); map.insert(physical(), changed); assert!(resolve(&map, "/data/data").is_err());
        }
    }
    #[test]
    fn unreadable_metadata_or_target_path_rejection_remain_fail_closed() {
        assert!(normalize_with(&base(), Err("a_root_path_preserved:b1_symlink".into()), |_| Err(io::ErrorKind::PermissionDenied.into()), |_| Ok("/data/data".into()), |_| Ok(())).is_err());
        let map=facts();
        assert!(normalize_with(&base(), Err("a_root_path_preserved:b1_symlink".into()), |p| Ok(map[p]), |_| Ok("/data/data".into()), |_| Err("a_root_path_preserved:b2_denied".into())).is_err());
    }
    #[test]
    fn namespace_change_between_checks_is_preserved() {
        let map=facts(); let calls=Cell::new(0);
        let result=normalize_with(&base(), Err("a_root_path_preserved:b1_symlink".into()), |p| Ok(map[p]), |_| { let n=calls.get();calls.set(n+1);Ok(if n==0 {"/data/data"}else{"/changed"}.into()) }, |_| Ok(()));
        assert!(result.is_err());
    }
    #[test]
    fn directory_identity_change_between_proofs_is_preserved() {
        let map=facts(); let generation=Cell::new(0);
        let result=normalize_with(&base(), Err("a_root_path_preserved:b1_symlink".into()), |p| {
            let mut e=map[p]; if p==base() || p==physical() { e.inode+=generation.get(); } Ok(e)
        }, |_| Ok("/data/data".into()), |_| {generation.set(1);Ok(())});
        assert_eq!(result.unwrap_err(), "a_android_system_alias_changed_preserved");
    }
    #[test]
    fn arbitrary_private_alias_and_private_child_link_stay_rejected() {
        use std::os::unix::fs::symlink;
        let root=std::env::temp_dir().join(format!("af1-alias-{}", std::process::id()));
        fs::create_dir_all(root.join("real").join(APP)).unwrap();
        symlink(root.join("real"), root.join("alias")).unwrap();
        assert_eq!(native_base(&root.join("alias").join(APP)).unwrap_err(), "a_root_path_preserved:b1_symlink");
        let app=native_base(&root.join("real").join(APP)).unwrap();
        fs::create_dir(root.join("unrelated")).unwrap();
        fs::write(root.join("unrelated/marker"), b"preserve synthetic bytes").unwrap();
        symlink(root.join("unrelated"), app.join("v15-a")).unwrap();
        assert_eq!(root_path::check(&app.join("v15-a"), root_path::Stage::Reopen).unwrap_err(), "a_root_path_preserved:r0_symlink");
        assert_eq!(fs::read(root.join("unrelated/marker")).unwrap(), b"preserve synthetic bytes");
        fs::remove_dir_all(root).unwrap();
    }
}
