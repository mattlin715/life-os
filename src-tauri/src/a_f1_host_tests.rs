use super::experience_write::{ExperienceWriteFailurePoint, ExperienceWriteInput};
use super::transactions::*;
use super::*;
use std::process::{Command, Stdio};
use tempfile::TempDir;

#[path = "a_f1_api_tests.rs"]
mod application;
#[path = "a_f1_initialization_repair_tests.rs"]
mod initialization_repair;
#[path = "a_f1_io_probe_tests.rs"]
mod io_probe;
#[path = "a_f1_pending_finish_tests.rs"]
mod pending_finish;
#[path = "a_f1_fresh_entry_tests.rs"]
mod fresh_initialization;

const AT: &str = "2026-11-30T00:00:00.000Z";
const LATER: &str = "2026-11-30T00:00:01.000Z";
const NEXT: &str = "2026-11-30T00:00:02.000Z";

// A separate process gets a fixture-owned native root, never the parent's
// receipt/identities. Production must mint this capability from AppHandle.
async fn p0_restart_entry(root: &Path) -> Result<Owner, AdmissionFailure> {
    let p = reopen_controlled_profile(&ControlledSyntheticRoot::fixture_native_context(root)).map_err(|e| AdmissionFailure {
        code: e.code,
        sqlite_opens: 0,
        recovery_attempted: false,
    })?;
    admit(&p, Recovery::TrustedR1).await
}

#[test]
fn p0_native_package_binding_uses_os_data_dir_not_receipt_claim() {
    assert!(native_identity_matches(APP, Path::new("/data/user/0/com.lifeos.review.v15.a")));
    assert!(native_identity_matches(APP, Path::new("/data/user/10/com.lifeos.review.v15.a")));
    assert!(!native_identity_matches(APP, Path::new("/data/user/0/com.lifeos.review.m2c")));
    assert!(!native_identity_matches("com.lifeos.review.m2c", Path::new("/data/user/0/com.lifeos.review.v15.a")));
}

#[tokio::test]
async fn p0_lock_only_failed_initialization_preserved_without_open_or_retry() {
    let root=tempfile::tempdir().unwrap();
    fs::set_permissions(root.path(),fs::Permissions::from_mode(0o700)).unwrap();
    // Exact first durable effect of the previous Android Unsupported failure.
    let lock=fresh_file(&root.path().join(LOCK)).unwrap();drop(lock);
    let bytes=fs::read(root.path().join(LOCK)).unwrap();
    let identity=file_identity(&root.path().join(LOCK)).unwrap();
    let failed=p0_restart_entry(root.path()).await.err().unwrap();
    trace_admission("P0-lock-only",&failed);
    assert_eq!(failed.code,"a_initialization_lock_only_preserved");
    assert_eq!(failed.sqlite_opens,0);assert!(!failed.recovery_attempted);
    assert!(initialize(root.path(),AT).await.is_err());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(),1);
    assert_eq!(bytes,fs::read(root.path().join(LOCK)).unwrap());
    assert_eq!(identity,file_identity(&root.path().join(LOCK)).unwrap());
    println!("lock-only bytes and inode preserved; SQLite opens=0; no initialization retry");
}

#[tokio::test]
async fn p0_android_os_alias_never_authorizes_private_profile_symlink() {
    use std::os::unix::fs::symlink;
    let (_temp, profile, owner) = fixture().await;
    drop(owner);
    let before = snapshot(&profile, "os-alias-private-link-before");
    let private = tempfile::tempdir().unwrap();
    let link = private.path().join("v15-a");
    symlink(&profile.root, &link).unwrap();
    let failure = p0_restart_entry(&link).await.err().expect("private profile link must refuse");
    assert_eq!(failure.code, "a_root_path_preserved:r0_symlink");
    assert_eq!(failure.sqlite_opens, 0);
    assert!(!failure.recovery_attempted);
    assert_eq!(before, snapshot(&profile, "os-alias-private-link-after"));
    trace_admission("os-alias-private-link", &failure);
}

#[test]
#[ignore = "P0 separate-process helper, not a standalone acceptance case"]
fn p0_restart_child() {
    assert!(std::env::var_os("AF1_CHILD_RECEIPT").is_none());
    assert!(std::env::var_os("AF1_CHILD_IDENTITIES").is_none());
    let root = PathBuf::from(std::env::var_os("P0_ROOT").unwrap());
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let result = runtime.block_on(async {
        match p0_restart_entry(&root).await {
            Err(e) => json!({"ready":false,"code":e.code,"sqlite_opens":e.sqlite_opens,"recovery_attempted":e.recovery_attempted}),
            Ok(o) => {
                let pending = std::env::var("P0_PENDING").ok();
                if let Some(op) = pending {
                    assert_eq!(o.status(&op).await.unwrap().state, "unknown");
                    o.resolve_pending(&op, NEXT).await.unwrap();
                    assert_eq!(o.status(&op).await.unwrap().state, "not_applied");
                }
                let id = std::env::var("P0_UNDERSTANDING").unwrap();
                let u = o.get(&id, None).await.unwrap();
                json!({"ready":true,"body":u.body,"revision":u.revision,"refs":ax10_refs_json(&u.refs),"business":product_digest(&o).await})
            }
        }
    });
    println!("P0_RESULT {}", result);
}

fn p0_child(root: &Path, id: &str, pending: Option<&str>, label: &str) -> serde_json::Value {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "schema_v5_migration::a_f1_host::tests::p0_restart_child", "--ignored", "--nocapture"])
        .env("P0_ROOT", root).env("P0_UNDERSTANDING", id)
        .env_remove("AF1_CHILD_RECEIPT").env_remove("AF1_CHILD_IDENTITIES").env_remove("P0_PENDING");
    if let Some(op) = pending { cmd.env("P0_PENDING", op); }
    let output = cmd.output().unwrap();
    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
        let d=PathBuf::from(dir);
        fs::write(d.join(format!("{label}.child.stdout.log")), &output.stdout).unwrap();
        fs::write(d.join(format!("{label}.child.stderr.log")), &output.stderr).unwrap();
        fs::write(d.join(format!("{label}.child.command.txt")),format!("{cmd:?}\nexit={:?}\n",output.status.code())).unwrap();
    }
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text=String::from_utf8(output.stdout).unwrap();
    let result=serde_json::from_str(text.lines().find_map(|s| s.strip_prefix("P0_RESULT ")).unwrap()).unwrap();
    println!("{label}: {result}");
    result
}

#[tokio::test]
async fn p0_new_process_clean_reopen_without_inherited_capability() {
    let (_t, p, o) = fixture().await;
    let m=moment(&o).await;
    let saved=submit(&o,new_u(&m),LATER).await;
    let u=o.get(saved.result_id.as_ref().unwrap(),None).await.unwrap();
    let business=product_digest(&o).await;
    drop(o);
    let before=snapshot(&p,"P0-clean-before");
    let result=p0_child(&p.root,&u.id,None,"P0-clean");
    assert_eq!(result["ready"],true,"new process cannot reopen: {result}");
    assert_eq!(result["body"],u.body);
    assert_eq!(result["revision"],u.revision);
    assert_eq!(result["business"],business);
    assert_eq!(result["refs"],ax10_refs_json(&u.refs));
    assert_eq!(before,snapshot(&p,"P0-clean-after"));
}

#[tokio::test]
async fn p0_new_process_pending_reconciles_metadata_without_business_replay() {
    let (_t,p,o)=fixture().await;
    let m=moment(&o).await;
    let u=submit(&o,new_u(&m),LATER).await;
    let request=Request::Moment{content:"must never replay after restart".into()};
    let h=o.begin(&request).await.unwrap();
    assert!(o.submit(&h,request,NEXT,Fault::AfterP).await.is_err());
    let op=o.operations().await.unwrap().into_iter().find(|r|r.view.state=="unknown").unwrap().view.op_id;
    let business=product_digest(&o).await;
    drop(o);
    let result=p0_child(&p.root,u.result_id.as_ref().unwrap(),Some(&op),"P0-pending");
    assert_eq!(result["ready"],true,"new process pending is not admitted: {result}");
    assert_eq!(result["business"],business);
}

#[tokio::test]
async fn p0_new_process_unknown_sidecar_refuses_without_open_or_write() {
    let (_t,p,o)=fixture().await;
    drop(o);
    fs::write(p.root.join(format!("{DB}-wal")),b"unknown original fixture").unwrap();
    let before=snapshot(&p,"P0-unknown-before");
    let result=p0_child(&p.root,"unused",None,"P0-unknown");
    assert_eq!(result["ready"],false);
    assert_eq!(result["sqlite_opens"],0);
    assert_eq!(result["recovery_attempted"],false);
    assert_eq!(before,snapshot(&p,"P0-unknown-after"));
}

#[tokio::test]
async fn p0_new_process_bad_bundle_and_busy_owner_refuse_without_sqlite() {
    for kind in ["receipt_app", "receipt_format", "receipt_profile", "receipt_oversize", "missing_lock", "mixed", "unknown_journal", "busy"] {
        let (_t,p,o)=fixture().await;
        if kind != "busy" { drop(o); }
        match kind {
            "receipt_app" | "receipt_format" | "receipt_profile" => {
                let mut r=p.receipt.clone();
                match kind {
                    "receipt_app"=>r.application_id="com.lifeos.review.m2c".into(),
                    "receipt_format"=>r.format="unrecognized".into(),
                    _=>r.profile_id="not-an-A-profile".into(),
                }
                fs::write(p.root.join(RECEIPT),serde_json::to_vec(&r).unwrap()).unwrap();
            }
            "receipt_oversize"=>fs::write(p.root.join(RECEIPT),vec![b' ';16385]).unwrap(),
            "missing_lock"=>fs::remove_file(p.root.join(LOCK)).unwrap(),
            "mixed"=>fs::write(p.root.join(".v15-a-init.pending.db"),b"original mixed").unwrap(),
            "unknown_journal"=>{
                let path=p.root.join(format!("{DB}-journal"));
                fs::write(&path,[0u8;28]).unwrap();
                fs::set_permissions(path,fs::Permissions::from_mode(0o600)).unwrap();
            }
            _=>{}
        }
        let label=format!("P0-refuse-{kind}");
        let before=snapshot(&p,&format!("{label}-before"));
        let result=p0_child(&p.root,"unused",None,&label);
        assert_eq!(result["ready"],false,"{kind}");
        assert_eq!(result["sqlite_opens"],0,"{kind}");
        assert_eq!(result["recovery_attempted"],false,"{kind}");
        assert_eq!(before,snapshot(&p,&format!("{label}-after")),"{kind}");
    }
}

