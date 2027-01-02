//! Private synthetic A core. Android admission is bound to native app context;
//! Linux tests supply an explicitly fixture-owned root, never renderer paths.
use super::*;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::Duration,
};

#[path = "a_f1_host_tests.rs"]
#[cfg(test)]
mod tests;
#[path = "a_f1_transactions.rs"]
mod transactions;
#[cfg(feature="android-v15-full")]
#[path="full_ledger.rs"]
mod ledger;
#[cfg(feature="android-v15-full")]
#[path="full_gemini.rs"]
mod gemini;
#[cfg(feature="android-v15-full")]
#[path="full_compare.rs"]
mod compare;
#[cfg(feature="android-v15-full")]
#[path="full_filters.rs"]
mod filters;
#[cfg(feature="android-v15-full")]
#[path="full_local.rs"]
mod local;
#[cfg(feature="android-v15-full")]
#[path="full_reflection.rs"]
mod reflection;
#[cfg(feature="android-v15-full")]
#[path="full_answers.rs"]
mod answers;
#[cfg(feature="android-v15-full")]
#[path="full_ipc.rs"]
mod full_ipc;
#[cfg(any(test,feature="android-v15-full"))]
#[path = "full_portability.rs"]
pub(super) mod portability;
#[cfg(test)]
#[path = "full_disclosure.rs"]
mod full_disclosure;
#[path = "a_f1_api.rs"]
mod api;
// The same owned blocking-job boundary used by Android dispatch and its caller regression.
pub(super) async fn owned_job<F, T>(job: F) -> Result<T, String>
where F: FnOnce() -> T + Send + 'static, T: Send + 'static {
    tauri::async_runtime::spawn_blocking(job).await
        .map_err(|_| "a_native_dispatch_unknown".to_string())
}
#[cfg(any(test, all(target_os = "android", feature = "android-a-platform-proof")))]
#[path = "a_f1_android_fixture_worker.rs"]
mod platform_fixture_worker;
#[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
#[path = "a_f1_android_proof.rs"]
mod platform_proof;
#[cfg(all(target_os = "android", any(feature = "android-v15-understanding-a",feature="android-v15-full")))]
#[path = "android_v15_a.rs"]
pub(crate) mod android;

#[cfg(not(feature="android-v15-full"))]
mod identity {
pub(super) const DDL: &str = include_str!("../schema/schema_a_f1.sql");
pub(super) const DDL_HASH: &str = "053ae375a816df6ffe63df58a8ca69d61f2f0f5b225c6a485f087b499c49dc58";
pub(super) const OBJECT_HASH: &str = "a8d383bfd708933a0f980a2bc6351feb80228e6d5180cd2680b027965151ae20";
pub(super) const CONTRACT: &str = "life-os/android-v15-a/schema-1";
pub(super) const APP: &str = "com.lifeos.review.v15.a";
pub(super) const FORMAT: &str = "life-os/android-v15-a/direct-fresh-1";
pub(super) const DB: &str = "v15-a-synthetic.db";
pub(super) const RECEIPT: &str = "v15-a-fresh.receipt.json";
pub(super) const LOCK: &str = ".v15-a.lock";
pub(super) const VERSION:i64=15001;
pub(super) const LEAF:&str="v15-a";
pub(super) const EXPORT:&str="disabled";
pub(super) const EXTRA_TABLES:&[&str]=&[];
}
#[cfg(all(feature="android-v15-full", not(feature="android-v15-lab")))]
mod identity {
pub(super) const DDL: &str = include_str!("../schema/schema_core_15004.sql");
pub(super) const DDL_HASH: &str = "374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2";
pub(super) const OBJECT_HASH: &str = "ddfd6f8fa2fbeb0da61e8cf01b076b5e9b893f29a69e5f56182ab7cc99a311f6";
pub(super) const CONTRACT: &str = "life-os/android-v15-core/schema-3";
pub(super) const APP: &str = "com.lifeos.review.v15.core";
pub(super) const FORMAT: &str = "life-os/android-v15-core/direct-fresh-1";
pub(super) const DB: &str = "v15-core-15004-synthetic.db";
pub(super) const RECEIPT: &str = "v15-core-15004-fresh.receipt.json";
pub(super) const LOCK: &str = ".v15-core-15004.lock";
pub(super) const VERSION:i64=15004;
pub(super) const LEAF:&str="v15-core";
pub(super) const EXPORT:&str="enabled";
pub(super) const EXTRA_TABLES:&[&str]=&["core_preferences", "core_titles", "core_moment_flags", "core_view_flags", "core_attempts", "core_records", "core_revisions", "core_record_text", "core_inputs", "core_view_links", "core_assistance","core_review_events","core_filter_sets","core_filter_terms","p4_attempt","p4_hypothesis","p4_revision","p4_text","p4_archive","p4_adoption","p4_input","p4_event"];
}
#[cfg(feature="android-v15-lab")]
mod identity {
pub(super) const DDL: &str = include_str!("../schema/schema_lab_15004.sql");
pub(super) const DDL_HASH: &str = "9f46182b0fa3f46e0bb06601fd3189c6ff9c8d1094aee9881fe704d6f4268d04";
pub(super) const OBJECT_HASH: &str = "03a744e68ef0d9b7ab2d7feac9a3becf31598818382bbae6ad41fe5f98ac31ef";
pub(super) const CONTRACT: &str = "life-os/android-v15-lab/schema-3";
pub(super) const APP: &str = "com.lifeos.review.v15.lab";
pub(super) const FORMAT: &str = "life-os/android-v15-lab/direct-fresh-1";
pub(super) const DB: &str = "v15-lab-15004-synthetic.db";
pub(super) const RECEIPT: &str = "v15-lab-15004-fresh.receipt.json";
pub(super) const LOCK: &str = ".v15-lab-15004.lock";
pub(super) const VERSION:i64=15004;
pub(super) const LEAF:&str="v15-lab";
pub(super) const EXPORT:&str="enabled";
pub(super) const EXTRA_TABLES:&[&str]=&["core_preferences", "core_titles", "core_moment_flags", "core_view_flags", "core_attempts", "core_records", "core_revisions", "core_record_text", "core_inputs", "core_view_links", "core_assistance","core_review_events","core_filter_sets","core_filter_terms","p4_attempt","p4_hypothesis","p4_revision","p4_text","p4_archive","p4_adoption","p4_input","p4_event"];
}
use identity::*;
#[path = "a_f1_root_path.rs"]
mod root_path;
#[path = "a_f1_file_lock.rs"]
mod file_lock;
#[path = "a_f1_initialization_repair.rs"]
mod init_repair;
#[path = "a_f1_io_probe.rs"]
mod io_probe;
#[path = "a_f1_android_publish.rs"]
mod android_publish;
#[path = "a_f1_pending_finish.rs"]
mod pending_finish;
#[path = "a_f1_fresh_entry.rs"]
mod fresh_entry;
#[cfg(all(unix, any(test, all(target_os = "android", any(feature = "android-v15-understanding-a",feature="android-v15-full")))))]
#[path = "a_f1_android_alias.rs"]
mod android_alias;

