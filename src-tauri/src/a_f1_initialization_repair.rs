//! One Founder-authorized lock-only completion. Not general R1 or DB repair.
use super::*;

// Sibling evidence never becomes profile provenance. Its presence only denies
// another completion attempt; ordinary complete-profile admission is unchanged.
pub(super) const RECORD: &str = "v15-a-init-repair-20261205.jsonl";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Facts {
    device: u64,
    inode: u64,
    uid: u32,
    gid: u32,
    mode: u32,
    links: u64,
    bytes: u64,
    regular: bool,
    directory: bool,
    symlink: bool,
}
impl Facts {
    fn of(m: &fs::Metadata) -> Self {
        Self { device:m.dev(), inode:m.ino(), uid:m.uid(), gid:m.gid(),
            mode:m.mode(), links:m.nlink(), bytes:m.len(), regular:m.is_file(),
            directory:m.is_dir(), symlink:m.file_type().is_symlink() }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Before { base: Facts, root: Facts, lock: Facts }

fn shape(before: &Before) -> Result<(), MigrationError> {
    let b=&before.base;let r=&before.root;let l=&before.lock;
    if !b.directory || b.symlink || b.mode & 0o002 != 0
        || !r.directory || r.symlink || r.mode & 0o7777 != 0o700
        || r.uid != b.uid || r.gid != b.gid
        || !l.regular || l.symlink || l.links != 1 || l.bytes != 0
        || l.mode & 0o7777 != 0o600 || l.uid != r.uid || l.gid != r.gid
        || l.device != r.device
    { return Err(fail("a_init_repair_shape_preserved")); }
    Ok(())
}
fn inspect(control: &ControlledSyntheticRoot) -> Result<Before, MigrationError> {
    let root=&control.root;
    if root.file_name()!=Some(std::ffi::OsStr::new("v15-a")) {
        return Err(fail("a_init_repair_shape_preserved"));
    }
    root_path::check(root,root_path::Stage::Initialize).map_err(|s|fail(&s))?;
    // Two entries suffice to reject any non-lock content, without unbounded IO
    // or lossy filename normalization. A sole lock must exhaust this iterator.
    let names=fs::read_dir(root).map_err(io_fail)?.take(2)
        .map(|e|e.map(|e|e.file_name())).collect::<Result<Vec<_>,_>>().map_err(io_fail)?;
    if names != vec![std::ffi::OsString::from(LOCK)] {
        return Err(fail("a_init_repair_contents_preserved"));
    }
    let before=Before {
        base:Facts::of(&fs::symlink_metadata(root.parent().ok_or_else(||fail("a_init_repair_shape_preserved"))?).map_err(io_fail)?),
        root:Facts::of(&fs::symlink_metadata(root).map_err(io_fail)?),
        lock:Facts::of(&fs::symlink_metadata(root.join(LOCK)).map_err(io_fail)?),
    };
    shape(&before)?;Ok(before)
}
fn same(control:&ControlledSyntheticRoot, before:&Before, lock:&File) -> Result<(),MigrationError> {
    let now=inspect(control)?;
    let mut expected=before.clone();
    // The sibling intent itself changes the base directory's size; its other
    // children are not profile contents. Keep its identity/owner/mode checks.
    expected.base.bytes=now.base.bytes;expected.base.links=now.base.links;
    if now!=expected || Facts::of(&lock.metadata().map_err(io_fail)?)!=before.lock {
        return Err(fail("a_init_repair_identity_preserved"));
    }
    Ok(())
}
fn append(file:&mut File, value:Value) -> Result<(),MigrationError> {
    let mut bytes=serde_json::to_vec(&value).map_err(|_|fail("a_init_repair_evidence_preserved"))?;
    bytes.push(b'\n');file.write_all(&bytes).map_err(io_fail)?;file.sync_all().map_err(io_fail)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub(super) async fn complete_with_hook(
    controlled: &ControlledSyntheticRoot,
    at: &str,
    mut hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    if !time_ok(at) || sha256_hex(DDL.as_bytes())!=DDL_HASH {return Err(fail("a_initialization_input"));}
    let before=inspect(controlled)?;
    let evidence=controlled.root.parent().unwrap().join(RECORD);
    match fs::symlink_metadata(&evidence) {
        Ok(_)=>return Err(fail("a_init_repair_already_attempted_preserved")),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
        Err(e)=>return Err(io_fail(e)),
    }
    hook("repair_before_lock")?;
    // Linux/Android O_NOFOLLOW=0400000, O_NONBLOCK=04000 from locked NDK headers.
    // Never create/truncate the original lock or block on a replaced FIFO/link.
    let lock=Arc::new(OpenOptions::new().read(true).write(true)
        .custom_flags(0o400000|0o4000).open(controlled.root.join(LOCK)).map_err(io_fail)?);
    file_lock::try_lock(&lock).map_err(|e|fail(file_lock::code(e)))?;
    hook("repair_locked")?;same(controlled,&before,&lock)?;
    let mut bytes=Vec::new();(&*lock).take(1).read_to_end(&mut bytes).map_err(io_fail)?;
    if !bytes.is_empty() {return Err(fail("a_init_repair_shape_preserved"));}
    // create_new means even an unknown/incomplete prior record denies retries.
    // Preserve intent + original zero bytes/hash/metadata before any DB write.
    let mut record=fresh_file(&evidence)?;
    append(&mut record,json!({"format":"life-os/a-lock-only-completion-20261205/1",
        "stage":"intent","at":at,"application_id":APP,"root_leaf":"v15-a",
        "before":before,"lock":before.lock,"lock_content_hex":"",
        "lock_sha256":sha256_hex(&bytes),"authority":"Founder in-session 2026-12-05; fixed candidate evidence",
        "scope":"complete only the original empty-lock initialization; no DB or receipt recovery"}))?;
    File::open(controlled.root.parent().unwrap()).map_err(io_fail)?.sync_all().map_err(io_fail)?;
    let result=async {
        hook("repair_recorded")?;
        same(controlled,&before,&lock)?;
        hook("repair_before_initialize")?;
        same(controlled,&before,&lock)?;
        initialize_held(&controlled.root,at,lock.clone(),&mut hook).await
    }.await;
    match result {
        Ok(profile)=>{
            append(&mut record,json!({"stage":"published","at":at,"profile_id":profile.receipt.profile_id,
                "original_lock_device":before.lock.device,"original_lock_inode":before.lock.inode}))?;
            Ok(profile)
        }
        Err(e)=>{
            // Record the bounded native error if possible, retain every byte on
            // failure. The durable intent already forbids another attempt.
            let _=append(&mut record,json!({"stage":"stopped","code":e.code}));
            Err(e)
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(super) async fn complete_with_hook(
    _controlled: &ControlledSyntheticRoot,
    _at: &str,
    _hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    Err(fail("a_init_repair_platform_preserved"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_repair_owner_and_identity_metadata_are_required() {
        let base=tempfile::tempdir().unwrap();
        fs::set_permissions(base.path(),fs::Permissions::from_mode(0o700)).unwrap();
        let root=base.path().join("v15-a");
        fs::create_dir(&root).unwrap();fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
        drop(fresh_file(&root.join(LOCK)).unwrap());
        let before=inspect(&ControlledSyntheticRoot::fixture_native_context(&root)).unwrap();
        for kind in ["root-uid","root-gid","lock-uid","lock-gid","device","mode","links","length"] {
            let mut bad=before.clone();
            match kind {
                "root-uid"=>bad.root.uid^=1,"root-gid"=>bad.root.gid^=1,
                "lock-uid"=>bad.lock.uid^=1,"lock-gid"=>bad.lock.gid^=1,
                "device"=>bad.lock.device^=1,"mode"=>bad.lock.mode|=0o040,
                "links"=>bad.lock.links=2,"length"=>bad.lock.bytes=1,_=>unreachable!(),
            }
            assert!(shape(&bad).is_err(),"metadata predicate {kind}");
        }
    }
}