#[tokio::test]
async fn p0_new_process_real_journal_uses_limited_r1_or_preserves_unknown_original() {
    let (_t,p,o)=fixture().await;
    let m=moment(&o).await;
    let u=submit(&o,new_u(&m),LATER).await;
    let business=product_digest(&o).await;
    drop(o);
    crash(&p,"raw_hot","P0-real-journal-crash");
    let before=snapshot(&p,"P0-real-journal-before");
    let result=p0_child(&p.root,u.result_id.as_ref().unwrap(),None,"P0-real-journal");
    if result["ready"]==true {
        assert_eq!(result["business"],business);
        assert!(!p.root.join(format!("{DB}-journal")).exists());
        println!("P0 real journal: engine rollback and S3 verified on Linux, no replay");
    } else {
        assert_eq!(result["code"],"a_unknown_journal_preserved");
        assert_eq!(result["sqlite_opens"],0);
        assert_eq!(before,snapshot(&p,"P0-real-journal-unknown-preserved"));
        println!("P0 real journal: recovery not_run; unknown original preserved");
    }
}

fn ax10_record(label: &str, value: serde_json::Value) {
    println!("AX10 {label}: {value}");
    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::create_dir_all(&dir).unwrap();
        let path = PathBuf::from(dir).join(format!("{label}.json"));
        assert!(!path.exists(), "refuse evidence overwrite");
        fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    }
}
async fn ax10_sources(owner: &Owner) -> Vec<ReceiptView> {
    let mut result = vec![];
    for _ in 0..33 {
        result.push(moment(owner).await);
    }
    assert_eq!(
        result
            .iter()
            .map(|m| m.result_id.clone().unwrap())
            .collect::<BTreeSet<_>>()
            .len(),
        33
    );
    // Independently exclude stale/missing/duplicate sources as rejection reasons.
    let mut c = owner.read_connection().await.unwrap();
    for m in &result {
        let current: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM source_heads h JOIN source_revision_content c ON c.revision_id=h.current_revision_id WHERE h.id=? AND h.current_revision_id=? AND h.lifecycle_state='active')")
            .bind(&m.result_id).bind(&m.revision).fetch_one(&mut *c).await.unwrap();
        assert!(current);
    }
    c.close().await.unwrap();
    result
}
fn ax10_choices(sources: &[ReceiptView]) -> Vec<SourceChoice> {
    sources
        .iter()
        .enumerate()
        .map(|(n, m)| SourceChoice::Add {
            source: m.result_id.clone().unwrap(),
            revision: m.revision.clone().unwrap(),
            role: if n == 0 { "start" } else { "later" }.into(),
        })
        .collect()
}
fn ax10_refs_json(refs: &[Ref]) -> serde_json::Value {
    json!(refs.iter().map(|r| json!({"ordinal":r.ordinal,"role":r.role,"state":r.state,"source":r.source,"revision":r.revision})).collect::<Vec<_>>())
}
async fn ax10_receipts(owner: &Owner) -> std::collections::BTreeMap<String, serde_json::Value> {
    owner.operations().await.unwrap().into_iter().map(|r| (r.view.op_id.clone(),json!({
        "kind":r.kind,"state":r.view.state,"result_id":r.view.result_id,"revision":r.view.revision,
        "prepared_at":r.prepared_at,"settled_at":r.settled_at
    }))).collect()
}
async fn ax10_reject_count(
    owner: &Owner,
    profile: &SyntheticProfile,
    request: Request,
    label: &str,
    count: usize,
    removed: usize,
) {
    let (kind, expected_revision) = match &request {
        Request::Create { sources, .. } => {
            assert_eq!(sources.len(), count);
            ("u_create", None)
        }
        Request::Revise {
            id,
            expected,
            sources,
            ..
        } => {
            assert_eq!(sources.len(), count);
            assert_eq!(owner.get(id, None).await.unwrap().revision, *expected);
            ("u_revise", Some(expected.clone()))
        }
        _ => panic!("source count operation"),
    };
    let business_before = product_digest(owner).await;
    let receipts_before = ax10_receipts(owner).await;
    let raw_before = snapshot(profile, &format!("{label}-before"));
    // Begin must accept the otherwise valid target/intent. The count error is
    // required from the real Tx P/Tx E path, not a stale/start/duplicate error.
    let handle = owner.begin(&request).await.unwrap();
    let error = owner
        .submit(&handle, request, NEXT, Fault::None)
        .await
        .unwrap_err();
    assert_eq!(error.code, "a_source_count");
    let business_after = product_digest(owner).await;
    assert_eq!(business_before, business_after);
    let receipts_after = ax10_receipts(owner).await;
    assert_eq!(receipts_after.len(), receipts_before.len() + 1);
    for (id, value) in &receipts_before {
        assert_eq!(receipts_after.get(id), Some(value));
    }
    let added = receipts_after
        .iter()
        .filter(|(id, _)| !receipts_before.contains_key(*id))
        .collect::<Vec<_>>();
    assert_eq!(added.len(), 1);
    let (op, receipt) = added[0];
    assert_eq!(receipt["kind"], kind);
    assert_eq!(receipt["state"], "not_applied");
    assert_eq!(receipt["prepared_at"], NEXT);
    assert_eq!(receipt["settled_at"], NEXT);
    assert!(receipt["result_id"].is_null() && receipt["revision"].is_null());
    assert_eq!(owner.status(op).await.unwrap().state, "not_applied");
    let raw_after = snapshot(profile, &format!("{label}-after"));
    ax10_record(
        label,
        json!({"input_count":count,"removed_count":removed,"bound_count":count-removed,
        "expected_revision":expected_revision,"begin_accepted":true,"error":error.code,
        "business_before":business_before,"business_after":business_after,"business_unchanged":true,
        "old_receipts_unchanged":true,"new_receipt":{"op_id":op,"metadata":receipt},
        "raw_db_bytes_changed":raw_before.get(DB)!=raw_after.get(DB),
        "raw_change_is_expected_metadata_not_business_effect":true}),
    );
}

#[tokio::test]
async fn ax10_source_count_create_32_exact_readback_and_0_33_refusal() {
    let (_t, p, o) = fixture().await;
    let sources = ax10_sources(&o).await;
    let request = |sources| Request::Create {
        title: None,
        body: "AX10 legal synthetic understanding".into(),
        sources,
    };
    ax10_reject_count(&o, &p, request(vec![]), "AX10-create-0", 0, 0).await;
    let saved = submit(&o, request(ax10_choices(&sources[..32])), LATER).await;
    let id = saved.result_id.unwrap();
    let expected = sources[..32]
        .iter()
        .enumerate()
        .map(|(n, m)| Ref {
            ordinal: (n + 1) as i64,
            role: if n == 0 { "start" } else { "later" }.into(),
            state: "bound".into(),
            source: m.result_id.clone(),
            revision: m.revision.clone(),
        })
        .collect::<Vec<_>>();
    let current = o.get(&id, None).await.unwrap();
    assert_eq!(current.refs, expected);
    assert_eq!(current.seq, 1);
    assert_eq!(Some(current.revision.clone()), saved.revision);
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    assert_eq!(o.get(&id, None).await.unwrap(), current);
    ax10_record(
        "AX10-create-32",
        json!({"input_count":32,"removed_count":0,"bound_count":32,
        "readback_count":current.refs.len(),"understanding":id,"revision":current.revision,
        "refs":ax10_refs_json(&current.refs),"exact_source_revision_and_ordinal":true,"clean_reopen_equal":true,
        "receipt":o.status(&saved.op_id).await.unwrap().state}),
    );
    snapshot(&p, "AX10-create-32-readback");
    ax10_reject_count(
        &o,
        &p,
        request(ax10_choices(&sources)),
        "AX10-create-33",
        33,
        0,
    )
    .await;
}

#[tokio::test]
async fn ax10_source_count_revise_32_including_removed_and_0_33_refusal() {
    let (_t, p, o) = fixture().await;
    let sources = ax10_sources(&o).await;
    let initial = submit(
        &o,
        Request::Create {
            title: None,
            body: "AX10 initial understanding".into(),
            sources: ax10_choices(&sources[..32]),
        },
        LATER,
    )
    .await;
    let id = initial.result_id.unwrap();
    submit(
        &o,
        Request::DeleteMoment {
            id: sources[0].result_id.clone().unwrap(),
            expected: sources[0].revision.clone().unwrap(),
        },
        NEXT,
    )
    .await;
    let prior = o.get(&id, None).await.unwrap();
    assert_eq!(prior.refs.len(), 32);
    assert_eq!(
        prior.refs.iter().filter(|r| r.state == "removed").count(),
        1
    );
    assert_eq!(prior.refs[0].role, "start");
    assert!(prior.refs[0].source.is_none() && prior.refs[0].revision.is_none());
    let choices = (1..=32).map(SourceChoice::Keep).collect::<Vec<_>>();
    let revised = submit(
        &o,
        Request::Revise {
            id: id.clone(),
            expected: prior.revision,
            title: None,
            body: "AX10 legal revision retains removed".into(),
            sources: choices.clone(),
        },
        NEXT,
    )
    .await;
    let current = o.get(&id, None).await.unwrap();
    assert_eq!(current.seq, 2);
    assert_eq!(current.refs, prior.refs);
    assert_eq!(Some(current.revision.clone()), revised.revision);
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    assert_eq!(o.get(&id, None).await.unwrap(), current);
    ax10_record(
        "AX10-revise-32",
        json!({"input_count":32,"removed_count":1,"bound_count":31,
        "readback_count":current.refs.len(),"understanding":id,"revision":current.revision,
        "refs":ax10_refs_json(&current.refs),"exact_source_revision_and_ordinal":true,"clean_reopen_equal":true,
        "receipt":o.status(&revised.op_id).await.unwrap().state}),
    );
    snapshot(&p, "AX10-revise-32-readback");
    let request = |sources| Request::Revise {
        id: id.clone(),
        expected: current.revision.clone(),
        title: None,
        body: "AX10 otherwise legal revision".into(),
        sources,
    };
    ax10_reject_count(&o, &p, request(vec![]), "AX10-revise-0", 0, 0).await;
    let mut too_many = choices;
    too_many.push(SourceChoice::Add {
        source: sources[32].result_id.clone().unwrap(),
        revision: sources[32].revision.clone().unwrap(),
        role: "later".into(),
    });
    // One retained removed + 32 distinct, live bound refs. Ignoring removed
    // would incorrectly admit this otherwise legal 33-entry revision.
    assert_eq!(too_many.len(), 33);
    ax10_reject_count(&o, &p, request(too_many), "AX10-revise-33", 33, 1).await;
}