const A_TABLES: [&str; 6] = [
    "a_understanding_heads",
    "a_understanding_revisions",
    "a_understanding_revision_content",
    "a_understanding_revision_sources",
    "a_understanding_followup_links",
    "a_operation_receipts",
];

fn fail(code: &str) -> MigrationError {
    MigrationError::fail_closed(code)
}
fn sql_fail(error: sqlx::Error) -> MigrationError {
    let busy = error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| matches!(c.as_ref(), "5" | "6" | "261" | "262"))
        .unwrap_or(false);
    fail(if busy {
        "storage_busy_preserved"
    } else {
        "a_sqlite_error"
    })
}
fn io_fail(_: std::io::Error) -> MigrationError {
    fail("a_io_preserved")
}
fn random_id(prefix: &str) -> Result<String, MigrationError> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")
        .map_err(io_fail)?
        .read_exact(&mut bytes)
        .map_err(io_fail)?;
    Ok(format!(
        "{prefix}{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    ))
}
fn id_ok(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .map(|s| {
            s.len() == 32
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .unwrap_or(false)
}
fn time_ok(value: &str) -> bool {
    value.len() == 24
        && value.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            10 => b == b'T',
            13 | 16 => b == b':',
            19 => b == b'.',
            23 => b == b'Z',
            _ => b.is_ascii_digit(),
        })
        && time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
            .is_ok()
}
fn text_ok(value: &str, max: usize) -> bool {
    value.len() <= max && !value.trim().is_empty() && !value.contains('\0')
}
fn check_text(title: &Option<String>, body: &str) -> Result<(), MigrationError> {
    if !text_ok(body, 32768)
        || title
            .as_ref()
            .is_some_and(|s| !text_ok(s, 256) || s.trim() != s)
    {
        return Err(fail("a_text_invalid"));
    }
    Ok(())
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct FreshReceipt {
    format: String,
    contract_id: String,
    application_id: String,
    profile_id: String,
    schema_version: i64,
    initialized_at: String,
    ddl_digest: String,
    object_manifest_digest: String,
    empty_data_manifest_digest: String,
}
#[derive(Clone)]
struct SyntheticProfile {
    root: PathBuf,
    receipt: FreshReceipt,
    // Stable identities established by our fresh publication; never accepted from a request.
    identities: Vec<(String, u64, u64)>,
}
// This is a native-context capability, NOT a renderer path or an authenticated
// receipt. Its production constructor must bind the fixed A package's private,
// non-importable synthetic directory. The existing R1 threat model excludes
// root/non-cooperating same-UID replacement; a receipt cannot prove provenance.
struct ControlledSyntheticRoot {
    root: PathBuf,
}
fn native_identity_matches(application_id: &str, data_dir: &Path) -> bool {
    // Tauri 2.11.5 PathPlugin.getDataDir returns activity.dataDir (the OS
    // installation directory), not a renderer path or config-derived suffix.
    application_id == APP && data_dir.file_name() == Some(std::ffi::OsStr::new(APP))
}
impl ControlledSyntheticRoot {
    #[cfg(test)]
    fn fixture_native_context(root: &Path) -> Self {
        Self { root: root.into() }
    }

    #[cfg(all(target_os = "android", any(feature = "android-v15-understanding-a",feature="android-v15-full")))]
    fn from_app(app: &tauri::AppHandle) -> Result<Self, MigrationError> {
        use std::os::unix::fs::DirBuilderExt;
        let controlled = Self::from_app_read_only(app)?;
        match fs::symlink_metadata(&controlled.root) {
            Ok(_) => {},
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::DirBuilder::new().mode(0o700).create(&controlled.root).map_err(io_fail)?;
            }
            Err(e) => return Err(io_fail(e)),
        }
        Ok(controlled)
    }

    #[cfg(all(target_os = "android", any(feature = "android-v15-understanding-a",feature="android-v15-full")))]
    fn from_app_read_only(app: &tauri::AppHandle) -> Result<Self, MigrationError> {
        use tauri::Manager;
        if app.config().identifier != APP {
            return Err(fail("a_application_identity_preserved"));
        }
        let base = app.path().app_data_dir().map_err(|_| fail("a_private_path_unavailable"))?;
        if !native_identity_matches(&app.config().identifier, &base) {
            return Err(fail("a_application_identity_preserved"));
        }
        // One OS-owned user-0 alias may name the exact same native directory.
        // Prove identity/namespace twice; never canonicalize arbitrary links.
        let base = android_alias::native_base(&base).map_err(|code| fail(&code))?;
        let root = base.join(LEAF);
        Ok(Self { root })
    }
}

#[cfg(all(target_os = "android", any(feature = "android-v15-understanding-a", feature = "android-v15-full")))]
async fn android_owner(app: &tauri::AppHandle) -> Result<Owner, MigrationError> {
    let root = ControlledSyntheticRoot::from_app_read_only(app)?;
    // U1..U5 Core updates refuse even a vacant directory instead of creating or repairing a profile.
    // Isolated Life OS Lab (com.lifeos.review.v15.lab) is a fresh-installable, in-place-updatable sibling app.
    #[cfg(all(feature = "android-v15-full", not(feature = "android-v15-lab")))]
    let profile = reopen_controlled_profile(&root)?;
    #[cfg(any(not(feature = "android-v15-full"), feature = "android-v15-lab"))]
    let profile = fresh_entry::entry_with_hook(&root, &api::clock()?, |_| Ok(())).await?;
    admit(&profile, Recovery::TrustedR1).await.map_err(|e| fail(&e.code))
}

async fn bootstrap_controlled(root: &ControlledSyntheticRoot, at: &str) -> Result<SyntheticProfile, MigrationError> {
    let vacant = fs::read_dir(&root.root).map_err(io_fail)?.next().is_none();
    if vacant { return initialize(&root.root, at).await; }
    match reopen_controlled_profile(root) {
        Err(e) if e.code == "a_initialization_lock_only_preserved" =>
            init_repair::complete_with_hook(root, at, |_| Ok(())).await,
        result => result,
    }
}

// Re-establish per-process identities only inside that native-controlled root.
// Nothing is initialized, repaired, persisted or opened through SQLite here.
// Acquire the existing OS lock before interpreting the receipt, then run the
// ordinary bounded preflight. admit() reacquires and rechecks before S2/S3.
fn reopen_controlled_profile(
    controlled: &ControlledSyntheticRoot,
) -> Result<SyntheticProfile, MigrationError> {
    let root = &controlled.root;
    root_path::check(root, root_path::Stage::Reopen).map_err(|code| fail(&code))?;
    let meta = fs::symlink_metadata(root).map_err(io_fail)?;
    if meta.permissions().mode() & 0o077 != 0 {
        return Err(fail("a_root_shape_preserved"));
    }
    let entries = fs::read_dir(root).map_err(io_fail)?.take(8)
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<BTreeSet<_>, _>>().map_err(io_fail)?;
    let clean: BTreeSet<String> = [DB, RECEIPT, LOCK].into_iter().map(str::to_owned).collect();
    let mut journal = clean.clone(); journal.insert(format!("{DB}-journal"));
    // An interrupted fresh initialization is not an empty profile. Preserve it;
    // a lock compatibility fix does not authorize recovery or reinitialization.
    if entries == [LOCK.to_string()].into_iter().collect() {
        return Err(fail("a_initialization_lock_only_preserved"));
    }
    if entries != clean && entries != journal {
        return Err(fail("blocked_publication_or_sidecar_preserved"));
    }
    let identities = [DB, RECEIPT, LOCK].into_iter().map(|name| {
        let (dev, ino) = file_identity(&root.join(name))?;
        if fs::symlink_metadata(root.join(name)).map_err(io_fail)?.uid() != meta.uid() {
            return Err(fail("a_bundle_identity_preserved"));
        }
        Ok((name.into(), dev, ino))
    }).collect::<Result<Vec<_>, MigrationError>>()?;
    let lock = OpenOptions::new().read(true).write(true).open(root.join(LOCK)).map_err(io_fail)?;
    file_lock::try_lock(&lock).map_err(|e| fail(file_lock::code(e)))?;
    let bytes = File::open(root.join(RECEIPT)).map_err(io_fail)?
        .take(16385).bytes().collect::<Result<Vec<_>, _>>().map_err(io_fail)?;
    if bytes.len() > 16384 { return Err(fail("a_receipt_size")); }
    let receipt: FreshReceipt = serde_json::from_slice(&bytes)
        .map_err(|_| fail("a_receipt_shape_preserved"))?;
    if receipt.format != FORMAT || receipt.contract_id != CONTRACT
        || receipt.application_id != APP || receipt.schema_version != VERSION
        || !id_ok(&receipt.profile_id, "") || !time_ok(&receipt.initialized_at)
        || receipt.ddl_digest != DDL_HASH || receipt.object_manifest_digest != OBJECT_HASH
        || receipt.empty_data_manifest_digest != empty_digest()
    {
        return Err(fail("a_external_contract_preserved"));
    }
    let profile = SyntheticProfile { root: root.clone(), receipt, identities };
    preflight(&profile)?;
    drop(lock);
    Ok(profile)
}
fn file_identity(path: &Path) -> Result<(u64, u64), MigrationError> {
    let m = fs::symlink_metadata(path).map_err(io_fail)?;
    if !m.is_file() || m.nlink() != 1 || m.permissions().mode() & 0o077 != 0 {
        return Err(fail("a_file_shape_preserved"));
    }
    Ok((m.dev(), m.ino()))
}
fn fresh_file(path: &Path) -> Result<File, MigrationError> {
    OpenOptions::new()
        .write(true)
        .read(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(io_fail)
}
fn empty_digest() -> String {
    let tables: BTreeSet<&str> = A_TABLES
        .iter()
        .copied()
        .chain(EXTRA_TABLES.iter().copied())
        .chain(SOURCE_TABLE_MANIFESTS.iter().map(|s| s.name))
        .chain(TARGET_TABLE_MANIFESTS.iter().map(|s| s.name))
        .collect();
    let manifest = tables
        .into_iter()
        .map(|name| format!("{name}\0rows=0\n"))
        .collect::<String>();
    sha256_hex(format!("life-os/a-f1/empty-business-manifest-v1\0{manifest}").as_bytes())
}
fn publish_new(
    pending: &Path,
    live: &Path,
    hook: &mut impl FnMut(&str) -> Result<(), MigrationError>,
    point: &str,
) -> Result<(), MigrationError> {
    #[cfg(target_os = "android")]
    {
        publish_native_new(pending,live,hook,point,android_publish::Publisher::system()?)
    }
    #[cfg(not(target_os = "android"))]
    {
    // Same-filesystem link publication is no-replace. A conflict never overwrites
    // an unknown target. Interruption before retiring our pending name is mixed.
    fs::hard_link(pending, live).map_err(io_fail)?;
    File::open(live.parent().unwrap())
        .map_err(io_fail)?
        .sync_all()
        .map_err(io_fail)?;
    hook(point)?;
    let a = fs::symlink_metadata(pending).map_err(io_fail)?;
    let b = fs::symlink_metadata(live).map_err(io_fail)?;
    if !a.is_file()
        || !b.is_file()
        || a.dev() != b.dev()
        || a.ino() != b.ino()
        || a.nlink() != 2
        || b.nlink() != 2
    {
        return Err(fail("a_publication_conflict_preserved"));
    }
    fs::remove_file(pending).map_err(io_fail)?;
    Ok(())
    }
}

// The production Android primitive is also called directly by fresh-entry host
// regressions. Existing Linux initializer/repair callers retain their helper.
fn publish_native_new(
    pending: &Path,
    live: &Path,
    hook: &mut impl FnMut(&str) -> Result<(), MigrationError>,
    point: &str,
    publisher: android_publish::Publisher,
) -> Result<(), MigrationError> {
    if pending.parent()!=live.parent(){return Err(fail("a_publish_preserved:directory_mismatch"));}
    let original=file_identity(pending)?;
    let dir=File::open(pending.parent().unwrap()).map_err(|e|android_publish::io("directory_open",e))?;
    let from=pending.file_name().and_then(|s|s.to_str()).ok_or_else(||fail("a_publish_preserved:name"))?;
    let to=live.file_name().and_then(|s|s.to_str()).ok_or_else(||fail("a_publish_preserved:name"))?;
    publisher.move_name(&dir,from,to).map_err(|e|android_publish::io("fresh_move",e))?;
    dir.sync_all().map_err(|e|android_publish::io("fresh_directory_sync",e))?;
    hook(point)?;
    if file_identity(live)?!=original{return Err(fail("a_publication_conflict_preserved"));}
    match fs::symlink_metadata(pending){Err(e)if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(android_publish::io("fresh_source_check",e)),Ok(_)=>Err(fail("a_publication_conflict_preserved"))}
}

#[derive(Clone, Copy)]
enum InitialPublication {
    ExistingHost,
    Native(android_publish::Publisher),
}
impl InitialPublication {
    fn publish(self,pending:&Path,live:&Path,hook:&mut impl FnMut(&str)->Result<(),MigrationError>,point:&str)->Result<(),MigrationError>{
        match self {
            Self::ExistingHost=>publish_new(pending,live,hook,point),
            Self::Native(p)=>publish_native_new(pending,live,hook,point,p),
        }
    }
}
// The SQLx worker is asynchronous. On an early error, close and join before
// releasing the owner/OS lock; a bare connection Drop is not that proof.
struct HostConnection<'a> {
    inner: Option<SqliteConnection>,
    owner: Option<&'a Owner>,
    lock: Option<Arc<File>>,
}
impl std::ops::Deref for HostConnection<'_> {
    type Target = SqliteConnection;
    fn deref(&self) -> &Self::Target {
        self.inner.as_ref().unwrap()
    }
}
impl std::ops::DerefMut for HostConnection<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner.as_mut().unwrap()
    }
}
impl<'a> HostConnection<'a> {
    fn bind_owner<'b>(mut self, owner: &'b Owner) -> HostConnection<'b> {
        HostConnection {
            inner: self.inner.take(),
            owner: Some(owner),
            lock: Some(owner._lock.clone()),
        }
    }
    fn bind_lock(mut self, lock: &Arc<File>) -> Self {
        self.lock = Some(lock.clone());
        self
    }
    fn preserve_on_close_failure(&self) {
        if let Some(owner) = self.owner {
            owner.poisoned.store(true, Ordering::SeqCst)
        }
        if let Some(lock) = &self.lock {
            std::mem::forget(lock.clone());
        }
    }
    async fn close(mut self) -> Result<(), sqlx::Error> {
        #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
        platform_proof::close_event("explicit-close-start");
        let result = self.inner.take().unwrap().close().await;
        #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
        platform_proof::close_event(if result.is_ok() { "explicit-close-joined" } else { "explicit-close-error" });
        if result.is_err() {
            self.preserve_on_close_failure()
        }
        result
    }
}
impl Drop for HostConnection<'_> {
    fn drop(&mut self) {
        if let Some(connection) = self.inner.take() {
            #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
            platform_proof::close_event("drop-close-start");
            let closed = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| ())?;
                runtime.block_on(connection.close()).map_err(|_| ())
            })
            .join();
            #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
            platform_proof::close_event(if matches!(closed, Ok(Ok(()))) { "drop-close-joined" } else { "drop-close-error" });
            if !matches!(closed, Ok(Ok(()))) {
                self.preserve_on_close_failure()
            }
        }
    }
}
async fn open(path: &Path, read_only: bool) -> Result<HostConnection<'static>, MigrationError> {
    // SQLx 0.8.6 defaults leave journal_mode/locking_mode/synchronous unset.
    // Never immutable, nolock, CREATE, custom VFS, journal pragma or mode fallback.
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(false)
        .read_only(read_only)
        .foreign_keys(true)
        .busy_timeout(Duration::ZERO);
    let inner = SqliteConnection::connect_with(&options)
        .await
        .map_err(sql_fail)?;
    Ok(HostConnection {
        inner: Some(inner),
        owner: None,
        lock: None,
    })
}
async fn initialize(root: &Path, at: &str) -> Result<SyntheticProfile, MigrationError> {
    initialize_with_hook(root, at, |_| Ok(())).await
}
async fn initialize_with_hook(
    root: &Path,
    at: &str,
    hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    initialize_using(root,at,hook,InitialPublication::ExistingHost).await
}
async fn initialize_using(
    root: &Path,
    at: &str,
    hook: impl FnMut(&str) -> Result<(), MigrationError>,
    publication: InitialPublication,
) -> Result<SyntheticProfile, MigrationError> {
    if !time_ok(at) || sha256_hex(DDL.as_bytes()) != DDL_HASH {
        return Err(fail("a_initialization_input"));
    }
    root_path::check(root, root_path::Stage::Initialize).map_err(|code| fail(&code))?;
    let m = fs::symlink_metadata(root).map_err(io_fail)?;
    if !m.is_dir()
        || m.file_type().is_symlink()
        || m.permissions().mode() & 0o077 != 0
        || fs::read_dir(root).map_err(io_fail)?.next().is_some()
    {
        return Err(fail("blocked_publication_preserved"));
    }
    let lock = Arc::new(fresh_file(&root.join(LOCK))?);
    file_lock::try_lock(&lock)
        .map_err(|e| fail(file_lock::code(e)))?;
    initialize_held_using(root, at, lock, hook, publication).await
}

