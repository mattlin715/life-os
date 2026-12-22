//! One native-context publication of the already prepared pair, never initialization.
use super::*;
use sha2::{Digest, Sha256};
use std::os::unix::fs::DirBuilderExt;
const PDB: &str = ".v15-a-init.pending.db";
const PR: &str = ".v15-a-init.pending.receipt.json";
pub(super) const DIRECTORY: &str = "v15-a-publish-finish-20261206";
const LOG: &str = "operation.jsonl";
const FORMAT_OP: &str = "life-os/a-pending-publication-20261206/1";
const DB_CAP: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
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
impl Meta {
    fn of(m: &fs::Metadata) -> Self {
        Self {
            device: m.dev(),
            inode: m.ino(),
            uid: m.uid(),
            gid: m.gid(),
            mode: m.mode(),
            links: m.nlink(),
            bytes: m.len(),
            regular: m.is_file(),
            directory: m.is_dir(),
            symlink: m.file_type().is_symlink(),
        }
    }
    fn same_dir(&self, m: &Self) -> bool {
        self.device == m.device
            && self.inode == m.inode
            && self.uid == m.uid
            && self.gid == m.gid
            && self.mode == m.mode
            && self.directory == m.directory
            && self.symlink == m.symlink
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frozen {
    meta: Meta,
    sha256: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Before {
    root: Meta,
    lock: Frozen,
    db: Frozen,
    receipt: Frozen,
    old_record: Frozen,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OldBefore {
    base: Meta,
    root: Meta,
    lock: Meta,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Intent {
    format: String,
    stage: String,
    at: String,
    application_id: String,
    root_leaf: String,
    before: OldBefore,
    lock: Meta,
    lock_content_hex: String,
    lock_sha256: String,
    authority: String,
    scope: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stopped {
    stage: String,
    code: String,
}
fn stop(tag: &str) -> MigrationError {
    fail(&format!("a_publish_preserved:{tag}"))
}
fn err(tag: &str, e: std::io::Error) -> MigrationError {
    android_publish::io(tag, e)
}
fn metadata(path: &Path, stage: &str) -> Result<Meta, MigrationError> {
    fs::symlink_metadata(path)
        .map(|m| Meta::of(&m))
        .map_err(|e| err(stage, e))
}
fn dir(root: &Path) -> Result<Meta, MigrationError> {
    root_path::check(root, root_path::Stage::Preflight).map_err(|s| fail(&s))?;
    if root.file_name() != Some(std::ffi::OsStr::new(LEAF)) {
        return Err(stop("root_identity"));
    }
    let m = metadata(root, "root_meta")?;
    let base = metadata(
        root.parent().ok_or_else(|| stop("root_identity"))?,
        "base_meta",
    )?;
    if !m.directory
        || m.symlink
        || m.mode & 0o7777 != 0o700
        || !base.directory
        || base.symlink
        || base.mode & 0o002 != 0
        || m.uid != base.uid
        || m.gid != base.gid
    {
        return Err(stop("root_identity"));
    }
    Ok(m)
}
fn names(root: &Path, expected: &[&str]) -> Result<(), MigrationError> {
    let actual = fs::read_dir(root)
        .map_err(|e| err("inventory", e))?
        .take(expected.len() + 1)
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(|e| err("inventory", e))?;
    let wanted = expected
        .iter()
        .map(|s| std::ffi::OsString::from(*s))
        .collect::<BTreeSet<_>>();
    if actual != wanted {
        return Err(stop("contents"));
    }
    Ok(())
}
fn read(path: &Path, root: &Meta, cap: u64, stage: &str) -> Result<File, MigrationError> {
    let m = metadata(path, stage)?;
    if !m.regular
        || m.symlink
        || m.links != 1
        || m.mode & 0o7777 != 0o600
        || m.uid != root.uid
        || m.gid != root.gid
        || m.device != root.device
        || m.bytes > cap
    {
        return Err(stop("file_shape"));
    }
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(0o400000 | 0o4000)
        .open(path)
        .map_err(|e| err(stage, e))?;
    if Meta::of(&f.metadata().map_err(|e| err(stage, e))?) != m {
        return Err(stop("identity_changed"));
    }
    Ok(f)
}
fn frozen(path: &Path, root: &Meta, cap: u64, stage: &str) -> Result<Frozen, MigrationError> {
    let mut f = read(path, root, cap, stage)?;
    let before = Meta::of(&f.metadata().map_err(|e| err(stage, e))?);
    let mut digest = Sha256::new();
    let mut n = 0u64;
    let mut bytes = [0; 65536];
    loop {
        let k = f.read(&mut bytes).map_err(|e| err(stage, e))?;
        if k == 0 {
            break;
        }
        n += k as u64;
        if n > cap {
            return Err(stop("file_size"));
        }
        digest.update(&bytes[..k]);
    }
    if n != before.bytes
        || metadata(path, stage)? != before
        || Meta::of(&f.metadata().map_err(|e| err(stage, e))?) != before
    {
        return Err(stop("identity_changed"));
    }
    Ok(Frozen {
        meta: before,
        sha256: digest
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    })
}
fn small(path: &Path, root: &Meta, cap: u64, stage: &str) -> Result<Vec<u8>, MigrationError> {
    let f = read(path, root, cap, stage)?;
    let before = Meta::of(&f.metadata().map_err(|e| err(stage, e))?);
    let mut bytes = Vec::new();
    (&f).take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| err(stage, e))?;
    if bytes.len() as u64 != before.bytes || metadata(path, stage)? != before {
        return Err(stop("identity_changed"));
    }
    Ok(bytes)
}
fn capture(control: &ControlledSyntheticRoot) -> Result<Before, MigrationError> {
    let root = dir(&control.root)?;
    names(&control.root, &[LOCK, PDB, PR])?;
    Ok(Before {
        lock: frozen(&control.root.join(LOCK), &root, 0, "lock_read")?,
        db: frozen(&control.root.join(PDB), &root, DB_CAP, "db_hash")?,
        receipt: frozen(&control.root.join(PR), &root, 16384, "receipt_hash")?,
        old_record: frozen(
            &control.root.parent().unwrap().join(init_repair::RECORD),
            &root,
            16384,
            "old_record_hash",
        )?,
        root,
    })
}
fn unchanged(control: &ControlledSyntheticRoot, b: &Before) -> Result<(), MigrationError> {
    let n = capture(control)?;
    if !b.root.same_dir(&n.root)
        || b.lock != n.lock
        || b.db != n.db
        || b.receipt != n.receipt
        || b.old_record != n.old_record
    {
        return Err(stop("identity_changed"));
    }
    Ok(())
}
fn qualify(control: &ControlledSyntheticRoot, b: &Before) -> Result<FreshReceipt, MigrationError> {
    let old = small(
        &control.root.parent().unwrap().join(init_repair::RECORD),
        &b.root,
        16384,
        "old_record_read",
    )?;
    let text = std::str::from_utf8(&old).map_err(|_| stop("old_record"))?;
    let lines = text.lines().collect::<Vec<_>>();
    if lines.len() != 2 || !text.ends_with('\n') {
        return Err(stop("old_record"));
    }
    let first: Intent = serde_json::from_str(lines[0]).map_err(|_| stop("old_record"))?;
    let last: Stopped = serde_json::from_str(lines[1]).map_err(|_| stop("old_record"))?;
    let base = metadata(control.root.parent().unwrap(), "base_meta")?;
    if first.format != "life-os/a-lock-only-completion-20261205/1"
        || first.stage != "intent"
        || first.application_id != APP
        || first.root_leaf != LEAF
        || !time_ok(&first.at)
        || first.lock != b.lock.meta
        || first.before.lock != first.lock
        || !first.before.root.same_dir(&b.root)
        || !first.before.base.same_dir(&base)
        || first.lock_content_hex != ""
        || first.lock_sha256 != sha256_hex(b"")
        || first.authority != "Founder in-session 2026-12-05; fixed candidate evidence"
        || first.scope
            != "complete only the original empty-lock initialization; no DB or receipt recovery"
        || last.stage != "stopped"
        || last.code != "a_io_preserved"
    {
        return Err(stop("old_record"));
    }
    let receipt: FreshReceipt = serde_json::from_slice(&small(
        &control.root.join(PR),
        &b.root,
        16384,
        "receipt_read",
    )?)
    .map_err(|_| stop("receipt"))?;
    if receipt.format != FORMAT
        || receipt.contract_id != CONTRACT
        || receipt.application_id != APP
        || receipt.schema_version != VERSION
        || !id_ok(&receipt.profile_id, "")
        || receipt.initialized_at != first.at
        || receipt.ddl_digest != DDL_HASH
        || receipt.object_manifest_digest != OBJECT_HASH
        || receipt.empty_data_manifest_digest != empty_digest()
    {
        return Err(stop("receipt"));
    }
    let f = read(&control.root.join(PDB), &b.root, DB_CAP, "header_read")?;
    let mut header = [0u8; 100];
    (&f).read_exact(&mut header)
        .map_err(|e| err("header_read", e))?;
    let page = u16::from_be_bytes([header[16], header[17]]);
    if &header[..16] != b"SQLite format 3\0"
        || !matches!(page, 1 | 512 | 1024 | 2048 | 4096 | 8192 | 16384 | 32768)
        || header[18] != 1
        || header[19] != 1
        || u32::from_be_bytes(header[60..64].try_into().unwrap()) != VERSION as u32
    {
        return Err(stop("header"));
    }
    Ok(receipt)
}
fn new_file(path: &Path, stage: &str) -> Result<File, MigrationError> {
    OpenOptions::new()
        .write(true)
        .read(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| err(stage, e))
}
fn append(f: &mut File, value: Value) -> Result<(), MigrationError> {
    let mut bytes = serde_json::to_vec(&value).map_err(|_| stop("record_encode"))?;
    bytes.push(b'\n');
    f.write_all(&bytes).map_err(|e| err("record_write", e))?;
    f.sync_all().map_err(|e| err("record_sync", e))
}
fn sync(path: &Path, stage: &str) -> Result<(), MigrationError> {
    File::open(path)
        .map_err(|e| err(stage, e))?
        .sync_all()
        .map_err(|e| err(stage, e))
}
fn copy_original(
    source: &Path,
    target: &Path,
    root: &Meta,
    expected: &Frozen,
    cap: u64,
) -> Result<(), MigrationError> {
    let mut input = read(source, root, cap, "copy_read")?;
    let mut output = new_file(target, "copy_create")?;
    std::io::copy(&mut input, &mut output).map_err(|e| err("copy_write", e))?;
    output.sync_all().map_err(|e| err("copy_sync", e))?;
    if frozen(source, root, cap, "copy_source_hash")? != *expected
        || frozen(target, root, cap, "copy_target_hash")?.sha256 != expected.sha256
    {
        return Err(stop("copy_changed"));
    }
    Ok(())
}
fn finished(control: &ControlledSyntheticRoot) -> Result<bool, MigrationError> {
    let op = control
        .root
        .parent()
        .ok_or_else(|| stop("root_identity"))?
        .join(DIRECTORY);
    match fs::symlink_metadata(&op) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(err("attempt_meta", e)),
        Ok(_) => {}
    }
    let r = dir(&control.root)?;
    let om = metadata(&op, "attempt_meta")?;
    if !om.directory
        || om.symlink
        || om.uid != r.uid
        || om.gid != r.gid
        || om.mode & 0o7777 != 0o700
    {
        return Err(stop("attempt_unfinished"));
    }
    names(
        &op,
        &[
            LOG,
            "probe-to",
            "probe-collision",
            "original-db.bytes",
            "original-receipt.bytes",
            "original-attempt.bytes",
        ],
    )
    .map_err(|_| stop("attempt_unfinished"))?;
    let raw = small(&op.join(LOG), &r, 65536, "attempt_read")?;
    let text = std::str::from_utf8(&raw).map_err(|_| stop("attempt_unfinished"))?;
    let rows = text
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| stop("attempt_unfinished"))?;
    let stages = [
        "intent",
        "platform_verified",
        "originals_preserved",
        "verified",
        "db_published",
        "receipt_published",
        "completed",
    ];
    if !text.ends_with('\n')
        || rows.len() != stages.len()
        || rows.iter().zip(stages).any(|(r, s)| r["stage"] != s)
        || rows[0]["format"] != FORMAT_OP
        || rows[0]["application_id"] != APP
    {
        return Err(stop("attempt_unfinished"));
    }
    if rows[0]["scope"]
        != "only existing stopped pending publication; no initialization or mutation replay"
        || !rows[0]["at"].as_str().is_some_and(time_ok)
    {
        return Err(stop("attempt_unfinished"));
    }
    let before: Before = serde_json::from_value(rows[0]["before"].clone())
        .map_err(|_| stop("attempt_unfinished"))?;
    if !before.root.same_dir(&r)
        || rows[1]["atomic_noreplace"] != true
        || rows[2]["db_sha256"] != before.db.sha256
        || rows[2]["receipt_sha256"] != before.receipt.sha256
        || rows[2]["old_record_sha256"] != before.old_record.sha256
        || rows[3]["s3"] != true
        || rows[3]["all_business_tables_empty"] != true
        || rows[3]["sqlite_connection_attempts"] != 1
        || rows[3]["db_sha256"] != before.db.sha256
        || rows[4]["sha256"] != before.db.sha256
        || rows[5]["sha256"] != before.receipt.sha256
    {
        return Err(stop("attempt_evidence_changed"));
    }
    let expected_tables = A_TABLES
        .iter()
        .copied()
        .chain(SOURCE_TABLE_MANIFESTS.iter().map(|s| s.name))
        .chain(TARGET_TABLE_MANIFESTS.iter().map(|s| s.name))
        .collect::<BTreeSet<_>>();
    let recorded = rows[3]["business_row_counts"]
        .as_object()
        .ok_or_else(|| stop("attempt_evidence_changed"))?;
    if recorded.keys().map(String::as_str).collect::<BTreeSet<_>>() != expected_tables
        || recorded.values().any(|v| v.as_i64() != Some(0))
    {
        return Err(stop("attempt_evidence_changed"));
    }
    let current_receipt: FreshReceipt = serde_json::from_slice(&small(
        &control.root.join(RECEIPT),
        &r,
        16384,
        "completed_receipt",
    )?)
    .map_err(|_| stop("attempt_evidence_changed"))?;
    if rows[6]["profile_id"] != current_receipt.profile_id
        || frozen(
            &control.root.join(RECEIPT),
            &r,
            16384,
            "completed_receipt_hash",
        )? != before.receipt
    {
        return Err(stop("attempt_evidence_changed"));
    }
    for (name, expected, cap) in [
        ("original-db.bytes", &before.db, DB_CAP),
        ("original-receipt.bytes", &before.receipt, 16384),
        ("original-attempt.bytes", &before.old_record, 16384),
    ] {
        if frozen(&op.join(name), &r, cap, "originals_verify")?.sha256 != expected.sha256 {
            return Err(stop("attempt_evidence_changed"));
        }
    }
    if frozen(
        &control.root.parent().unwrap().join(init_repair::RECORD),
        &r,
        16384,
        "old_record_verify",
    )? != before.old_record
        || frozen(&control.root.join(LOCK), &r, 0, "lock_verify")? != before.lock
        || rows[6]["db_sha256"] != before.db.sha256
        || rows[6]["receipt_sha256"] != before.receipt.sha256
        || rows[6]["old_record_sha256"] != before.old_record.sha256
        || small(&op.join("probe-to"), &r, 128, "probe_evidence")? != b"native-no-replace-source"
        || small(&op.join("probe-collision"), &r, 128, "probe_evidence")? != b"preserve-collision"
    {
        return Err(stop("attempt_evidence_changed"));
    }
    Ok(true)
}
pub(super) async fn entry(
    control: &ControlledSyntheticRoot,
    at: &str,
) -> Result<SyntheticProfile, MigrationError> {
    if finished(control)? {
        return reopen_controlled_profile(control);
    }
    match reopen_controlled_profile(control) {
        Ok(p) => Ok(p),
        Err(e) if e.code == "blocked_publication_or_sidecar_preserved" => {
            complete_with_hook(control, at, |_| Ok(())).await
        }
        Err(e) => Err(e),
    }
}
pub(super) async fn complete_with_hook(
    control: &ControlledSyntheticRoot,
    at: &str,
    hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    complete_using(control, at, android_publish::Publisher::system(), hook).await
}
async fn complete_using(
    control: &ControlledSyntheticRoot,
    at: &str,
    platform: Result<android_publish::Publisher, MigrationError>,
    mut hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    let publisher = platform?;
    if !time_ok(at) {
        return Err(stop("clock"));
    }
    let op = control
        .root
        .parent()
        .ok_or_else(|| stop("root_identity"))?
        .join(DIRECTORY);
    match fs::symlink_metadata(&op) {
        Ok(_) => return Err(stop("already_attempted")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(err("attempt_meta", e)),
    }
    let rm = dir(&control.root)?;
    names(&control.root, &[LOCK, PDB, PR])?;
    let lock = Arc::new(read(&control.root.join(LOCK), &rm, 0, "lock_open")?);
    file_lock::try_lock(&lock).map_err(|e| fail(file_lock::code(e)))?;
    let before = capture(control)?;
    if Meta::of(&lock.metadata().map_err(|e| err("lock_meta", e))?) != before.lock.meta {
        return Err(stop("identity_changed"));
    }
    let receipt = qualify(control, &before)?;
    unchanged(control, &before)?;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&op)
        .map_err(|e| err("attempt_create", e))?;
    let mut record = new_file(&op.join(LOG), "record_create")?;
    append(
        &mut record,
        json!({"format":FORMAT_OP,"stage":"intent","application_id":APP,"at":at,"before":before,"scope":"only existing stopped pending publication; no initialization or mutation replay"}),
    )?;
    sync(&op, "attempt_sync")?;
    sync(control.root.parent().unwrap(), "base_sync")?;
    let mut sqlite_connection_attempts = 0usize;
    let result=async{
        hook("before_platform_probe")?;publisher.probe(&op)?;append(&mut record,json!({"stage":"platform_verified","atomic_noreplace":true}))?;hook("after_platform_probe")?;
        copy_original(&control.root.join(PDB),&op.join("original-db.bytes"),&rm,&before.db,DB_CAP)?;
        copy_original(&control.root.join(PR),&op.join("original-receipt.bytes"),&rm,&before.receipt,16384)?;
        copy_original(&control.root.parent().unwrap().join(init_repair::RECORD),&op.join("original-attempt.bytes"),&rm,&before.old_record,16384)?;
        sync(&op,"originals_sync")?;append(&mut record,json!({"stage":"originals_preserved","db_sha256":before.db.sha256,"receipt_sha256":before.receipt.sha256,"old_record_sha256":before.old_record.sha256}))?;hook("after_preimages")?;
        unchanged(control,&before)?;hook("before_s3")?;
        sqlite_connection_attempts+=1;
        let mut c=open(&control.root.join(PDB),true).await?.bind_lock(&lock);
        verify_all(&mut c,&receipt).await?;
        let mut business_row_counts=std::collections::BTreeMap::new();
        for table in A_TABLES.iter().copied().chain(SOURCE_TABLE_MANIFESTS.iter().map(|s|s.name)).chain(TARGET_TABLE_MANIFESTS.iter().map(|s|s.name)){
            let rows=count(&mut c,&format!("SELECT COUNT(*) FROM {table}")).await?;
            if rows!=0{return Err(stop("business_not_empty"));}business_row_counts.insert(table,rows);
        }
        c.close().await.map_err(sql_fail)?;unchanged(control,&before)?;append(&mut record,json!({"stage":"verified","s3":true,"all_business_tables_empty":true,"business_row_counts":business_row_counts,"sqlite_connection_attempts":sqlite_connection_attempts,"db_sha256":before.db.sha256}))?;hook("after_s3")?;
        let directory=File::open(&control.root).map_err(|e|err("directory_open",e))?;
        if !before.root.same_dir(&Meta::of(&directory.metadata().map_err(|e|err("directory_meta",e))?)){return Err(stop("identity_changed"));}
        sync(&control.root.join(PDB),"pending_db_sync")?;sync(&control.root.join(PR),"pending_receipt_sync")?;
        hook("before_db_move")?;unchanged(control,&before)?;
        publisher.move_name(&directory,PDB,DB).map_err(|e|err("db_move",e))?;hook("after_db_move")?;
        directory.sync_all().map_err(|e|err("db_directory_sync",e))?;
        if frozen(&control.root.join(DB),&rm,DB_CAP,"db_after_hash")?!=before.db{return Err(stop("db_changed"));}
        append(&mut record,json!({"stage":"db_published","sha256":before.db.sha256}))?;hook("after_db_sync")?;
        hook("before_receipt_move")?;
        names(&control.root,&[LOCK,DB,PR])?;
        if !before.root.same_dir(&dir(&control.root)?)||frozen(&control.root.join(DB),&rm,DB_CAP,"db_recheck")?!=before.db||frozen(&control.root.join(PR),&rm,16384,"receipt_recheck")?!=before.receipt||frozen(&control.root.parent().unwrap().join(init_repair::RECORD),&rm,16384,"old_record_recheck")?!=before.old_record{return Err(stop("identity_changed"));}
        publisher.move_name(&directory,PR,RECEIPT).map_err(|e|err("receipt_move",e))?;hook("after_receipt_move")?;directory.sync_all().map_err(|e|err("receipt_directory_sync",e))?;
        append(&mut record,json!({"stage":"receipt_published","sha256":before.receipt.sha256}))?;hook("after_receipt_sync")?;
        hook("before_completed")?;names(&control.root,&[LOCK,DB,RECEIPT])?;
        if !before.root.same_dir(&dir(&control.root)?)||frozen(&control.root.join(DB),&rm,DB_CAP,"final_db_hash")?!=before.db||frozen(&control.root.join(RECEIPT),&rm,16384,"final_receipt_hash")?!=before.receipt||frozen(&control.root.join(LOCK),&rm,0,"final_lock")?!=before.lock||frozen(&control.root.parent().unwrap().join(init_repair::RECORD),&rm,16384,"final_old_record")?!=before.old_record{return Err(stop("identity_changed"));}
        let identities=[DB,RECEIPT,LOCK].into_iter().map(|n|file_identity(&control.root.join(n)).map(|(d,i)|(n.into(),d,i))).collect::<Result<Vec<_>,_>>()?;
        let profile=SyntheticProfile{root:control.root.clone(),receipt,identities};preflight(&profile)?;
        append(&mut record,json!({"stage":"completed","profile_id":profile.receipt.profile_id,"db_sha256":before.db.sha256,"receipt_sha256":before.receipt.sha256,"old_record_sha256":before.old_record.sha256}))?;
        Ok(profile)
    }.await;
    match result {
        Ok(profile) => {
            hook("after_completed")?;
            Ok(profile)
        }
        Err(e) => {
            let _ = append(
                &mut record,
                json!({"stage":"stopped","code":e.code,"sqlite_connection_attempts":sqlite_connection_attempts}),
            );
            Err(e)
        }
    }
}

#[cfg(test)]
pub(super) async fn unsupported_fixture(
    control: &ControlledSyntheticRoot,
    at: &str,
) -> Result<SyntheticProfile, MigrationError> {
    complete_using(control, at, Err(stop("platform_unavailable")), |_| {
        panic!("unsupported must not touch material")
    })
    .await
}