fn change_bundle(p: &SyntheticProfile, kind: &str, stash: &Path) {
    match kind {
        "receipt" => {
            let mut receipt = p.receipt.clone();
            receipt.ddl_digest = "0".repeat(64);
            fs::write(p.root.join(RECEIPT), serde_json::to_vec(&receipt).unwrap()).unwrap();
        }
        "journal" | "wal" => {
            let suffix = if kind == "journal" { "journal" } else { "wal" };
            fresh_file(&p.root.join(format!("{DB}-{suffix}")))
                .unwrap()
                .write_all(&[0; 512])
                .unwrap();
        }
        name => {
            let name = match name {
                "db_identity" => DB,
                "receipt_identity" => RECEIPT,
                "lock_identity" => LOCK,
                _ => panic!("case"),
            };
            let path = p.root.join(name);
            let bytes = fs::read(&path).unwrap();
            fs::rename(&path, stash.join("original")).unwrap();
            fresh_file(&path).unwrap().write_all(&bytes).unwrap();
        }
    }
}

#[tokio::test]
async fn f1_pending_settlement_changes_refuse_before_any_sqlite_open() {
    let mut failures = vec![];
    for kind in [
        "receipt",
        "journal",
        "wal",
        "db_identity",
        "receipt_identity",
        "lock_identity",
    ] {
        let (_t, p, o) = fixture().await;
        let req = Request::Moment {
            content: "F1 synthetic pending".into(),
        };
        let h = o.begin(&req).await.unwrap();
        assert!(o.submit(&h, req, AT, Fault::AfterP).await.is_err());
        let op = o.operations().await.unwrap()[0].view.op_id.clone();
        let stash = tempfile::tempdir().unwrap();
        change_bundle(&p, kind, stash.path());
        let before = snapshot(&p, &format!("F1-settle-{kind}-before"));
        let opens = o.sqlite_opens.load(Ordering::SeqCst);
        let result = o.resolve_pending(&op, LATER).await;
        let opened = o.sqlite_opens.load(Ordering::SeqCst) - opens;
        let preserved = before == snapshot(&p, &format!("F1-settle-{kind}-after"));
        println!(
            "F1 settle {kind}: rejected={} sqlite_opens={opened} preserved={preserved}",
            result.is_err()
        );
        if result.is_ok() || opened != 0 || !preserved {
            failures.push(kind);
        }
    }
    assert!(
        failures.is_empty(),
        "pending settlement gate failures: {failures:?}"
    );
}

#[tokio::test]
async fn f1_pending_to_effect_changes_refuse_before_any_further_sqlite_open() {
    let mut failures = vec![];
    for kind in [
        "receipt",
        "journal",
        "wal",
        "db_identity",
        "receipt_identity",
        "lock_identity",
    ] {
        let (_t, p, o) = fixture().await;
        let req = Request::Moment {
            content: "F1 no effect".into(),
        };
        let h = o.begin(&req).await.unwrap();
        let mark = Arc::new(AtomicUsize::new(usize::MAX));
        let saved = Arc::new(std::sync::Mutex::new(None));
        let stash = tempfile::tempdir().unwrap();
        let owner = &o;
        let result = o
            .submit_with_hook(&h, req, AT, Fault::None, |boundary, _| {
                let p = p.clone();
                let mark = mark.clone();
                let saved = saved.clone();
                let stash = stash.path().to_owned();
                async move {
                    if boundary == Boundary::AfterPending {
                        change_bundle(&p, kind, &stash);
                        *saved.lock().unwrap() =
                            Some(snapshot(&p, &format!("F1-effect-{kind}-before")));
                        mark.store(owner.sqlite_opens.load(Ordering::SeqCst), Ordering::SeqCst);
                    }
                }
            })
            .await;
        let opened = o.sqlite_opens.load(Ordering::SeqCst) - mark.load(Ordering::SeqCst);
        let preserved = saved.lock().unwrap().as_ref().unwrap()
            == &snapshot(&p, &format!("F1-effect-{kind}-after"));
        println!(
            "F1 effect {kind}: rejected={} sqlite_opens={opened} preserved={preserved}",
            result.is_err()
        );
        if result.is_ok() || opened != 0 || !preserved {
            failures.push(kind);
        }
    }
    assert!(
        failures.is_empty(),
        "pending-to-effect gate failures: {failures:?}"
    );
}

#[tokio::test]
async fn f2_unknown_commit_requires_exact_effect_and_preserves_unknown_without_replay() {
    let mut failures = vec![];
    for kind in [
        "receipt_result",
        "graph_body",
        "read_failure",
        "normal_ack_read_failure",
    ] {
        let (_t, p, o) = fixture().await;
        let m = moment(&o).await;
        let old = submit(&o, new_u(&m), LATER).await;
        let req = new_u(&m);
        let h = o.begin(&req).await.unwrap();
        let extra = Request::Moment {
            content: "must remain blocked".into(),
        };
        let extra_handle = o.begin(&extra).await.unwrap();
        let original_receipt = fs::read(p.root.join(RECEIPT)).unwrap();
        let op_saved = Arc::new(std::sync::Mutex::new(String::new()));
        let fault = if kind == "normal_ack_read_failure" {
            Fault::None
        } else {
            Fault::CommitOutcomeUnknown
        };
        let result=o.submit_with_hook(&h,req,NEXT,fault,|boundary,op| {
            let p=p.clone();let old=old.clone();let op_saved=op_saved.clone();
            async move {
                if boundary==Boundary::AfterCommit {
                    *op_saved.lock().unwrap()=op.clone();
                    if kind.ends_with("read_failure") {
                        change_bundle(&p,"receipt",Path::new("unused"));
                    } else {
                        let mut c=open(&p.root.join(DB),false).await.unwrap();
                        raw_sql("BEGIN IMMEDIATE; INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture')").execute(&mut *c).await.unwrap();
                        if kind=="receipt_result" {
                            sqlx::query("UPDATE a_operation_receipts SET result_id=?,result_revision_id=? WHERE op_id=?")
                                .bind(&old.result_id).bind(&old.revision).bind(&op).execute(&mut *c).await.unwrap();
                        } else {
                            // Raw corruption fixture only: restore the exact trigger SQL
                            // before S3, so neither the candidate DDL nor verifier is weakened.
                            let trigger_sql: String = sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type='trigger' AND name='a_content_immutable'")
                                .fetch_one(&mut *c).await.unwrap();
                            raw_sql("DROP TRIGGER a_content_immutable").execute(&mut *c).await.unwrap();
                            sqlx::query("UPDATE a_understanding_revision_content SET body='different but shape-valid synthetic effect' WHERE revision_id=(SELECT result_revision_id FROM a_operation_receipts WHERE op_id=?)")
                                .bind(&op).execute(&mut *c).await.unwrap();
                            raw_sql(&trigger_sql).execute(&mut *c).await.unwrap();
                        }
                        raw_sql("DELETE FROM v5_compatibility_write_guard; COMMIT").execute(&mut *c).await.unwrap();
                        verify_all(&mut c,&p.receipt).await.unwrap();
                        c.close().await.unwrap();
                    }
                    snapshot(&p,&format!("F2-{kind}-readback"));
                }
            }
        }).await;
        if kind.ends_with("read_failure") {
            fs::write(p.root.join(RECEIPT), &original_receipt).unwrap();
        }
        let before = snapshot(&p, &format!("F2-{kind}-before-next"));
        let blocked = o.submit(&extra_handle, extra, NEXT, Fault::None).await;
        let no_replay = before == snapshot(&p, &format!("F2-{kind}-after-next"));
        let unknown = result
            .as_ref()
            .err()
            .is_some_and(|e| e.code.contains("unknown"));
        println!(
            "F2 {kind}: unknown={unknown} next_blocked={} unchanged={no_replay}",
            blocked.is_err()
        );
        if !unknown || blocked.is_ok() || !no_replay {
            failures.push(kind)
        }
        if !kind.ends_with("read_failure") {
            let op = op_saved.lock().unwrap().clone();
            let status_rejects = o.status(&op).await.is_err();
            let listing_rejects = o.operations().await.is_err();
            println!(
                "F2 {kind}: status_rejects={status_rejects} listing_rejects={listing_rejects}"
            );
            if !status_rejects || !listing_rejects {
                failures.push(kind)
            }
        } else {
            // Restoring only the external receipt enables an exact, read-only
            // proof of the already committed effect, never mutation replay.
            let op = op_saved.lock().unwrap().clone();
            assert_eq!(o.status(&op).await.unwrap().state, "committed_current");
            assert_eq!(before, snapshot(&p, &format!("F2-{kind}-proved")));
        }
    }
    assert!(
        failures.is_empty(),
        "uncertain commit failures: {failures:?}"
    );
}

#[tokio::test]
async fn f2_ack_loss_exact_readback_clears_unknown_once_without_replay() {
    let (_t, p, o) = fixture().await;
    let req = Request::Moment {
        content: "F2 durable ACK loss".into(),
    };
    let h = o.begin(&req).await.unwrap();
    assert!(o
        .submit(&h, req.clone(), AT, Fault::AfterCommitAck)
        .await
        .unwrap_err()
        .code
        .contains("unknown"));
    let before = snapshot(&p, "F2-ack-before");
    let records = o.operations().await.unwrap();
    assert_eq!(records.len(), 1);
    let op = &records[0].view.op_id;
    assert_eq!(o.status(op).await.unwrap().state, "committed_current");
    assert!(o.submit_by_op_id(op).await.is_err());
    assert!(o.submit(&h, req, AT, Fault::None).await.is_err());
    assert_eq!(before, snapshot(&p, "F2-ack-after"));
    submit(
        &o,
        Request::Moment {
            content: "allowed only after proof".into(),
        },
        LATER,
    )
    .await;
    let req = Request::Moment {
        content: "exact uncertain commit".into(),
    };
    let h = o.begin(&req).await.unwrap();
    let view = o
        .submit(&h, req, NEXT, Fault::CommitOutcomeUnknown)
        .await
        .unwrap();
    assert_eq!(view.state, "committed_current");
    assert!(o.submit_by_op_id(&view.op_id).await.is_err());
}