// Both callers already own this exact OS lock. The publication/DDL/verification
// body is shared verbatim; repair never treats a partial database as fresh.
async fn initialize_held(
    root: &Path,
    at: &str,
    lock: Arc<File>,
    hook: impl FnMut(&str) -> Result<(), MigrationError>,
) -> Result<SyntheticProfile, MigrationError> {
    initialize_held_using(root,at,lock,hook,InitialPublication::ExistingHost).await
}
async fn initialize_held_using(
    root: &Path,
    at: &str,
    lock: Arc<File>,
    mut hook: impl FnMut(&str) -> Result<(), MigrationError>,
    publication: InitialPublication,
) -> Result<SyntheticProfile, MigrationError> {
    hook("after_lock")?;
    let entries = fs::read_dir(root)
        .map_err(io_fail)?
        .take(3)
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(io_fail)?;
    if entries != vec![std::ffi::OsString::from(LOCK)] {
        return Err(fail("blocked_publication_preserved"));
    }
    let profile_id = random_id("")?;
    let pending = root.join(".v15-a-init.pending.db");
    fresh_file(&pending)?.sync_all().map_err(io_fail)?;
    hook("after_pending_file")?;
    let mut c = open(&pending, false).await?.bind_lock(&lock);
    raw_sql("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; BEGIN IMMEDIATE;")
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    raw_sql(DDL).execute(&mut *c).await.map_err(sql_fail)?;
    hook("after_ddl")?;
    sqlx::query("INSERT INTO v5_compatibility_write_guard VALUES ('a-initialization',?)")
        .bind(at)
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    sqlx::query("INSERT INTO database_contract VALUES (1,?,?,?,?, 'direct_fresh',1,?,'enabled','enabled',?)")
        .bind(VERSION).bind(CONTRACT).bind(APP).bind(&profile_id).bind(at).bind(EXPORT).execute(&mut *c).await.map_err(sql_fail)?;
    hook("after_contract")?;
    raw_sql(&format!("DELETE FROM v5_compatibility_write_guard; PRAGMA user_version={VERSION};"))
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    let receipt = FreshReceipt {
        format: FORMAT.into(),
        contract_id: CONTRACT.into(),
        application_id: APP.into(),
        profile_id,
        schema_version: VERSION,
        initialized_at: at.into(),
        ddl_digest: DDL_HASH.into(),
        object_manifest_digest: OBJECT_HASH.into(),
        empty_data_manifest_digest: empty_digest(),
    };
    verify_all(&mut c, &receipt).await?;
    // At publication only, independently prove every business table is actually empty.
    for table in A_TABLES
        .iter()
        .copied()
        .chain(EXTRA_TABLES.iter().copied())
        .chain(SOURCE_TABLE_MANIFESTS.iter().map(|s| s.name))
        .chain(TARGET_TABLE_MANIFESTS.iter().map(|s| s.name))
    {
        if count(&mut c, &format!("SELECT COUNT(*) FROM {table}")).await? != 0 {
            return Err(fail("a_initial_not_empty"));
        }
    }
    raw_sql("COMMIT").execute(&mut *c).await.map_err(sql_fail)?;
    c.close().await.map_err(sql_fail)?;
    hook("after_commit")?;
    let bytes = serde_json::to_vec(&receipt).map_err(|_| fail("a_receipt_encode"))?;
    let mut file = fresh_file(&root.join(".v15-a-init.pending.receipt.json"))?;
    file.write_all(&bytes).map_err(io_fail)?;
    file.sync_all().map_err(io_fail)?;
    hook("after_pending_receipt")?;
    File::open(&pending)
        .map_err(io_fail)?
        .sync_all()
        .map_err(io_fail)?;
    if root.join(DB).exists() || root.join(RECEIPT).exists() {
        return Err(fail("blocked_publication_preserved"));
    }
    publication.publish(&pending, &root.join(DB), &mut hook, "after_live_link")?;
    hook("after_live_publish")?;
    publication.publish(
        &root.join(".v15-a-init.pending.receipt.json"),
        &root.join(RECEIPT),
        &mut hook,
        "after_receipt_link",
    )?;
    hook("after_receipt_publish")?;
    File::open(root)
        .map_err(io_fail)?
        .sync_all()
        .map_err(io_fail)?;
    let identities = [DB, RECEIPT, LOCK]
        .into_iter()
        .map(|n| file_identity(&root.join(n)).map(|(dev, ino)| (n.into(), dev, ino)))
        .collect::<Result<_, _>>()?;
    let result = SyntheticProfile {
        root: root.into(),
        receipt,
        identities,
    };
    drop(lock);
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Recovery {
    Preserve,
    TrustedR1,
}
struct Owner {
    profile: SyntheticProfile,
    _lock: Arc<File>,
    generation: String,
    poisoned: AtomicBool,
    sqlite_opens: AtomicUsize,
    state: tokio::sync::Mutex<transactions::ProcessState>,
    execution: tokio::sync::Mutex<()>,
}
impl Drop for Owner {
    fn drop(&mut self) {
        if self.poisoned.load(Ordering::SeqCst) {
            std::mem::forget(self._lock.clone())
        }
    }
}
struct AdmissionFailure {
    code: String,
    sqlite_opens: usize,
    recovery_attempted: bool,
}
impl std::fmt::Debug for AdmissionFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdmissionFailure")
            .field("code", &self.code)
            .field("sqlite_opens", &self.sqlite_opens)
            .field("recovery_attempted", &self.recovery_attempted)
            .finish()
    }
}
fn preflight(profile: &SyntheticProfile) -> Result<bool, MigrationError> {
    let root = &profile.root;
    root_path::check(root, root_path::Stage::Preflight).map_err(|code| fail(&code))?;
    let m = fs::symlink_metadata(root).map_err(io_fail)?;
    if !m.is_dir() || m.file_type().is_symlink() || m.permissions().mode() & 0o077 != 0 {
        return Err(fail("a_root_shape_preserved"));
    }
    // Bounded non-SQLite check. Extra files (including init pending, WAL/SHM and super-journal) never get opened.
    let entries = fs::read_dir(root)
        .map_err(io_fail)?
        .take(8)
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(io_fail)?;
    let clean: BTreeSet<String> = [DB, RECEIPT, LOCK].into_iter().map(str::to_owned).collect();
    let mut journal = clean.clone();
    journal.insert(format!("{DB}-journal"));
    if entries != clean && entries != journal {
        return Err(fail("blocked_publication_or_sidecar_preserved"));
    }
    for (name, dev, ino) in &profile.identities {
        let p = root.join(name);
        let m = fs::symlink_metadata(&p).map_err(io_fail)?;
        if file_identity(&p)? != (*dev, *ino)
            || m.uid() != fs::metadata(root).map_err(io_fail)?.uid()
        {
            return Err(fail("a_bundle_identity_preserved"));
        }
    }
    let rp = root.join(RECEIPT);
    if fs::metadata(&rp).map_err(io_fail)?.len() > 16384 {
        return Err(fail("a_receipt_size"));
    }
    let receipt: FreshReceipt = serde_json::from_slice(&fs::read(rp).map_err(io_fail)?)
        .map_err(|_| fail("a_receipt_shape_preserved"))?;
    if receipt != profile.receipt
        || receipt.ddl_digest != DDL_HASH
        || receipt.object_manifest_digest != OBJECT_HASH
        || receipt.empty_data_manifest_digest != empty_digest()
    {
        return Err(fail("a_external_contract_preserved"));
    }
    let mut header = [0; 100];
    File::open(root.join(DB))
        .map_err(io_fail)?
        .read_exact(&mut header)
        .map_err(io_fail)?;
    let page_size = u16::from_be_bytes([header[16], header[17]]);
    if &header[..16] != b"SQLite format 3\0"
        || !matches!(
            page_size,
            1 | 512 | 1024 | 2048 | 4096 | 8192 | 16384 | 32768
        )
        || header[18] != 1
        || header[19] != 1
        || u32::from_be_bytes(header[60..64].try_into().unwrap()) != VERSION as u32
    {
        return Err(fail("a_header_preserved"));
    }
    let has_journal = entries == journal;
    if has_journal {
        let jp = root.join(format!("{DB}-journal"));
        file_identity(&jp)?;
        let mut header = [0; 28];
        File::open(jp)
            .map_err(io_fail)?
            .read_exact(&mut header)
            .map_err(io_fail)?;
        if header[..8] != [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]
            || u32::from_be_bytes(header[8..12].try_into().unwrap()) == 0
        {
            return Err(fail("a_unknown_journal_preserved"));
        }
    }
    Ok(has_journal)
}
async fn admit(profile: &SyntheticProfile, policy: Recovery) -> Result<Owner, AdmissionFailure> {
    admit_with_read_hook(profile, policy, || {}).await
}
// Controlled race seam for the synthetic R-07 fixture, not a mode/verification override.
async fn admit_with_read_hook(
    profile: &SyntheticProfile,
    policy: Recovery,
    hook: impl FnOnce(),
) -> Result<Owner, AdmissionFailure> {
    let mut opens = 0;
    let mut attempted = false;
    let result = async {
        preflight(profile)?;
        let lock = Arc::new(
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(profile.root.join(LOCK))
                .map_err(io_fail)?,
        );
        file_lock::try_lock(&lock)
            .map_err(|e| fail(file_lock::code(e)))?;
        let has_journal = preflight(profile)?;
        if has_journal {
            if policy == Recovery::Preserve {
                return Err(fail("blocked_recovery_not_authorized"));
            }
            attempted = true;
            opens += 1;
            let mut c = open(&profile.root.join(DB), false).await?.bind_lock(&lock);
            // The first pager read may perform SQLite's own rollback. No application DML/DDL/transaction/setting changes.
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM sqlite_master")
                .fetch_one(&mut *c)
                .await
                .map_err(sql_fail)?;
            c.close().await.map_err(sql_fail)?;
            if preflight(profile)? {
                return Err(fail("a_journal_remains"));
            }
        }
        hook();
        opens += 1;
        let mut c = open(&profile.root.join(DB), true).await?.bind_lock(&lock);
        verify_all(&mut c, &profile.receipt).await?;
        c.close().await.map_err(sql_fail)?;
        if preflight(profile)? {
            return Err(fail("a_sidecar_during_read_only"));
        }
        Ok(Owner {
            profile: profile.clone(),
            _lock: lock,
            generation: random_id("")?,
            poisoned: AtomicBool::new(false),
            sqlite_opens: AtomicUsize::new(0),
            state: tokio::sync::Mutex::new(transactions::ProcessState::default()),
            execution: tokio::sync::Mutex::new(()),
        })
    }
    .await;
    result.map_err(|e: MigrationError| AdmissionFailure {
        code: if attempted {
            format!("blocked_after_recovery_attempt:{}", e.code)
        } else {
            e.code
        },
        sqlite_opens: opens,
        recovery_attempted: attempted,
    })
}
async fn count(c: &mut SqliteConnection, sql: &str) -> Result<i64, MigrationError> {
    sqlx::query_scalar(sql).fetch_one(c).await.map_err(sql_fail)
}

