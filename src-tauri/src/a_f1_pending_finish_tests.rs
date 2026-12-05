use super::*;

async fn prepared() -> (TempDir, ControlledSyntheticRoot) {
    let base = tempfile::tempdir().unwrap();
    fs::set_permissions(base.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let root = base.path().join("v15-a");
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    drop(fresh_file(&root.join(LOCK)).unwrap());
    let control = ControlledSyntheticRoot::fixture_native_context(&root);
    let e = init_repair::complete_with_hook(&control, AT, |stage| {
        if stage == "after_pending_receipt" {
            Err(fail("a_io_preserved"))
        } else {
            Ok(())
        }
    })
    .await
    .err()
    .unwrap();
    assert_eq!(e.code, "a_io_preserved");
    (base, control)
}
#[tokio::test]
async fn finish_existing_pending_pair_keeps_bytes_old_record_and_lock_then_reopens() {
    let (base, control) = prepared().await;
    let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
    let db = fs::read(control.root.join(".v15-a-init.pending.db")).unwrap();
    let receipt = fs::read(control.root.join(".v15-a-init.pending.receipt.json")).unwrap();
    let lock = file_identity(&control.root.join(LOCK)).unwrap();
    let profile = super::super::pending_finish::complete_with_hook(&control, NEXT, |_| Ok(()))
        .await
        .expect("existing prepared pair must finish, without reinitialization");
    assert_eq!(db, fs::read(control.root.join(DB)).unwrap());
    assert_eq!(receipt, fs::read(control.root.join(RECEIPT)).unwrap());
    assert_eq!(
        old,
        fs::read(base.path().join(init_repair::RECORD)).unwrap()
    );
    assert_eq!(lock, file_identity(&control.root.join(LOCK)).unwrap());
    if let Some(output) = std::env::var_os("AF1_EVIDENCE_DIR") {
        let output = PathBuf::from(output).join("FINISH-SUCCESS-originals");
        fs::create_dir(&output).unwrap();
        fs::set_permissions(&output, fs::Permissions::from_mode(0o700)).unwrap();
        for (name, bytes) in [
            ("original-db.bytes", db.as_slice()),
            ("original-receipt.bytes", receipt.as_slice()),
            ("original-attempt.bytes", old.as_slice()),
        ] {
            fresh_file(&output.join(name))
                .unwrap()
                .write_all(bytes)
                .unwrap();
        }
        let operation = fs::read(
            base.path()
                .join(super::super::pending_finish::DIRECTORY)
                .join("operation.jsonl"),
        )
        .unwrap();
        fresh_file(&output.join("operation.jsonl"))
            .unwrap()
            .write_all(&operation)
            .unwrap();
    }
    let owner = admit(&profile, Recovery::Preserve).await.unwrap();
    let saved = moment(&owner).await;
    drop(owner);
    let reopened = super::super::pending_finish::entry(&control, LATER)
        .await
        .unwrap();
    let owner = admit(&reopened, Recovery::Preserve).await.unwrap();
    assert_eq!(
        api::Api::new(owner)
            .moment(saved.result_id.as_ref().unwrap(), None)
            .await
            .unwrap()["content"],
        "synthetic source"
    );
}

fn hashes(base: &Path, label: &str) -> BTreeMap<String, String> {
    fn walk(base: &Path, p: &Path, out: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(p).unwrap() {
            let p = e.unwrap().path();
            let m = fs::symlink_metadata(&p).unwrap();
            let value = if m.file_type().is_symlink() {
                format!("link:{:?}", fs::read_link(&p).unwrap())
            } else if m.is_file() {
                sha256_hex(&fs::read(&p).unwrap())
            } else {
                "dir".into()
            };
            out.insert(
                p.strip_prefix(base).unwrap().to_string_lossy().into_owned(),
                format!(
                    "{}:{}:{}:{}:{}:{}:{value}",
                    m.dev(),
                    m.ino(),
                    m.uid(),
                    m.gid(),
                    m.mode(),
                    m.nlink()
                ),
            );
            if m.is_dir() && !m.file_type().is_symlink() {
                walk(base, &p, out);
            }
        }
    }
    let mut m = BTreeMap::new();
    walk(base, base, &mut m);
    if let Some(d) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(
            PathBuf::from(d).join(format!("{label}.json")),
            serde_json::to_vec_pretty(&m).unwrap(),
        )
        .unwrap();
    }
    m
}
#[test]
fn native_atomic_platform_probe_rejects_collision_and_preserves_source_inode() {
    let t = tempfile::tempdir().unwrap();
    android_publish::Publisher::system()
        .unwrap()
        .probe(t.path())
        .unwrap();
    assert!(!t.path().join("probe-from").exists());
    assert_eq!(
        fs::read(t.path().join("probe-to")).unwrap(),
        b"native-no-replace-source"
    );
    assert_eq!(
        fs::read(t.path().join("probe-collision")).unwrap(),
        b"preserve-collision"
    );
}
#[tokio::test]
async fn finish_unsupported_and_busy_do_not_touch_material() {
    let (base, c) = prepared().await;
    let before = hashes(base.path(), "finish-unsupported-before");
    assert!(super::super::pending_finish::unsupported_fixture(&c, NEXT)
        .await
        .err()
        .unwrap()
        .code
        .contains("platform_unavailable"));
    assert_eq!(before, hashes(base.path(), "finish-unsupported-after"));
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(c.root.join(LOCK))
        .unwrap();
    file_lock::try_lock(&f).unwrap();
    assert_eq!(
        super::super::pending_finish::complete_with_hook(&c, NEXT, |_| panic!("busy must stop"))
            .await
            .err()
            .unwrap()
            .code,
        "storage_busy_preserved"
    );
    assert_eq!(before, hashes(base.path(), "finish-busy-after"));
}
#[tokio::test]
async fn finish_unknown_material_record_or_identity_rejected_before_s3() {
    for kind in [
        "extra",
        "live_db",
        "journal",
        "record_unknown",
        "record_time",
        "receipt_time",
        "db_header",
        "lock_content",
        "lock_link",
        "root_mode",
    ] {
        let (base, c) = prepared().await;
        match kind {
            "extra" => fs::write(c.root.join("unknown"), b"preserve").unwrap(),
            "live_db" => fs::write(c.root.join(DB), b"unknown destination").unwrap(),
            "journal" => fs::write(
                c.root.join(".v15-a-init.pending.db-journal"),
                b"unknown journal",
            )
            .unwrap(),
            "record_unknown" => fs::write(
                base.path().join(init_repair::RECORD),
                b"unknown original record",
            )
            .unwrap(),
            "record_time" => {
                let path = base.path().join(init_repair::RECORD);
                let text = fs::read_to_string(&path).unwrap().replace(AT, LATER);
                fs::write(path, text).unwrap();
            }
            "receipt_time" => {
                let path = c.root.join(".v15-a-init.pending.receipt.json");
                let mut r: FreshReceipt =
                    serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                r.initialized_at = LATER.into();
                fs::write(path, serde_json::to_vec(&r).unwrap()).unwrap();
            }
            "db_header" => {
                use std::io::{Seek, SeekFrom};
                let mut f = OpenOptions::new()
                    .write(true)
                    .open(c.root.join(".v15-a-init.pending.db"))
                    .unwrap();
                f.seek(SeekFrom::Start(60)).unwrap();
                f.write_all(&0u32.to_be_bytes()).unwrap();
            }
            "lock_content" => fs::write(c.root.join(LOCK), b"unknown").unwrap(),
            "lock_link" => {
                fs::rename(
                    c.root.join(LOCK),
                    base.path().join("preserved-original-lock"),
                )
                .unwrap();
                std::os::unix::fs::symlink(
                    base.path().join("preserved-original-lock"),
                    c.root.join(LOCK),
                )
                .unwrap();
            }
            "root_mode" => fs::set_permissions(&c.root, fs::Permissions::from_mode(0o750)).unwrap(),
            _ => unreachable!(),
        }
        let before = hashes(base.path(), &format!("finish-reject-{kind}-before"));
        let e = super::super::pending_finish::complete_with_hook(&c, NEXT, |_| {
            panic!("invalid material cannot enter operation")
        })
        .await
        .err()
        .unwrap();
        println!("{kind}: {}", e.code);
        assert_eq!(
            before,
            hashes(base.path(), &format!("finish-reject-{kind}-after"))
        );
    }
}
#[tokio::test]
async fn finish_full_s3_and_empty_graph_failures_preserve_all_originals() {
    for kind in ["s3", "business"] {
        let (base, c) = prepared().await;
        if kind == "s3" {
            let mut conn = open(&c.root.join(".v15-a-init.pending.db"), false)
                .await
                .unwrap();
            raw_sql("CREATE TABLE unexpected_fixture(x TEXT)")
                .execute(&mut *conn)
                .await
                .unwrap();
            conn.close().await.unwrap();
        } else {
            fs::rename(c.root.join(".v15-a-init.pending.db"), c.root.join(DB)).unwrap();
            fs::rename(
                c.root.join(".v15-a-init.pending.receipt.json"),
                c.root.join(RECEIPT),
            )
            .unwrap();
            let profile = reopen_controlled_profile(&c).unwrap();
            let owner = admit(&profile, Recovery::Preserve).await.unwrap();
            moment(&owner).await;
            drop(owner);
            fs::rename(c.root.join(DB), c.root.join(".v15-a-init.pending.db")).unwrap();
            fs::rename(
                c.root.join(RECEIPT),
                c.root.join(".v15-a-init.pending.receipt.json"),
            )
            .unwrap();
        }
        let before = hashes(&c.root, &format!("finish-{kind}-root-before"));
        let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
        let e = super::super::pending_finish::complete_with_hook(&c, NEXT, |_| Ok(()))
            .await
            .err()
            .expect("nonempty or corrupt schema must refuse");
        println!("{kind}: {}", e.code);
        assert_eq!(
            before,
            hashes(&c.root, &format!("finish-{kind}-root-after"))
        );
        assert_eq!(
            old,
            fs::read(base.path().join(init_repair::RECORD)).unwrap()
        );
        let record = fs::read_to_string(
            base.path()
                .join(super::super::pending_finish::DIRECTORY)
                .join("operation.jsonl"),
        )
        .unwrap();
        assert!(record.contains("\"sqlite_connection_attempts\":1"));
        let all = hashes(base.path(), &format!("finish-{kind}-before-reentry"));
        assert!(super::super::pending_finish::entry(&c, NEXT).await.is_err());
        assert_eq!(
            all,
            hashes(base.path(), &format!("finish-{kind}-after-reentry"))
        );
    }
}
#[tokio::test]
async fn finish_pending_identity_or_unknown_file_races_do_not_publish() {
    for stage in ["after_preimages", "after_s3", "before_db_move"] {
        for kind in ["inode", "content", "extra", "root"] {
            let (base, c) = prepared().await;
            let mut changed = None;
            let e = super::super::pending_finish::complete_with_hook(&c, NEXT, |p| {
                if p == stage {
                    let db = c.root.join(".v15-a-init.pending.db");
                    match kind {
                        "inode" => {
                            fs::rename(&db, base.path().join("preserved-db")).unwrap();
                            let bytes = fs::read(base.path().join("preserved-db")).unwrap();
                            fresh_file(&db).unwrap().write_all(&bytes).unwrap();
                        }
                        "content" => {
                            let mut f = OpenOptions::new().append(true).open(&db).unwrap();
                            f.write_all(b"changed").unwrap();
                        }
                        "extra" => fs::write(c.root.join("new-unknown"), b"preserve").unwrap(),
                        "root" => {
                            fs::rename(&c.root, base.path().join("preserved-root")).unwrap();
                            fs::create_dir(&c.root).unwrap();
                            fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700))
                                .unwrap();
                        }
                        _ => unreachable!(),
                    }
                    changed = Some(hashes(
                        &c.root,
                        &format!("finish-race-{stage}-{kind}-changed"),
                    ));
                }
                Ok(())
            })
            .await
            .err()
            .unwrap();
            println!("{stage}/{kind}: {}", e.code);
            assert_eq!(
                changed.unwrap(),
                hashes(&c.root, &format!("finish-race-{stage}-{kind}-after"))
            );
        }
    }
}
#[tokio::test]
async fn finish_target_conflict_is_never_overwritten() {
    for target in [DB, RECEIPT] {
        let (base, c) = prepared().await;
        let stage = if target == DB {
            "before_db_move"
        } else {
            "before_receipt_move"
        };
        let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
        let e = super::super::pending_finish::complete_with_hook(&c, NEXT, |p| {
            if p == stage {
                fresh_file(&c.root.join(target))
                    .unwrap()
                    .write_all(b"preserve concurrent destination")
                    .unwrap();
            }
            Ok(())
        })
        .await
        .err()
        .unwrap();
        println!("{target}: {}", e.code);
        assert_eq!(
            fs::read(c.root.join(target)).unwrap(),
            b"preserve concurrent destination"
        );
        assert_eq!(
            old,
            fs::read(base.path().join(init_repair::RECORD)).unwrap()
        );
        assert!(c
            .root
            .join(if target == DB {
                ".v15-a-init.pending.db"
            } else {
                ".v15-a-init.pending.receipt.json"
            })
            .exists());
    }
}
#[tokio::test]
async fn finish_unknown_attempt_folder_is_preserved_and_never_reentered() {
    for kind in ["empty", "unknown", "link"] {
        let (base, c) = prepared().await;
        let op = base.path().join(super::super::pending_finish::DIRECTORY);
        if kind == "link" {
            std::os::unix::fs::symlink(base.path().join("missing"), &op).unwrap();
        } else {
            fs::create_dir(&op).unwrap();
            if kind == "unknown" {
                fs::write(op.join("unknown"), b"keep exact bytes").unwrap();
            }
        }
        let before = hashes(base.path(), &format!("finish-old-attempt-{kind}-before"));
        assert!(super::super::pending_finish::entry(&c, NEXT).await.is_err());
        assert_eq!(
            before,
            hashes(base.path(), &format!("finish-old-attempt-{kind}-after"))
        );
    }
}
#[tokio::test]
async fn finish_callback_failures_keep_lock_bytes_preimages_and_stop_reentry() {
    for stage in [
        "before_platform_probe",
        "after_platform_probe",
        "after_preimages",
        "before_s3",
        "after_s3",
        "before_db_move",
        "after_db_move",
        "after_db_sync",
        "before_receipt_move",
        "after_receipt_move",
        "after_receipt_sync",
        "before_completed",
    ] {
        let (base, c) = prepared().await;
        let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
        let lock = file_identity(&c.root.join(LOCK)).unwrap();
        let e = super::super::pending_finish::complete_with_hook(&c, NEXT, |p| {
            let f = File::open(c.root.join(LOCK)).unwrap();
            assert!(matches!(
                file_lock::try_lock(&f),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            if p == stage {
                Err(fail("fixture_finish_stop"))
            } else {
                Ok(())
            }
        })
        .await
        .err()
        .unwrap();
        assert_eq!(e.code, "fixture_finish_stop");
        assert_eq!(
            old,
            fs::read(base.path().join(init_repair::RECORD)).unwrap()
        );
        assert_eq!(lock, file_identity(&c.root.join(LOCK)).unwrap());
        let before = hashes(
            base.path(),
            &format!("finish-failure-{stage}-before-reentry"),
        );
        assert!(super::super::pending_finish::entry(&c, NEXT).await.is_err());
        assert_eq!(
            before,
            hashes(
                base.path(),
                &format!("finish-failure-{stage}-after-reentry")
            )
        );
    }
}
#[tokio::test]
async fn finish_real_process_termination_never_retries_mixed_or_unfinished_publication() {
    let (_template, p, o) = fixture().await;
    drop(o);
    for stage in [
        "before_platform_probe",
        "after_platform_probe",
        "after_preimages",
        "before_s3",
        "after_s3",
        "before_db_move",
        "after_db_move",
        "after_db_sync",
        "before_receipt_move",
        "after_receipt_move",
        "after_receipt_sync",
        "before_completed",
        "after_completed",
    ] {
        let (base, c) = prepared().await;
        let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
        let lock = file_identity(&c.root.join(LOCK)).unwrap();
        let profile = SyntheticProfile {
            root: c.root.clone(),
            receipt: p.receipt.clone(),
            identities: p.identities.clone(),
        };
        let label = format!("FINISH-CRASH-{stage}");
        crash(&profile, &format!("finish_{stage}"), &label);
        let before = hashes(base.path(), &format!("{label}-before-entry"));
        let result = super::super::pending_finish::entry(&c, NEXT).await;
        if stage == "after_completed" {
            let ready = result.expect("durable completion, response lost: reopen only");
            let owner = admit(&ready, Recovery::Preserve).await.unwrap();
            drop(owner);
        } else {
            assert!(result.is_err(), "unfinished attempt must stop: {stage}");
        }
        assert_eq!(before, hashes(base.path(), &format!("{label}-after-entry")));
        assert_eq!(
            old,
            fs::read(base.path().join(init_repair::RECORD)).unwrap()
        );
        assert_eq!(lock, file_identity(&c.root.join(LOCK)).unwrap());
        if let Some(d) = std::env::var_os("AF1_EVIDENCE_DIR") {
            let log = base
                .path()
                .join(super::super::pending_finish::DIRECTORY)
                .join("operation.jsonl");
            fs::write(
                PathBuf::from(d).join(format!("{label}.operation.jsonl")),
                fs::read(log).unwrap(),
            )
            .unwrap();
        }
    }
}

#[tokio::test]
async fn finish_completed_evidence_contradictions_and_preimage_tampering_block_entry() {
    for kind in [
        "s3_flag",
        "row_count",
        "earlier_hash",
        "preimage",
        "old_record",
        "unknown_entry",
    ] {
        let (base, c) = prepared().await;
        super::super::pending_finish::complete_with_hook(&c, NEXT, |_| Ok(()))
            .await
            .unwrap();
        let op = base.path().join(super::super::pending_finish::DIRECTORY);
        match kind {
            "s3_flag" | "row_count" | "earlier_hash" => {
                let file = op.join("operation.jsonl");
                let mut rows = fs::read_to_string(&file)
                    .unwrap()
                    .lines()
                    .map(|l| serde_json::from_str::<Value>(l).unwrap())
                    .collect::<Vec<_>>();
                if kind == "s3_flag" {
                    rows[3]["s3"] = json!(false);
                } else if kind == "row_count" {
                    rows[3]["business_row_counts"]["experience_entries"] = json!(1);
                } else {
                    rows[4]["sha256"] = json!("0".repeat(64));
                }
                fs::write(
                    file,
                    rows.iter()
                        .map(|r| serde_json::to_string(r).unwrap() + "\n")
                        .collect::<String>(),
                )
                .unwrap();
            }
            "preimage" => {
                fs::write(op.join("original-db.bytes"), b"unknown changed preimage").unwrap()
            }
            "old_record" => fs::write(
                base.path().join(init_repair::RECORD),
                b"changed original attempt",
            )
            .unwrap(),
            "unknown_entry" => fs::write(op.join("unknown"), b"preserve unknown").unwrap(),
            _ => unreachable!(),
        }
        let before = hashes(base.path(), &format!("finish-completed-{kind}-before"));
        assert!(super::super::pending_finish::entry(&c, NEXT).await.is_err());
        assert_eq!(
            before,
            hashes(base.path(), &format!("finish-completed-{kind}-after"))
        );
    }
}