#[tokio::test]
async fn f3_first_revision_zero_start_rejected_by_writer_and_graph_gate() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let mut req = new_u(&m);
    if let Request::Create { sources, .. } = &mut req {
        if let SourceChoice::Add { role, .. } = &mut sources[0] {
            *role = "later".into()
        }
    }
    let h = o.begin(&req).await.unwrap();
    assert!(o
        .submit(&h, req, LATER, Fault::None)
        .await
        .unwrap_err()
        .code
        .contains("start_source"));
    let u = submit(&o, new_u(&m), LATER).await;
    let mut c = open(&p.root.join(DB), false).await.unwrap();
    raw_sql(
        "BEGIN IMMEDIATE; INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture')",
    )
    .execute(&mut *c)
    .await
    .unwrap();
    sqlx::query("UPDATE a_understanding_revision_sources SET role='later' WHERE understanding_revision_id=?")
        .bind(&u.revision).execute(&mut *c).await.unwrap();
    raw_sql("DELETE FROM v5_compatibility_write_guard; COMMIT")
        .execute(&mut *c)
        .await
        .unwrap();
    let rejected = verify_all(&mut c, &p.receipt).await.is_err();
    c.close().await.unwrap();
    snapshot(&p, "F3-first-zero-start");
    println!("F3 writer rejects zero start=true; complete graph rejects={rejected}");
    assert!(rejected, "S3 must reject a first revision with zero start");
}

#[tokio::test]
async fn f3_later_no_start_and_all_removed_remain_revisable() {
    let (_t, p, o) = fixture().await;
    let one = moment(&o).await;
    let two = moment(&o).await;
    let mut req = new_u(&one);
    if let Request::Create { sources, .. } = &mut req {
        sources.push(SourceChoice::Add {
            source: two.result_id.clone().unwrap(),
            revision: two.revision.clone().unwrap(),
            role: "later".into(),
        });
    }
    let u = submit(&o, req, LATER).await;
    let id = u.result_id.unwrap();
    let u = submit(
        &o,
        Request::Revise {
            id: id.clone(),
            expected: u.revision.unwrap(),
            title: None,
            body: "later without start".into(),
            sources: vec![SourceChoice::Keep(2)],
        },
        NEXT,
    )
    .await;
    for m in [one, two] {
        submit(
            &o,
            Request::DeleteMoment {
                id: m.result_id.unwrap(),
                expected: m.revision.unwrap(),
            },
            NEXT,
        )
        .await;
    }
    let current = o.get(&id, None).await.unwrap();
    assert_eq!(current.refs[0].role, "later");
    assert_eq!(current.refs[0].state, "removed");
    let u = submit(
        &o,
        Request::Revise {
            id: id.clone(),
            expected: u.revision.unwrap(),
            title: None,
            body: "all removed still editable".into(),
            sources: vec![SourceChoice::Keep(1)],
        },
        NEXT,
    )
    .await;
    assert_eq!(o.get(&id, None).await.unwrap().seq, 3);
    assert_eq!(
        o.get(&id, None).await.unwrap().revision,
        u.revision.unwrap()
    );
    snapshot(&p, "F3-later-all-removed");
}
#[tokio::test]
async fn read_snapshot_holds_normal_sqlite_lock_until_closed_without_persistent_writes() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    submit(&o, new_u(&m), LATER).await;
    let before = snapshot(&p, "READ-snapshot-before");
    let reader = o.read_connection().await.unwrap();
    let mut other = open(&p.root.join(DB), false).await.unwrap();
    let blocked = raw_sql("BEGIN EXCLUSIVE").execute(&mut *other).await;
    assert!(blocked.is_err());
    reader.close().await.unwrap();
    raw_sql("BEGIN EXCLUSIVE; ROLLBACK")
        .execute(&mut *other)
        .await
        .unwrap();
    other.close().await.unwrap();
    assert_eq!(before, snapshot(&p, "READ-snapshot-after"));
}
#[tokio::test]
async fn receipt_null_kind_with_valid_result_ids_must_be_rejected() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let mut c = open(&p.root.join(DB), false).await.unwrap();
    let inserted=sqlx::query("INSERT INTO a_operation_receipts(op_id,kind,state,prepared_at,settled_at,result_id,result_revision_id,result_removed) VALUES (?,'moment_create','committed',?,?,?,?,0)")
        .bind(format!("ua_{}","2".repeat(32))).bind(AT).bind(AT).bind(&m.result_id).bind(&m.revision).execute(&mut *c).await;
    if inserted.is_ok() {
        let accepted_by_verifier = verify_all(&mut c, &p.receipt).await.is_ok();
        c.close().await.unwrap();
        snapshot(&p, "malformed-committed-null-kind");
        panic!("committed receipt with NULL result kind accepted by DDL; verifier accepted={accepted_by_verifier}")
    }
    c.close().await.unwrap();
}
#[tokio::test]
async fn receipt_committed_null_result_must_be_rejected_by_exact_ddl() {
    let (_t, p, o) = fixture().await;
    let mut c = open(&p.root.join(DB), false).await.unwrap();
    let inserted=sqlx::query("INSERT INTO a_operation_receipts(op_id,kind,state,prepared_at,settled_at,result_removed) VALUES (?,'moment_create','committed',?,?,0)")
        .bind(format!("ua_{}","1".repeat(32))).bind(AT).bind(AT).execute(&mut *c).await;
    if inserted.is_ok() {
        let accepted_by_verifier = verify_all(&mut c, &p.receipt).await.is_ok();
        c.close().await.unwrap();
        snapshot(&p, "malformed-committed-null-result");
        panic!("committed receipt with no result accepted by DDL; verifier accepted={accepted_by_verifier}")
    }
    c.close().await.unwrap();
    drop(o);
}
async fn fixture() -> (TempDir, SyntheticProfile, Owner) {
    let temp = tempfile::tempdir().unwrap();
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let p = initialize(temp.path(), AT).await.unwrap();
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    (temp, p, o)
}
async fn submit(owner: &Owner, request: Request, at: &str) -> ReceiptView {
    let h = owner.begin(&request).await.unwrap();
    owner.submit(&h, request, at, Fault::None).await.unwrap()
}
async fn moment(owner: &Owner) -> ReceiptView {
    submit(
        owner,
        Request::Moment {
            content: "synthetic source".into(),
        },
        AT,
    )
    .await
}
fn new_u(m: &ReceiptView) -> Request {
    Request::Create {
        title: Some("  ".into()),
        body: "本人自寫的合成理解".into(),
        sources: vec![SourceChoice::Add {
            source: m.result_id.clone().unwrap(),
            revision: m.revision.clone().unwrap(),
            role: "start".into(),
        }],
    }
}
fn snapshot(p: &SyntheticProfile, label: &str) -> BTreeMap<String, String> {
    let mut hashes = BTreeMap::new();
    let mut metadata = serde_json::Map::new();
    let destination = std::env::var_os("AF1_EVIDENCE_DIR").map(|d| PathBuf::from(d).join(label));
    if let Some(d) = &destination {
        assert!(!d.exists(), "refuse evidence overwrite");
        fs::create_dir_all(d).unwrap()
    }
    for e in fs::read_dir(&p.root).unwrap() {
        let e = e.unwrap();
        let name = e.file_name().to_str().unwrap().to_string();
        let meta = fs::symlink_metadata(e.path()).unwrap();
        metadata.insert(name.clone(),json!({"size":meta.len(),"mode":meta.permissions().mode(),"uid":meta.uid(),"gid":meta.gid(),"dev":meta.dev(),"inode":meta.ino(),"links":meta.nlink(),"regular":meta.is_file(),"symlink":meta.file_type().is_symlink()}));
        let digest = if meta.is_file() {
            let bytes = fs::read(e.path()).unwrap();
            if let Some(d) = &destination {
                fs::write(d.join(&name), &bytes).unwrap()
            }
            sha256_hex(&bytes)
        } else {
            "nonregular".into()
        };
        hashes.insert(name, digest);
    }
    if let Some(d) = destination {
        fs::write(
            d.join("HASHES.json"),
            serde_json::to_vec_pretty(&hashes).unwrap(),
        )
        .unwrap();
        fs::write(
            d.join("METADATA.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap()
    }
    hashes
}
fn trace_admission(label: &str, e: &AdmissionFailure) {
    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(PathBuf::from(dir).join(format!("{label}.admission.json")),serde_json::to_vec_pretty(&json!({"code":e.code,"sqlite_open_attempts":e.sqlite_opens,"recovery_attempted":e.recovery_attempted})).unwrap()).unwrap();
    }
}
fn child(
    profile: &SyntheticProfile,
    mode: &str,
    label: &str,
    signal: Option<&Path>,
) -> std::process::Child {
    let output = std::env::var_os("AF1_EVIDENCE_DIR")
        .map(|d| PathBuf::from(d).join(format!("{label}.child.log")));
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "schema_v5_migration::a_f1_host::tests::subprocess_fixture",
            "--ignored",
            "--nocapture",
        ])
        .env("AF1_CHILD_MODE", mode)
        .env("AF1_CHILD_ROOT", &profile.root)
        .env(
            "AF1_CHILD_RECEIPT",
            serde_json::to_string(&profile.receipt).unwrap(),
        )
        .env(
            "AF1_CHILD_IDENTITIES",
            serde_json::to_string(&profile.identities).unwrap(),
        );
    if let Some(signal) = signal {
        command.env("AF1_SIGNAL", signal);
    }
    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(
            PathBuf::from(dir).join(format!("{label}.command.txt")),
            format!("{command:?}\n"),
        )
        .unwrap();
    }
    if let Some(p) = output {
        let f = fresh_file(&p).unwrap();
        command
            .stdout(Stdio::from(f.try_clone().unwrap()))
            .stderr(Stdio::from(f));
    }
    command.spawn().unwrap()
}
fn crash(p: &SyntheticProfile, mode: &str, label: &str) {
    use std::os::unix::process::ExitStatusExt;
    let status = child(p, mode, label, None).wait().unwrap();
    assert_eq!(status.signal(), Some(6));
    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(PathBuf::from(dir).join(format!("{label}.exit.json")),serde_json::to_vec(&json!({"signal":status.signal(),"exit_code":status.code(),"mode":mode,"expected":"controlled SIGABRT"})).unwrap()).unwrap();
    }
}
async fn raw_hot(p: &SyntheticProfile, cooperative: bool) {
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .open(p.root.join(LOCK))
        .unwrap();
    if cooperative {
        file_lock::try_lock(&lock).unwrap();
    }
    let mut c = open(&p.root.join(DB), false).await.unwrap();
    raw_sql("PRAGMA cache_size=1; PRAGMA cache_spill=ON; BEGIN IMMEDIATE; CREATE TABLE fixture_uncommitted(payload BLOB); INSERT INTO fixture_uncommitted VALUES(zeroblob(524288));")
        .execute(&mut *c).await.unwrap();
    // Real SQLite pager has spilled; abort without any application cleanup/rollback.
    std::process::abort()
}
#[test]
#[ignore = "subprocess fault/locking helper; not an independent acceptance case"]
fn subprocess_fixture() {
    let mode = std::env::var("AF1_CHILD_MODE").unwrap();
    let p = SyntheticProfile {
        root: std::env::var_os("AF1_CHILD_ROOT").unwrap().into(),
        receipt: serde_json::from_str(&std::env::var("AF1_CHILD_RECEIPT").unwrap()).unwrap(),
        identities: serde_json::from_str(&std::env::var("AF1_CHILD_IDENTITIES").unwrap()).unwrap(),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        if let Some(stage)=mode.strip_prefix("finish_") {
            let control=ControlledSyntheticRoot::fixture_native_context(&p.root);
            super::pending_finish::complete_with_hook(&control,NEXT,|point|{if point==stage{std::process::abort()}Ok(())}).await.unwrap();return
        }
        if let Some(stage)=mode.strip_prefix("repair_") {
            let control=ControlledSyntheticRoot::fixture_native_context(&p.root);
            init_repair::complete_with_hook(&control,AT,|point|{if point==stage{std::process::abort()}Ok(())}).await.unwrap();return
        }
        if let Some(stage)=mode.strip_prefix("init_"){
            initialize_with_hook(&p.root,AT,|point|{if point==stage{std::process::abort()}Ok(())}).await.unwrap();return
        }
        if mode=="platform_raw_hot_race" {
            assert!(platform_fixture_worker::profile(&p.root,"raw_hot_race").unwrap().is_none());
            raw_hot(&p,false).await;return
        }
        if mode=="raw_hot" || mode=="raw_hot_race" {raw_hot(&p,mode=="raw_hot").await;return}
        if mode=="sqlite_busy" {
            let mut c=open(&p.root.join(DB),false).await.unwrap();raw_sql("BEGIN EXCLUSIVE").execute(&mut *c).await.unwrap();
            fs::write(std::env::var_os("AF1_SIGNAL").unwrap(),b"ready").unwrap();std::thread::park();return
        }
        let o=admit(&p,Recovery::Preserve).await.unwrap();
        if mode=="os_lock" {fs::write(std::env::var_os("AF1_SIGNAL").unwrap(),b"ready").unwrap();std::thread::park();return}
        if mode.starts_with("p_")||mode.starts_with("e_"){
            let mut c=o.read_connection().await.unwrap();
            let (source,revision):(String,String)=sqlx::query_as("SELECT id,current_revision_id FROM source_heads WHERE lifecycle_state='active' ORDER BY id LIMIT 1").fetch_one(&mut *c).await.unwrap();
            let (uid,ur):(String,String)=sqlx::query_as("SELECT id,current_revision_id FROM a_understanding_heads ORDER BY id LIMIT 1").fetch_one(&mut *c).await.unwrap();c.close().await.unwrap();
            let req=match &mode[2..]{
                "u_create"=>Request::Create{title:None,body:"x".repeat(32768),sources:vec![SourceChoice::Add{source,revision,role:"start".into()}]},
                "u_revise"=>Request::Revise{id:uid,expected:ur,title:None,body:"x".repeat(32768),sources:vec![SourceChoice::Keep(1)]},
                "u_delete"=>Request::DeleteUnderstanding{id:uid,expected:ur},
                "moment_create_linked"=>Request::LinkedMoment{content:"x".repeat(32768),understanding:uid,expected:ur},
                "moment_correct"=>Request::CorrectMoment{id:source,expected:revision,content:"x".repeat(32768)},
                "moment_delete"=>Request::DeleteMoment{id:source,expected:revision},
                _=>Request::Moment{content:"x".repeat(32768)},
            };
            let handle=o.begin(&req).await.unwrap();o.submit(&handle,req,NEXT,if mode.starts_with("p_"){Fault::CrashAfterP}else{Fault::CrashBeforeCommit}).await.unwrap();return
        }
        let r=Request::Moment{content:"x".repeat(32768)};let h=o.begin(&r).await.unwrap();
        o.submit(&h,r,LATER,if mode=="tx_crash"{Fault::CrashBeforeCommit}else{Fault::CrashAfterCommit}).await.unwrap();
    });
}