// Unforgeable outside this private module. The constructor below performs the A gate before guard insertion.
pub(super) struct VerifiedCore<'a> {
    connection: &'a mut SqliteConnection,
    _owner: &'a Owner,
}
impl<'a> VerifiedCore<'a> {
    pub(super) fn into_connection(self) -> &'a mut SqliteConnection {
        self.connection
    }
}
async fn core<'a>(
    owner: &'a Owner,
    c: &'a mut SqliteConnection,
    r: &FreshReceipt,
    ctx: &experience_write::ExperienceWriteContext<'_>,
) -> Result<experience_write::CoreTransaction<'a>, MigrationError> {
    verify_all(c, r).await?;
    raw_sql("PRAGMA defer_foreign_keys=ON")
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    experience_write::insert_guard(c, ctx).await?;
    if owner.poisoned.load(Ordering::SeqCst) {
        return Err(fail("a_owner_preserved"));
    }
    Ok(experience_write::CoreTransaction::from_verified_a(
        VerifiedCore {
            connection: c,
            _owner: owner,
        },
    ))
}
async fn verify_all(c: &mut SqliteConnection, r: &FreshReceipt) -> Result<(), MigrationError> {
    if user_version(c).await? != VERSION
        || schema_object_manifest(c).await? != OBJECT_HASH
        || sha256_hex(DDL.as_bytes()) != DDL_HASH
    {
        return Err(fail("a_exact_contract"));
    }
    let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&mut *c)
        .await
        .map_err(sql_fail)?;
    let locking: String = sqlx::query_scalar("PRAGMA locking_mode")
        .fetch_one(&mut *c)
        .await
        .map_err(sql_fail)?;
    if journal != "delete"
        || locking != "normal"
        || count(c, "PRAGMA synchronous").await? != 2
        || count(c, "PRAGMA foreign_keys").await? != 1
    {
        return Err(fail("a_connection_policy"));
    }
    let rows:Vec<(i64,String,String,String,String,i64,String,String,String,String)>=sqlx::query_as(
        "SELECT authoritative_schema,contract_id,application_id,profile_id,origin,runtime_abi,initialized_at,compatibility_projection,lifecycle_writes,export_v2 FROM database_contract")
        .fetch_all(&mut *c).await.map_err(sql_fail)?;
    if rows
        != vec![(
            VERSION,
            CONTRACT.into(),
            APP.into(),
            r.profile_id.clone(),
            "direct_fresh".into(),
            1,
            r.initialized_at.clone(),
            "enabled".into(),
            "enabled".into(),
            EXPORT.into(),
        )]
        || r.format != FORMAT
        || r.schema_version != VERSION
        || !id_ok(&r.profile_id, "")
        || !time_ok(&r.initialized_at)
        || count(c, "SELECT COUNT(*) FROM schema_migration_receipts").await? != 0
        || count(c, "SELECT COUNT(*) FROM v5_compatibility_write_guard").await? != 0
    {
        return Err(fail("a_contract_or_guard"));
    }
    integrity_checks(c).await?;
    current_content_checks(c).await?;
    experience_write::verify_source_projection(c).await?;
    evidence_write::verify_evidence_projection(c).await?;
    reflection_write::verify_reflection_projection(c).await?;
    pattern_write::verify_pattern_projection(c).await?;
    context_recovery_write::verify_context_recovery_projection(c).await?;
    // Historical/provider operations are outside A. Scan rather than assuming these tables are empty.
    for table in [
        "historical_question_artifacts",
        "historical_artifact_dependencies",
        "historical_consent_events",
        "historical_transmission_events",
    ] {
        if count(c, &format!("SELECT COUNT(*) FROM {table}")).await? != 0 {
            return Err(fail("a_historical_scope"));
        }
    }
    verify_source_lineage(c).await?;
    verify_provenance(c).await?;
    #[cfg(feature="android-v15-full")]
    local::verify(c).await?;
    transactions::verify_graph(c).await
}
async fn verify_provenance(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    let rows=sqlx::query("SELECT id,fingerprint,origin,provider,model,harness_version,prompt_version,generated_at,canonical_payload FROM provenance_records").fetch_all(&mut *c).await.map_err(sql_fail)?;
    for r in rows {
        let id: String = r.get(0);
        let fingerprint: String = r.get(1);
        let origin: String = r.get(2);
        let text: String = r.get(8);
        let v: Value = serde_json::from_str(&text).map_err(|_| fail("a_provenance_payload"))?;
        let source = v["sourceEntryId"]
            .as_str()
            .ok_or_else(|| fail("a_provenance_source"))?;
        if v["origin"].as_str() != Some(origin.as_str())
            || canonical_json(&normalized_provenance(Some(&v), source, &origin))? != text
            || fingerprint
                != sha256_hex(&[b"life-os/provenance-v1\0".as_slice(), text.as_bytes()].concat())
            || id != format!("v5pv_{fingerprint}")
        {
            return Err(fail("a_provenance_projection"));
        }
        for (n, key) in [
            "provider",
            "model",
            "harnessVersion",
            "promptVersion",
            "generatedAt",
        ]
        .into_iter()
        .enumerate()
        {
            let actual: Option<String> = r.get(n + 3);
            if (!v[key].is_null() && !v[key].is_string())
                || v[key].as_str().map(str::to_owned) != actual
            {
                return Err(fail("a_provenance_projection"));
            }
        }
    }
    Ok(())
}
async fn verify_source_lineage(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    if count(c,"SELECT COUNT(*) FROM source_revisions WHERE typeof(revision_number)!='integer' OR authorship!='user' OR serialization_version!='utf8-text-v1' OR (revision_number=1 AND revision_reason!='created') OR (revision_number>1 AND revision_reason!='corrected')").await?!=0 {
        return Err(fail("a_source_revision_shape"));
    }
    let heads: Vec<(String, Option<String>, String)> =
        sqlx::query_as("SELECT id,current_revision_id,lifecycle_state FROM source_heads")
            .fetch_all(&mut *c)
            .await
            .map_err(sql_fail)?;
    for (id, current, state) in heads {
        let revisions:Vec<(String,i64,Option<String>,String,String,String)>=sqlx::query_as("SELECT id,revision_number,predecessor_revision_id,authorship,serialization_version,content_digest FROM source_revisions WHERE source_id=? ORDER BY revision_number")
            .bind(&id).fetch_all(&mut *c).await.map_err(sql_fail)?;
        let mut previous = None;
        for (n, (rid, seq, predecessor, author, serialization, digest)) in
            revisions.iter().enumerate()
        {
            if *seq != (n + 1) as i64
                || predecessor != &previous
                || author != "user"
                || serialization != "utf8-text-v1"
            {
                return Err(fail("a_source_lineage"));
            }
            let content: Option<(String, i64)> = sqlx::query_as(
                "SELECT content,byte_length FROM source_revision_content WHERE revision_id=?",
            )
            .bind(rid)
            .fetch_optional(&mut *c)
            .await
            .map_err(sql_fail)?;
            if state == "deleted" {
                if content.is_some() {
                    return Err(fail("a_deleted_source_content"));
                }
            } else {
                let (text, len) = content.ok_or_else(|| fail("a_source_content"))?;
                if len != text.len() as i64 || sha256_hex(text.as_bytes()) != *digest {
                    return Err(fail("a_source_digest"));
                }
            }
            let records:Vec<(String,String,String)>=sqlx::query_as("SELECT p.id,p.fingerprint,p.canonical_payload FROM source_revision_provenance s JOIN provenance_records p ON p.id=s.provenance_id WHERE s.source_revision_id=? AND s.role='content'")
                .bind(rid).fetch_all(&mut *c).await.map_err(sql_fail)?;
            let payload = canonical_json(&normalized_provenance(None, &id, "user"))?;
            let fingerprint =
                sha256_hex(&[b"life-os/provenance-v1\0".as_slice(), payload.as_bytes()].concat());
            if records != vec![(format!("v5pv_{fingerprint}"), fingerprint, payload)] {
                return Err(fail("a_source_provenance"));
            }
            previous = Some(rid.clone());
        }
        if revisions.is_empty()
            || (state == "active" && current != previous)
            || (state == "deleted" && current.is_some())
        {
            return Err(fail("a_source_head"));
        }
    }
    Ok(())
}