#[tokio::test]
async fn ax01_two_revisions_nullable_title_exact_refs_reopen_and_deleted_source_still_editable() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let u = submit(&o, new_u(&m), LATER).await;
    let id = u.result_id.as_ref().unwrap();
    let first = o.get(id, None).await.unwrap();
    assert_eq!(first.title, None);
    assert_eq!(first.refs[0].revision, m.revision);
    let revised = submit(
        &o,
        Request::Revise {
            id: id.clone(),
            expected: first.revision.clone(),
            title: None,
            body: "本人修訂的合成理解".into(),
            sources: vec![SourceChoice::Keep(1)],
        },
        NEXT,
    )
    .await;
    assert_eq!(
        o.status(&u.op_id).await.unwrap().state,
        "committed_superseded"
    );
    assert!(o.get(id, Some(&first.revision)).await.unwrap() == first);
    let corrected = submit(
        &o,
        Request::CorrectMoment {
            id: m.result_id.clone().unwrap(),
            expected: m.revision.clone().unwrap(),
            content: "corrected synthetic source".into(),
        },
        LATER,
    )
    .await;
    assert_eq!(o.get(id, None).await.unwrap().refs[0].revision, m.revision);
    submit(
        &o,
        Request::DeleteMoment {
            id: m.result_id.clone().unwrap(),
            expected: corrected.revision.unwrap(),
        },
        NEXT,
    )
    .await;
    assert_eq!(
        o.status(&m.op_id).await.unwrap().state,
        "committed_result_removed"
    );
    let current = o.get(id, None).await.unwrap();
    assert_eq!(current.refs[0].state, "removed");
    assert_eq!(current.refs[0].source, None);
    submit(
        &o,
        Request::Revise {
            id: id.clone(),
            expected: revised.revision.unwrap(),
            title: None,
            body: "來源已移除，我仍可修訂自己的理解".into(),
            sources: vec![SourceChoice::Keep(1)],
        },
        AT,
    )
    .await;
    assert!(o.by_moment(m.result_id.as_ref().unwrap()).await.is_err());
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    let last = o.get(id, None).await.unwrap();
    assert_eq!(last.seq, 3);
    assert_eq!(last.refs[0].state, "removed");
    snapshot(&p, "AX01-final");
}
#[tokio::test]
async fn w01_link_failure_rolls_back_core_and_ax02_link_does_not_change_understanding() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let u = submit(&o, new_u(&m), LATER).await;
    let id = u.result_id.unwrap();
    let before = o.get(&id, None).await.unwrap();
    let req = Request::LinkedMoment {
        content: "new linked source".into(),
        understanding: id.clone(),
        expected: before.revision.clone(),
    };
    let h = o.begin(&req).await.unwrap();
    assert!(o
        .submit(&h, req.clone(), NEXT, Fault::AfterCreate)
        .await
        .unwrap_err()
        .code
        .contains("after_create"));
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM source_heads")
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        count(
            &mut c,
            "SELECT COUNT(*) FROM a_understanding_followup_links"
        )
        .await
        .unwrap(),
        0
    );
    c.close().await.unwrap();
    assert!(o.get(&id, None).await.unwrap() == before);
    snapshot(&p, "W01-rolled-back");
    let linked = submit(&o, req, NEXT).await;
    assert!(o.get(&id, None).await.unwrap() == before);
    assert_eq!(
        o.by_moment(linked.result_id.as_ref().unwrap())
            .await
            .unwrap(),
        vec![id]
    );
}
#[tokio::test]
async fn w02_delete_scrub_failure_rolls_back_refs_links_core_and_receipt_ids() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let u = submit(&o, new_u(&m), LATER).await;
    let before = o.get(u.result_id.as_ref().unwrap(), None).await.unwrap();
    let r = Request::DeleteMoment {
        id: m.result_id.clone().unwrap(),
        expected: m.revision.clone().unwrap(),
    };
    let h = o.begin(&r).await.unwrap();
    assert!(o.submit(&h, r, NEXT, Fault::AfterScrub).await.is_err());
    assert!(o.get(&before.id, None).await.unwrap() == before);
    assert_eq!(o.status(&m.op_id).await.unwrap().state, "committed_current");
    let request = Request::DeleteMoment {
        id: m.result_id.clone().unwrap(),
        expected: m.revision.clone().unwrap(),
    };
    let h = o.begin(&request).await.unwrap();
    assert!(o
        .submit(&h, request, NEXT, Fault::DuringCoreDelete)
        .await
        .unwrap_err()
        .code
        .contains("AfterArtifactCascade"));
    assert!(o.get(&before.id, None).await.unwrap() == before);
    assert_eq!(o.status(&m.op_id).await.unwrap().state, "committed_current");
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM experience_entries")
            .await
            .unwrap(),
        1
    );
    c.close().await.unwrap();
    snapshot(&p, "W02-rolled-back");
    assert!(o
        .begin(&Request::DeleteMoment {
            id: m.result_id.unwrap(),
            expected: "stale".into()
        })
        .await
        .is_err());
    assert!(o
        .begin(&Request::DeleteMoment {
            id: "missing".into(),
            expected: "missing".into()
        })
        .await
        .is_err());
}
#[tokio::test]
async fn w03_precommit_rollback_and_durable_ack_loss_are_not_replayed() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let r = new_u(&m);
    let h = o.begin(&r).await.unwrap();
    assert!(o
        .submit(&h, r.clone(), LATER, Fault::BeforeCommit)
        .await
        .is_err());
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM a_understanding_heads")
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        count(
            &mut c,
            "SELECT COUNT(*) FROM a_operation_receipts WHERE state='not_applied'"
        )
        .await
        .unwrap(),
        1
    );
    c.close().await.unwrap();
    let h = o.begin(&r).await.unwrap();
    assert!(o.submit(&h, r, LATER, Fault::AfterCommitAck).await.is_err());
    let blocked = Request::Moment {
        content: "must remain blocked until status proof".into(),
    };
    let handle = o.begin(&blocked).await.unwrap();
    assert!(o
        .submit(&handle, blocked, NEXT, Fault::None)
        .await
        .unwrap_err()
        .code
        .contains("unknown_preserved"));
    let mut c = o.read_connection().await.unwrap();
    let op: String = sqlx::query_scalar(
        "SELECT op_id FROM a_operation_receipts WHERE kind='u_create' AND state='committed'",
    )
    .fetch_one(&mut *c)
    .await
    .unwrap();
    c.close().await.unwrap();
    assert_eq!(o.status(&op).await.unwrap().state, "committed_current");
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    assert_eq!(o.status(&op).await.unwrap().state, "committed_current");
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM a_understanding_heads")
            .await
            .unwrap(),
        1
    );
    c.close().await.unwrap();
    snapshot(&p, "W03-ack-readback");
}
#[tokio::test]
async fn ax04_concurrent_same_handle_shares_once_other_inputs_old_handles_and_op_ids_rejected() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let r = new_u(&m);
    let h = o.begin(&r).await.unwrap();
    let (a, b) = tokio::join!(
        o.submit(&h, r.clone(), LATER, Fault::None),
        o.submit(&h, r.clone(), LATER, Fault::None)
    );
    let a = a.unwrap();
    assert_eq!(a, b.unwrap());
    assert!(o.submit(&h, r, LATER, Fault::None).await.is_err());
    assert!(o.submit_by_op_id(&a.op_id).await.is_err());
    let r = Request::Moment {
        content: "one".into(),
    };
    let changed = Request::Moment {
        content: "two".into(),
    };
    let h = o.begin(&r).await.unwrap();
    let (a, b) = tokio::join!(
        o.submit(&h, r, LATER, Fault::None),
        o.submit(&h, changed, LATER, Fault::None)
    );
    assert!(a.is_ok());
    assert!(b.unwrap_err().code.contains("input_mismatch"));
    let abandoned = o
        .begin(&Request::Moment {
            content: "draft".into(),
        })
        .await
        .unwrap();
    o.abandon(&abandoned).await.unwrap();
    assert!(o
        .submit(
            &abandoned,
            Request::Moment {
                content: "draft".into()
            },
            NEXT,
            Fault::None
        )
        .await
        .is_err());
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    assert!(o
        .submit(
            &h,
            Request::Moment {
                content: "one".into()
            },
            NEXT,
            Fault::None
        )
        .await
        .is_err());
    snapshot(&p, "AX04-final");
}
#[tokio::test]
async fn ax05_pending_unknown_requires_proof_before_not_applied_terminal_ack_and_not_found() {
    let (_t, p, o) = fixture().await;
    let r = Request::Moment {
        content: "not saved".into(),
    };
    let h = o.begin(&r).await.unwrap();
    assert!(o.submit(&h, r, AT, Fault::AfterP).await.is_err());
    let pending = o.operations().await.unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, "moment_create");
    assert_eq!(pending[0].prepared_at, AT);
    assert!(pending[0].settled_at.is_none());
    let op = pending[0].view.op_id.clone();
    assert_eq!(o.status(&op).await.unwrap().state, "unknown");
    assert!(o.acknowledge(&op, true).await.is_err());
    let next = Request::Moment {
        content: "blocked".into(),
    };
    let h = o.begin(&next).await.unwrap();
    assert!(o.submit(&h, next, LATER, Fault::None).await.is_err());
    drop(o);
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    assert_eq!(o.operations().await.unwrap()[0].view.state, "unknown");
    o.resolve_pending(&op, LATER).await.unwrap();
    assert_eq!(
        o.operations().await.unwrap()[0].settled_at.as_deref(),
        Some(LATER)
    );
    assert_eq!(o.status(&op).await.unwrap().state, "not_applied");
    assert!(o.acknowledge(&op, false).await.is_err());
    o.acknowledge(&op, true).await.unwrap();
    assert!(o.operations().await.unwrap().is_empty());
    assert_eq!(o.status(&op).await.unwrap().state, "not_found");
    assert!(o.submit_by_op_id(&op).await.is_err());
    snapshot(&p, "AX05-final");
}
#[tokio::test]
async fn ax06_receipt_capacity_64_no_ttl_and_explicit_terminal_release() {
    let (_t, p, o) = fixture().await;
    for _ in 0..64 {
        moment(&o).await;
    }
    assert_eq!(o.operations().await.unwrap().len(), 64);
    let before = snapshot(&p, "AX06-capacity-before");
    let r = Request::Moment {
        content: "capacity reject".into(),
    };
    let h = o.begin(&r).await.unwrap();
    assert!(o
        .submit(&h, r, NEXT, Fault::None)
        .await
        .unwrap_err()
        .code
        .contains("capacity"));
    assert_eq!(before, snapshot(&p, "AX06-capacity-after"));
    let mut c = o.read_connection().await.unwrap();
    let id: String =
        sqlx::query_scalar("SELECT op_id FROM a_operation_receipts ORDER BY op_id LIMIT 1")
            .fetch_one(&mut *c)
            .await
            .unwrap();
    c.close().await.unwrap();
    o.acknowledge(&id, true).await.unwrap();
    moment(&o).await;
}
#[tokio::test]
async fn ax08_delete_preview_drift_complete_purge_and_source_preservation() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let u = submit(&o, new_u(&m), LATER).await;
    let id = u.result_id.clone().unwrap();
    let deletion = Request::DeleteMoment {
        id: m.result_id.clone().unwrap(),
        expected: m.revision.clone().unwrap(),
    };
    let stale = o.begin(&deletion).await.unwrap();
    submit(&o, new_u(&m), LATER).await;
    assert!(o
        .submit(&stale, deletion, NEXT, Fault::None)
        .await
        .unwrap_err()
        .code
        .contains("stale_preview"));
    let deletion = Request::DeleteUnderstanding {
        id: id.clone(),
        expected: u.revision.clone().unwrap(),
    };
    submit(&o, deletion, NEXT).await;
    assert!(o.get(&id, None).await.is_err());
    assert_eq!(
        o.status(&u.op_id).await.unwrap().state,
        "committed_result_removed"
    );
    assert_eq!(o.status(&m.op_id).await.unwrap().state, "committed_current");
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM experience_entries")
            .await
            .unwrap(),
        1
    );
    c.close().await.unwrap();
    snapshot(&p, "AX08-final");
}
#[tokio::test]
async fn ax09_10_drafts_do_not_write_utf8_limits_cursor_and_cross_head_revision_reject() {
    let (_t, p, o) = fixture().await;
    let m = moment(&o).await;
    let before = snapshot(&p, "AX09-before");
    let r = new_u(&m);
    let h = o.begin(&r).await.unwrap();
    o.abandon(&h).await.unwrap();
    assert_eq!(before, snapshot(&p, "AX09-after"));
    for (title, body) in [
        (Some("x".repeat(512)), "valid".into()),
        (None, "x".repeat(32769)),
        (None, " \u{2003} ".into()),
        (None, "invalid\0text".into()),
    ] {
        let mut req = new_u(&m);
        if let Request::Create {
            title: t, body: b, ..
        } = &mut req
        {
            *t = title;
            *b = body
        }
        let h = o.begin(&req).await.unwrap();
        assert!(o.submit(&h, req, LATER, Fault::None).await.is_err());
    }
    let first = submit(&o, new_u(&m), LATER).await;
    let second = submit(&o, new_u(&m), NEXT).await;
    let mut boundary = new_u(&m);
    let expected_title = format!("{}a", "字".repeat(85));
    let expected_body = format!("{}ab", "字".repeat(10922));
    assert_eq!(expected_title.len(), 256);
    assert_eq!(expected_body.len(), 32768);
    if let Request::Create { title, body, .. } = &mut boundary {
        *title = Some(expected_title.clone());
        *body = expected_body.clone();
    }
    let saved = submit(&o, boundary, NEXT).await;
    let read = o
        .get(saved.result_id.as_ref().unwrap(), None)
        .await
        .unwrap();
    assert!(read.title == Some(expected_title) && read.body == expected_body);
    assert!(o
        .get(
            second.result_id.as_ref().unwrap(),
            first.revision.as_deref()
        )
        .await
        .is_err());
    assert!(o.list(0, None).await.is_err());
    let (ids, cursor) = o.list(1, None).await.unwrap();
    assert_eq!(ids.len(), 1);
    let (more, _) = o.list(1, cursor.as_ref()).await.unwrap();
    assert_eq!(more.len(), 1);
    assert_ne!(ids, more);
    let mut cursor = cursor.unwrap();
    cursor.scope = "different-range".into();
    assert!(o.list(1, Some(&cursor)).await.is_err());
}
#[tokio::test]
async fn w04_a_and_v5_cross_reject_without_relaxing_original_gates() {
    let (_t, p, o) = fixture().await;
    let mut c = open(&p.root.join(DB), true).await.unwrap();
    assert!(experience_write::verify_exact_v5(&mut c).await.is_err());
    assert!(direct_init::verify_direct_fresh_connection(&mut c)
        .await
        .is_err());
    c.close().await.unwrap();
    drop(o);
    let v = tempfile::tempdir().unwrap();
    let path = v.path().join("v5.db");
    direct_init::initialize_direct_fresh_v5(direct_init::DirectInitRequest {
        path: &path,
        application_id: "com.lifeos.review.m2b",
        initialized_at: AT,
        failure_point: direct_init::DirectInitFailurePoint::None,
    })
    .await
    .unwrap();
    let mut c = open(&path, true).await.unwrap();
    assert!(verify_all(&mut c, &p.receipt).await.is_err());
    c.close().await.unwrap();
}
#[tokio::test]
async fn r01_real_tx_crash_r0_preserves_r1_engine_rolls_back_and_ack_crash_reads_once() {
    let (_t, p, o) = fixture().await;
    drop(o);
    crash(&p, "tx_crash", "R01-tx-crash");
    assert!(p.root.join(format!("{DB}-journal")).exists());
    let before = snapshot(&p, "R01-hot-before");
    let e = admit(&p, Recovery::Preserve).await.err().unwrap();
    trace_admission("R01-r0", &e);
    assert_eq!(e.sqlite_opens, 0);
    assert!(!e.recovery_attempted);
    assert_eq!(e.code, "blocked_recovery_not_authorized");
    assert_eq!(before, snapshot(&p, "R01-r0-preserved"));
    let o = admit(&p, Recovery::TrustedR1).await.unwrap();
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM source_heads")
            .await
            .unwrap(),
        0
    );
    let op: String =
        sqlx::query_scalar("SELECT op_id FROM a_operation_receipts WHERE state='pending'")
            .fetch_one(&mut *c)
            .await
            .unwrap();
    c.close().await.unwrap();
    assert_eq!(o.status(&op).await.unwrap().state, "unknown");
    o.resolve_pending(&op, LATER).await.unwrap();
    drop(o);
    snapshot(&p, "R01-recovered-no-replay");
    crash(&p, "ack_crash", "R01-ack-crash");
    let o = admit(&p, Recovery::Preserve).await.unwrap();
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT COUNT(*) FROM source_heads")
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        count(
            &mut c,
            "SELECT COUNT(*) FROM a_operation_receipts WHERE state='committed'"
        )
        .await
        .unwrap(),
        1
    );
    c.close().await.unwrap();
    snapshot(&p, "R01-ack-reopened");
}
#[tokio::test]
async fn r02_external_mismatch_and_r04_unknown_sidecars_never_open_sqlite() {
    let (_t, p, o) = fixture().await;
    drop(o);
    for name in [
        "v15-a-synthetic.db-wal",
        "v15-a-synthetic.db-shm",
        "v15-a-synthetic.db-journal",
        "v15-a-synthetic.db-mj-unknown",
    ] {
        fs::write(p.root.join(name), b"not a known journal").unwrap();
        let before = snapshot(&p, &format!("R04-{name}-before"));
        let e = admit(&p, Recovery::TrustedR1).await.err().unwrap();
        trace_admission(&format!("R04-{name}"), &e);
        assert_eq!(e.sqlite_opens, 0);
        assert_eq!(before, snapshot(&p, &format!("R04-{name}-after")));
        // Fixture teardown only, after refusal evidence. No runtime cleanup path performs this.
        fs::remove_file(p.root.join(name)).unwrap();
    }
    crash(&p, "raw_hot", "R02-hot-crash");
    let original = fs::read(p.root.join(RECEIPT)).unwrap();
    let mut changed = p.receipt.clone();
    changed.ddl_digest = "0".repeat(64);
    fs::write(p.root.join(RECEIPT), serde_json::to_vec(&changed).unwrap()).unwrap();
    let before = snapshot(&p, "R02-before");
    let e = admit(&p, Recovery::TrustedR1).await.err().unwrap();
    trace_admission("R02", &e);
    assert_eq!(e.sqlite_opens, 0);
    assert_eq!(before, snapshot(&p, "R02-after"));
    fs::write(p.root.join(RECEIPT), original).unwrap();
}
async fn corrupt_semantics(p: &SyntheticProfile, kind: &str) {
    let mut c = open(&p.root.join(DB), false).await.unwrap();
    if kind == "contract" {
        let sql: String = sqlx::query_scalar(
            "SELECT sql FROM sqlite_master WHERE name='a_contract_immutable_update'",
        )
        .fetch_one(&mut *c)
        .await
        .unwrap();
        raw_sql("INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture'); DROP TRIGGER a_contract_immutable_update;").execute(&mut *c).await.unwrap();
        sqlx::query("UPDATE database_contract SET profile_id=?")
            .bind("0".repeat(32))
            .execute(&mut *c)
            .await
            .unwrap();
        raw_sql(&sql).execute(&mut *c).await.unwrap();
        raw_sql("DELETE FROM v5_compatibility_write_guard")
            .execute(&mut *c)
            .await
            .unwrap();
    } else if kind == "projection" {
        // Preserve exact object manifest while corrupting a live projection through the controlled raw fixture writer.
        raw_sql("INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture'); UPDATE experience_entries SET content='inconsistent'; DELETE FROM v5_compatibility_write_guard;").execute(&mut *c).await.unwrap();
    } else if kind == "fk" {
        raw_sql("PRAGMA foreign_keys=OFF; INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture'); INSERT INTO a_understanding_revision_content VALUES ('ur_00000000000000000000000000000000',NULL,'orphan fixture'); DELETE FROM v5_compatibility_write_guard;").execute(&mut *c).await.unwrap();
    } else if kind == "receipt" {
        sqlx::query("INSERT INTO a_operation_receipts VALUES (?,'moment_create','committed',?,?,'source_revision','missing','missing',0)")
            .bind(format!("ua_{}","3".repeat(32))).bind(AT).bind(AT).execute(&mut *c).await.unwrap();
    } else {
        raw_sql("INSERT INTO v5_compatibility_write_guard VALUES ('fixture','fixture'); UPDATE a_understanding_heads SET last_saved_at='2026-01-01T00:00:00.000Z'; DELETE FROM v5_compatibility_write_guard;").execute(&mut *c).await.unwrap();
    }
    c.close().await.unwrap();
}
#[tokio::test]
async fn r03_internal_contract_and_r06_projection_reject_after_engine_attempt_preserving_recovered_bytes(
) {
    for kind in ["contract", "projection", "fk", "receipt", "a_graph"] {
        let (_t, p, o) = fixture().await;
        if kind == "projection" {
            moment(&o).await;
        }
        if kind == "a_graph" {
            let m = moment(&o).await;
            submit(&o, new_u(&m), LATER).await;
        }
        drop(o);
        corrupt_semantics(&p, kind).await;
        crash(&p, "raw_hot", &format!("R03-{kind}-crash"));
        let before = snapshot(&p, &format!("R03-{kind}-before"));
        let e = admit(&p, Recovery::TrustedR1).await.err().unwrap();
        trace_admission(&format!("R03-{kind}"), &e);
        assert!(e.recovery_attempted);
        assert!(e.code.starts_with("blocked_after_recovery_attempt"));
        assert_ne!(before, snapshot(&p, &format!("R03-{kind}-after")));
        assert!(!p.root.join(format!("{DB}-journal")).exists());
    }
}
#[tokio::test]
async fn r05_real_cross_process_os_lock_and_sqlite_lock_contention_preserve() {
    let (_t, p, o) = fixture().await;
    drop(o);
    for mode in ["os_lock", "sqlite_busy"] {
        let signal = tempfile::tempdir().unwrap();
        let ready = signal.path().join("ready");
        // Signal is outside the profile, so it is not a storage sidecar or trust source.
        let mut child = child(&p, mode, &format!("R05-{mode}"), Some(&ready));
        for _ in 0..200 {
            if ready.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(ready.exists());
        let before = snapshot(&p, &format!("R05-{mode}-before"));
        let e = admit(&p, Recovery::TrustedR1).await.err().unwrap();
        trace_admission(&format!("R05-{mode}"), &e);
        if mode == "os_lock" {
            assert_eq!(e.sqlite_opens, 0)
        } else {
            assert_eq!(e.sqlite_opens, 1);
            assert!(!e.recovery_attempted)
        }
        assert_eq!(before, snapshot(&p, &format!("R05-{mode}-after")));
        child.kill().unwrap();
        let status = child.wait().unwrap();
        if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
            use std::os::unix::process::ExitStatusExt;
            fs::write(PathBuf::from(dir).join(format!("R05-{mode}.exit.json")),serde_json::to_vec(&json!({"signal":status.signal(),"exit_code":status.code(),"expected":"controlled termination after refusal"})).unwrap()).unwrap();
        }
    }
}
#[tokio::test]
async fn r07_mixed_and_read_only_rollback_race_never_fall_back_to_writable() {
    let (_t, p, o) = fixture().await;
    drop(o);
    fs::write(p.root.join(".v15-a-init.pending.db"), b"mixed").unwrap();
    let before = snapshot(&p, "R07-mixed-before");
    let e = admit(&p, Recovery::TrustedR1).await.err().unwrap();
    trace_admission("R07-mixed", &e);
    assert_eq!(e.sqlite_opens, 0);
    assert_eq!(before, snapshot(&p, "R07-mixed-after"));
    fs::remove_file(p.root.join(".v15-a-init.pending.db")).unwrap();
    let expected = std::cell::RefCell::new(None);
    let e = admit_with_read_hook(&p, Recovery::TrustedR1, || {
        crash(&p, "raw_hot_race", "R07-race-crash");
        *expected.borrow_mut() = Some(snapshot(&p, "R07-race-hot-before"));
    })
    .await
    .err()
    .unwrap();
    trace_admission("R07-read-only-race", &e);
    assert_eq!(e.sqlite_opens, 1);
    assert!(!e.recovery_attempted);
    assert_eq!(
        expected.into_inner().unwrap(),
        snapshot(&p, "R07-read-only-preserved")
    );
}

async fn product_digest(owner: &Owner) -> String {
    let mut c = owner.read_connection().await.unwrap();
    let mut text = experience_write::operation_manifest(&mut c).await.unwrap();
    for query in [
        "SELECT json_group_array(json_array(id,current_revision_id,created_at,last_saved_at)) FROM (SELECT * FROM a_understanding_heads ORDER BY id)",
        "SELECT json_group_array(json_array(id,understanding_id,seq,predecessor_id,author,created_at)) FROM (SELECT * FROM a_understanding_revisions ORDER BY id)",
        "SELECT json_group_array(json_array(revision_id,title,body)) FROM (SELECT * FROM a_understanding_revision_content ORDER BY revision_id)",
        "SELECT json_group_array(json_array(understanding_revision_id,ordinal,role,state,source_id,source_revision_id)) FROM (SELECT * FROM a_understanding_revision_sources ORDER BY understanding_revision_id,ordinal)",
        "SELECT json_group_array(json_array(id,moment_id,understanding_id,target_revision_id,created_at)) FROM (SELECT * FROM a_understanding_followup_links ORDER BY id)",
    ]{text.push_str(&sqlx::query_scalar::<_,String>(query).fetch_one(&mut *c).await.unwrap())}
    c.close().await.unwrap();
    sha256_hex(text.as_bytes())
}
#[tokio::test]
async fn ax03_all_seven_kinds_process_termination_preserves_graph_or_refuses_unknown_journal() {
    for stage in ["p", "e"] {
        for kind in [
            "u_create",
            "u_revise",
            "u_delete",
            "moment_create",
            "moment_create_linked",
            "moment_correct",
            "moment_delete",
        ] {
            let (_t, p, o) = fixture().await;
            let m = moment(&o).await;
            submit(&o, new_u(&m), LATER).await;
            let expected = product_digest(&o).await;
            drop(o);
            let label = format!("AX03-{stage}-{kind}");
            snapshot(&p, &format!("{label}-before"));
            crash(&p, &format!("{stage}_{kind}"), &label);
            let journal = p.root.join(format!("{DB}-journal")).exists();
            let crashed = snapshot(&p, &format!("{label}-crashed"));
            let o = match admit(&p, Recovery::TrustedR1).await {
                Ok(owner) => owner,
                Err(error) => {
                    // Exact02 requires preservation when the header cannot be
                    // positively admitted. This is *not* a recovery PASS.
                    assert_eq!(error.code, "a_unknown_journal_preserved");
                    assert_eq!(error.sqlite_opens, 0);
                    assert!(!error.recovery_attempted);
                    assert!(journal);
                    trace_admission(&label, &error);
                    assert_eq!(crashed, snapshot(&p, &format!("{label}-blocked-preserved")));
                    if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
                        fs::write(PathBuf::from(dir).join(format!("{label}.graph.json")),serde_json::to_vec(&json!({"status":"blocked_preserved","before":expected,"after":null,"journal_after_crash":journal,"recovery":"not_run","no_sqlite_open":true,"no_replay":true})).unwrap()).unwrap();
                    }
                    continue;
                }
            };
            assert_eq!(expected, product_digest(&o).await);
            let mut c = o.read_connection().await.unwrap();
            let op: String =
                sqlx::query_scalar("SELECT op_id FROM a_operation_receipts WHERE state='pending'")
                    .fetch_one(&mut *c)
                    .await
                    .unwrap();
            c.close().await.unwrap();
            assert_eq!(o.status(&op).await.unwrap().state, "unknown");
            o.resolve_pending(&op, NEXT).await.unwrap();
            assert_eq!(o.status(&op).await.unwrap().state, "not_applied");
            snapshot(&p, &format!("{label}-recovered"));
            if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
                fs::write(PathBuf::from(dir).join(format!("{label}.graph.json")),serde_json::to_vec(&json!({"status":"recovered_proven","before":expected,"after":product_digest(&o).await,"journal_after_crash":journal,"no_replay":true})).unwrap()).unwrap();
            }
        }
    }
}
#[tokio::test]
async fn initialization_each_process_interruption_preserves_mixed_or_published_bytes_without_reinitialization(
) {
    let (_template, p, o) = fixture().await;
    drop(o);
    for stage in [
        "after_lock",
        "after_pending_file",
        "after_ddl",
        "after_contract",
        "after_commit",
        "after_pending_receipt",
        "after_live_link",
        "after_live_publish",
        "after_receipt_link",
        "after_receipt_publish",
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        // The inherited fixture control conveys only the fresh root; child initialize independently checks Vacant.
        let control = SyntheticProfile {
            root: root.path().into(),
            receipt: p.receipt.clone(),
            identities: p.identities.clone(),
        };
        let label = format!("INIT-{stage}");
        crash(&control, &format!("init_{stage}"), &label);
        let before = snapshot(&control, &format!("{label}-before"));
        assert!(initialize(&control.root, AT).await.is_err());
        assert_eq!(before, snapshot(&control, &format!("{label}-after")));
    }
}
#[tokio::test]
async fn ax07_multi_source_removed_start_not_promoted_and_changed_refs_require_fresh_confirmation()
{
    let (_t, p, o) = fixture().await;
    let one = moment(&o).await;
    let two = moment(&o).await;
    let mut request = new_u(&one);
    if let Request::Create { sources, .. } = &mut request {
        sources.push(SourceChoice::Add {
            source: two.result_id.clone().unwrap(),
            revision: two.revision.clone().unwrap(),
            role: "later".into(),
        })
    }
    let u = submit(&o, request, LATER).await;
    let id = u.result_id.unwrap();
    let revision = Request::Revise {
        id: id.clone(),
        expected: u.revision.unwrap(),
        title: None,
        body: "本人保留的合成文字".into(),
        sources: vec![SourceChoice::Keep(1), SourceChoice::Keep(2)],
    };
    let stale = o.begin(&revision).await.unwrap();
    submit(
        &o,
        Request::DeleteMoment {
            id: one.result_id.unwrap(),
            expected: one.revision.unwrap(),
        },
        NEXT,
    )
    .await;
    assert!(o
        .submit(&stale, revision.clone(), NEXT, Fault::None)
        .await
        .unwrap_err()
        .code
        .contains("stale_preview"));
    let current = o.get(&id, None).await.unwrap();
    assert_eq!(current.refs[0].role, "start");
    assert_eq!(current.refs[0].state, "removed");
    assert_eq!(current.refs[1].role, "later");
    submit(&o, revision, NEXT).await;
    submit(
        &o,
        Request::DeleteMoment {
            id: two.result_id.unwrap(),
            expected: two.revision.unwrap(),
        },
        NEXT,
    )
    .await;
    let current = o.get(&id, None).await.unwrap();
    assert!(current.refs.iter().all(|r| r.state == "removed"));
    snapshot(&p, "AX07-all-removed");
}
#[tokio::test]
async fn w04_same_core_story_matches_direct_fresh_and_migration_manifests() {
    use experience_write::{ExperienceWriteCommand as C, ExperienceWriteContext as Context};
    for migration in [false, true] {
        let (_t, p, o) = fixture().await;
        let m = moment(&o).await;
        let id = m.result_id.clone().unwrap();
        let legacy = tempfile::tempdir().unwrap();
        let path = legacy.path().join("legacy.db");
        if migration {
            fresh_file(&path).unwrap();
            let mut c = open(&path, false).await.unwrap();
            let fixture = include_str!("../tests/fixtures/schema_v5/v4.sql");
            let ddl = fixture.split("INSERT INTO").next().unwrap();
            raw_sql(ddl).execute(&mut *c).await.unwrap();
            raw_sql("PRAGMA user_version=4")
                .execute(&mut *c)
                .await
                .unwrap();
            let expected_source_manifest_digest =
                manifest(&mut c, &SOURCE_TABLE_MANIFESTS).await.unwrap();
            c.close().await.unwrap();
            migrate_disposable_v4(MigrationRequest {
                path: &path,
                expected_source_manifest_digest,
                started_at: AT,
                committed_at: LATER,
                backup_id: Some("a-f1-equivalence"),
                failure_point: FailurePoint::None,
            })
            .await
            .unwrap();
        } else {
            direct_init::initialize_direct_fresh_v5(direct_init::DirectInitRequest {
                path: &path,
                application_id: "com.lifeos.review.m2b",
                initialized_at: AT,
                failure_point: direct_init::DirectInitFailurePoint::None,
            })
            .await
            .unwrap();
        }
        let context = |at| Context {
            occurred_at: at,
            guard_token: "equivalence-guard-00000000000000000000",
            failure_point: ExperienceWriteFailurePoint::None,
        };
        let command = C::Create(ExperienceWriteInput {
            id: id.clone(),
            content: "synthetic source".into(),
            created_at: AT.into(),
            updated_at: AT.into(),
        });
        let result = if migration {
            experience_write::execute_disposable(&path, command, context(AT)).await
        } else {
            experience_write::execute_direct_fresh(&path, command, context(AT)).await
        }
        .unwrap();
        assert_eq!(result.revision_id, m.revision);
        let mut c = o.read_connection().await.unwrap();
        assert_eq!(
            result.operation_manifest,
            experience_write::operation_manifest(&mut c).await.unwrap()
        );
        c.close().await.unwrap();
        let corrected = submit(
            &o,
            Request::CorrectMoment {
                id: id.clone(),
                expected: m.revision.clone().unwrap(),
                content: "same correction".into(),
            },
            LATER,
        )
        .await;
        let command = C::Update {
            id: id.clone(),
            expected_revision_id: m.revision.unwrap(),
            content: "same correction".into(),
            updated_at: LATER.into(),
        };
        let result = if migration {
            experience_write::execute_disposable(&path, command, context(LATER)).await
        } else {
            experience_write::execute_direct_fresh(&path, command, context(LATER)).await
        }
        .unwrap();
        assert_eq!(result.revision_id, corrected.revision);
        let mut c = o.read_connection().await.unwrap();
        assert_eq!(
            result.operation_manifest,
            experience_write::operation_manifest(&mut c).await.unwrap()
        );
        c.close().await.unwrap();
        submit(
            &o,
            Request::DeleteMoment {
                id: id.clone(),
                expected: corrected.revision.clone().unwrap(),
            },
            NEXT,
        )
        .await;
        let command = C::Delete {
            id,
            expected_revision_id: corrected.revision.unwrap(),
        };
        let result = if migration {
            experience_write::execute_disposable(&path, command, context(NEXT)).await
        } else {
            experience_write::execute_direct_fresh(&path, command, context(NEXT)).await
        }
        .unwrap();
        let mut c = o.read_connection().await.unwrap();
        assert_eq!(
            result.operation_manifest,
            experience_write::operation_manifest(&mut c).await.unwrap()
        );
        c.close().await.unwrap();
        snapshot(
            &p,
            if migration {
                "W04-migration-equivalent"
            } else {
                "W04-direct-equivalent"
            },
        );
    }
}

#[tokio::test]
async fn platform_r07_producer_reaches_pager_while_reader_holds_cooperative_lock() {
    let (_t,p,o)=fixture().await;
    snapshot(&p,"PLATFORM-R07-before");
    let ordinary=platform_fixture_worker::profile(&p.root,"raw_hot").err().unwrap();
    assert_eq!(ordinary.code,"storage_busy_preserved");
    // This is the same preparation used by the Android fixed negative worker.
    // It must not acquire the reader's cooperative lock before racing its SQLite open.
    assert!(platform_fixture_worker::profile(&p.root,"raw_hot_race").unwrap().is_none());
    drop(o);
    let after_racer=std::cell::RefCell::new(None);
    let failure=admit_with_read_hook(&p,Recovery::TrustedR1,||{
        crash(&p,"platform_raw_hot_race","PLATFORM-R07-racer");
        *after_racer.borrow_mut()=Some(snapshot(&p,"PLATFORM-R07-hot-original"));
    }).await.err().unwrap();
    assert_eq!(failure.sqlite_opens,1);assert!(!failure.recovery_attempted);
    assert_eq!(after_racer.into_inner().unwrap(),snapshot(&p,"PLATFORM-R07-refused-preserved"));
}

#[test]
fn platform_remaining_selection_preserves_exact_unfinished_cases() {
    let names = platform_fixture_worker::case_names("remaining").unwrap();
    assert_eq!(names, &["R07_RACE", "B1_OWNER", "B1_RECEIPT", "B1_PENDING"]);
    let all = platform_fixture_worker::case_names("all").unwrap();
    assert_eq!(all.len(), 15);
    assert_eq!(&all[11..], names);
    for unknown in ["", "R01", "all-but-race", "remaining,all"] {
        assert!(platform_fixture_worker::case_names(unknown).is_none());
    }
}
