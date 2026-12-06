use super::*;

fn native_context() -> (TempDir, ControlledSyntheticRoot) {
    let base = tempfile::tempdir().unwrap();
    fs::set_permissions(base.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let control = ControlledSyntheticRoot::fixture_native_context(&base.path().join("v15-a"));
    (base, control)
}

#[tokio::test]
async fn fresh_missing_or_empty_native_root_initializes_then_preserves_saved_reopen() {
    for exists in [false, true] {
        let (_base, control) = native_context();
        if exists {
            fs::create_dir(&control.root).unwrap();
            fs::set_permissions(&control.root, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let profile = super::super::fresh_entry::entry_with_hook(&control, AT, |_| Ok(()))
            .await
            .expect("a genuinely blank native root must initialize");
        assert_eq!(profile.receipt.schema_version, 15001);
        let owner = admit(&profile, Recovery::Preserve).await.unwrap();
        let mut connection = owner.read_connection().await.unwrap();
        let mut empty_rows = BTreeMap::new();
        for table in A_TABLES
            .iter()
            .copied()
            .chain(SOURCE_TABLE_MANIFESTS.iter().map(|s| s.name))
            .chain(TARGET_TABLE_MANIFESTS.iter().map(|s| s.name))
        {
            let rows = count(&mut connection, &format!("SELECT COUNT(*) FROM {table}"))
                .await
                .unwrap();
            assert_eq!(rows, 0);
            empty_rows.insert(table, rows);
        }
        connection.close().await.unwrap();
        if let Some(dir) = std::env::var_os("AF1_EVIDENCE_DIR") {
            fs::write(PathBuf::from(dir).join(format!("fresh-{exists}-empty-counts.json")),
                serde_json::to_vec_pretty(&json!({"fresh_entry_succeeded":true,"full_admit_s3_succeeded":true,"business_row_counts":empty_rows,"profile_id":profile.receipt.profile_id})).unwrap()).unwrap();
        }
        let saved = moment(&owner).await;
        drop(owner);
        let label = if exists {
            "fresh-empty-before-reopen"
        } else {
            "fresh-missing-before-reopen"
        };
        let before = snapshot(&profile, label);
        let reopened = super::super::fresh_entry::entry_with_hook(&control, LATER, |_| Ok(()))
            .await
            .unwrap();
        assert_eq!(reopened.receipt, profile.receipt);
        assert_eq!(snapshot(&reopened, &format!("{label}-after")), before);
        let owner = admit(&reopened, Recovery::Preserve).await.unwrap();
        assert_eq!(
            api::Api::new(owner)
                .moment(saved.result_id.as_ref().unwrap(), None)
                .await
                .unwrap()["content"],
            "synthetic source"
        );
    }
}

fn image(base: &Path, label: &str) -> BTreeMap<String, String> {
    fn walk(base: &Path, at: &Path, out: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(at).unwrap() {
            let p = e.unwrap().path();
            let m = fs::symlink_metadata(&p).unwrap();
            let body = if m.file_type().is_symlink() {
                format!("link:{:?}", fs::read_link(&p).unwrap())
            } else if m.is_file() {
                sha256_hex(&fs::read(&p).unwrap())
            } else {
                "directory".into()
            };
            out.insert(
                p.strip_prefix(base).unwrap().to_string_lossy().into_owned(),
                format!(
                    "{}:{}:{}:{}:{}:{}:{}:{body}",
                    m.dev(),
                    m.ino(),
                    m.uid(),
                    m.gid(),
                    m.mode(),
                    m.nlink(),
                    m.len()
                ),
            );
            if m.is_dir() && !m.file_type().is_symlink() {
                walk(base, &p, out)
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(base, base, &mut out);
    if let Some(d) = std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(
            PathBuf::from(d).join(format!("{label}.json")),
            serde_json::to_vec_pretty(&out).unwrap(),
        )
        .unwrap();
    }
    out
}

#[tokio::test]
async fn fresh_unknown_partial_and_sole_lock_preserved_without_initialization() {
    for kind in [
        "unknown",
        "sole-lock",
        "pending-db",
        "prepared-without-authority",
        "receipt-only",
        "directory",
    ] {
        let (base, c) = native_context();
        fs::create_dir(&c.root).unwrap();
        fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
        match kind {
            "unknown" => fs::write(c.root.join("unknown"), b"preserve").unwrap(),
            "sole-lock" => drop(fresh_file(&c.root.join(LOCK)).unwrap()),
            "pending-db" => {
                drop(fresh_file(&c.root.join(LOCK)).unwrap());
                fs::write(c.root.join(".v15-a-init.pending.db"), b"partial").unwrap()
            }
            "prepared-without-authority" => {
                initialize_with_hook(&c.root, AT, |p| {
                    if p == "after_pending_receipt" {
                        Err(fail("fixture_stop"))
                    } else {
                        Ok(())
                    }
                })
                .await
                .err()
                .unwrap();
            }
            "receipt-only" => fs::write(c.root.join(RECEIPT), b"{}").unwrap(),
            _ => fs::create_dir(c.root.join("unknown-dir")).unwrap(),
        }
        let before = image(base.path(), &format!("reject-{kind}-before"));
        let e = super::super::fresh_entry::entry_with_hook(&c, AT, |_| {
            panic!("nonempty must not enter fresh initializer")
        })
        .await
        .err()
        .unwrap();
        if kind == "sole-lock" {
            assert_eq!(e.code, "a_initialization_lock_only_preserved");
        }
        assert_eq!(image(base.path(), &format!("reject-{kind}-after")), before);
    }
}

#[tokio::test]
async fn fresh_missing_or_empty_root_with_previous_operation_history_is_not_new() {
    for exists in [false, true] {
        for name in [init_repair::RECORD, super::super::pending_finish::DIRECTORY] {
            let (base, c) = native_context();
            if exists {
                fs::create_dir(&c.root).unwrap();
                fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
            }
            fs::write(base.path().join(name), b"unknown original history").unwrap();
            let label = format!(
                "history-{exists}-{}",
                if name == init_repair::RECORD {
                    "repair"
                } else {
                    "finish"
                }
            );
            let before = image(base.path(), &(label.clone() + "-before"));
            let e = super::super::fresh_entry::entry_with_hook(&c, AT, |_| {
                panic!("history must block fresh")
            })
            .await
            .err()
            .unwrap();
            assert_eq!(e.code, "a_fresh_history_preserved");
            assert_eq!(image(base.path(), &(label + "-after")), before);
        }
    }
}

#[tokio::test]
async fn fresh_private_root_base_permissions_and_symlinks_refuse() {
    use std::os::unix::fs::symlink;
    for kind in [
        "base-mode",
        "root-mode",
        "root-link",
        "root-file",
        "base-link",
        "wrong-leaf",
    ] {
        let (base, mut c) = native_context();
        let target = tempfile::tempdir().unwrap();
        match kind {
            "base-mode" => {
                fs::set_permissions(base.path(), fs::Permissions::from_mode(0o755)).unwrap()
            }
            "root-mode" => {
                fs::create_dir(&c.root).unwrap();
                fs::set_permissions(&c.root, fs::Permissions::from_mode(0o755)).unwrap()
            }
            "root-link" => symlink(target.path(), &c.root).unwrap(),
            "root-file" => fs::write(&c.root, b"unknown").unwrap(),
            "base-link" => {
                let link = base.path().join("alias");
                symlink(target.path(), &link).unwrap();
                c = ControlledSyntheticRoot::fixture_native_context(&link.join("v15-a"));
            }
            _ => {
                c = ControlledSyntheticRoot::fixture_native_context(&base.path().join("not-v15-a"))
            }
        }
        let before = image(base.path(), &format!("shape-{kind}-before"));
        assert!(
            super::super::fresh_entry::entry_with_hook(&c, AT, |_| panic!("invalid shape"))
                .await
                .is_err()
        );
        assert_eq!(image(base.path(), &format!("shape-{kind}-after")), before);
        assert!(fs::read_dir(target.path()).unwrap().next().is_none());
    }
}

#[tokio::test]
async fn fresh_unavailable_platform_and_bad_clock_have_zero_filesystem_effects() {
    for exists in [false, true] {
        let (base, c) = native_context();
        if exists {
            fs::create_dir(&c.root).unwrap();
            fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let before = image(base.path(), &format!("unsupported-{exists}-before"));
        let e = super::super::fresh_entry::unsupported_fixture(&c, AT)
            .await
            .err()
            .unwrap();
        assert_eq!(e.code, "a_publish_preserved:platform_unavailable");
        assert!(
            super::super::fresh_entry::entry_with_hook(&c, "invalid", |_| panic!("invalid clock"))
                .await
                .is_err()
        );
        assert_eq!(
            image(base.path(), &format!("unsupported-{exists}-after")),
            before
        );
    }
}

#[tokio::test]
async fn fresh_directory_replacement_and_new_history_races_preserve_material() {
    for point in [
        "before_root_create",
        "after_root_create",
        "before_initialize",
        "after_lock",
    ] {
        for change in ["replace", "history"] {
            let (base, c) = native_context();
            let mut changed = false;
            assert!(super::super::fresh_entry::entry_with_hook(&c, AT, |p| {
                if p == point {
                    changed = true;
                    if change == "history" {
                        fs::write(base.path().join(init_repair::RECORD), b"unknown history")
                            .unwrap();
                    } else if c.root.exists() {
                        fs::rename(&c.root, base.path().join("retained-original-root")).unwrap();
                        fs::create_dir(&c.root).unwrap();
                        fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
                    } else {
                        fs::create_dir(&c.root).unwrap();
                        fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
                    }
                }
                Ok(())
            })
            .await
            .is_err());
            assert!(changed);
            assert!(!c.root.join(DB).exists());
            assert!(!c.root.join(".v15-a-init.pending.db").exists());
            if change == "history" {
                assert_eq!(
                    fs::read(base.path().join(init_repair::RECORD)).unwrap(),
                    b"unknown history"
                );
            }
            image(base.path(), &format!("race-{point}-{change}-after"));
        }
    }
}

#[tokio::test]
async fn fresh_no_replace_publication_preserves_target_conflicts() {
    for target in [DB, RECEIPT] {
        let (base, c) = native_context();
        let stage = if target == DB {
            "after_pending_receipt"
        } else {
            "after_live_link"
        };
        let e = super::super::fresh_entry::entry_with_hook(&c, AT, |p| {
            if p == stage {
                fs::write(c.root.join(target), b"unknown target").unwrap();
            }
            Ok(())
        })
        .await
        .err()
        .unwrap();
        assert!(
            e.code == "blocked_publication_preserved"
                || e.code == "a_publish_preserved:fresh_move:e17",
            "{}",
            e.code
        );
        assert_eq!(fs::read(c.root.join(target)).unwrap(), b"unknown target");
        let before = image(base.path(), &format!("conflict-{target}-before-reentry"));
        assert!(
            super::super::fresh_entry::entry_with_hook(&c, NEXT, |_| panic!("no fresh retry"))
                .await
                .is_err()
        );
        assert_eq!(
            image(base.path(), &format!("conflict-{target}-after-reentry")),
            before
        );
    }
}

#[tokio::test]
async fn fresh_router_preserves_the_previously_authorized_pending_completion_only() {
    let (base, c) = native_context();
    fs::create_dir(&c.root).unwrap();
    fs::set_permissions(&c.root, fs::Permissions::from_mode(0o700)).unwrap();
    drop(fresh_file(&c.root.join(LOCK)).unwrap());
    init_repair::complete_with_hook(&c, AT, |s| {
        if s == "after_pending_receipt" {
            Err(fail("a_io_preserved"))
        } else {
            Ok(())
        }
    })
    .await
    .err()
    .unwrap();
    let old = fs::read(base.path().join(init_repair::RECORD)).unwrap();
    let db = fs::read(c.root.join(".v15-a-init.pending.db")).unwrap();
    let profile = super::super::fresh_entry::entry_with_hook(&c, NEXT, |_| {
        panic!("authorized old completion is not fresh")
    })
    .await
    .unwrap();
    assert_eq!(
        fs::read(base.path().join(init_repair::RECORD)).unwrap(),
        old
    );
    assert_eq!(fs::read(c.root.join(DB)).unwrap(), db);
    drop(admit(&profile, Recovery::Preserve).await.unwrap());
}

fn process(
    c: &ControlledSyntheticRoot,
    mode: &str,
    label: &str,
    extra: Option<(&str, &Path)>,
) -> std::process::Output {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "schema_v5_migration::a_f1_host::tests::fresh_initialization::fresh_process_fixture",
            "--ignored",
            "--nocapture",
        ])
        .env("AF1_FRESH_ROOT", &c.root)
        .env("AF1_FRESH_MODE", mode)
        .env_remove("AF1_CHILD_RECEIPT")
        .env_remove("AF1_CHILD_IDENTITIES");
    if let Some((name, p)) = extra {
        command.env(name, p);
    }
    let result = command.output().unwrap();
    if let Some(d) = std::env::var_os("AF1_EVIDENCE_DIR") {
        let d = PathBuf::from(d);
        fs::write(
            d.join(format!("{label}.command.txt")),
            format!("{command:?}\n"),
        )
        .unwrap();
        fs::write(d.join(format!("{label}.stdout.log")), &result.stdout).unwrap();
        fs::write(d.join(format!("{label}.stderr.log")), &result.stderr).unwrap();
        use std::os::unix::process::ExitStatusExt;
        fs::write(
            d.join(format!("{label}.exit.json")),
            serde_json::to_vec(
                &json!({"exit":result.status.code(),"signal":result.status.signal()}),
            )
            .unwrap(),
        )
        .unwrap();
    }
    result
}
#[test]
#[ignore = "fresh native-context subprocess; not an independent acceptance case"]
fn fresh_process_fixture() {
    let root = PathBuf::from(std::env::var_os("AF1_FRESH_ROOT").unwrap());
    let mode = std::env::var("AF1_FRESH_MODE").unwrap();
    let c = ControlledSyntheticRoot::fixture_native_context(&root);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let profile = super::super::fresh_entry::entry_with_hook(&c, AT, |p| {
                if mode.strip_prefix("abort:") == Some(p) {
                    std::process::abort()
                }
                Ok(())
            })
            .await
            .unwrap();
            let owner = admit(&profile, Recovery::Preserve).await.unwrap();
            if mode == "seed" {
                let saved = moment(&owner).await;
                fs::write(
                    std::env::var_os("AF1_FRESH_RESULT").unwrap(),
                    serde_json::to_vec(&json!({"id":saved.result_id.as_ref().unwrap()})).unwrap(),
                )
                .unwrap();
            }
            if mode == "read" {
                let result: Value = serde_json::from_slice(
                    &fs::read(std::env::var_os("AF1_FRESH_RESULT").unwrap()).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    api::Api::new(owner)
                        .moment(result["id"].as_str().unwrap(), None)
                        .await
                        .unwrap()["content"],
                    "synthetic source"
                );
            }
        });
}
#[test]
fn fresh_separate_process_seed_then_native_reopen_has_no_inherited_profile_capability() {
    let (base, c) = native_context();
    let result = tempfile::NamedTempFile::new().unwrap();
    let seed = process(
        &c,
        "seed",
        "FRESH-seed",
        Some(("AF1_FRESH_RESULT", result.path())),
    );
    assert!(
        seed.status.success(),
        "{}",
        String::from_utf8_lossy(&seed.stderr)
    );
    let before = image(base.path(), "FRESH-cross-process-before");
    let read = process(
        &c,
        "read",
        "FRESH-read",
        Some(("AF1_FRESH_RESULT", result.path())),
    );
    assert!(
        read.status.success(),
        "{}",
        String::from_utf8_lossy(&read.stderr)
    );
    assert_eq!(image(base.path(), "FRESH-cross-process-after"), before);
}
#[tokio::test]
async fn fresh_real_process_interruptions_preserve_partial_and_reopen_only_complete_or_blank() {
    use std::os::unix::process::ExitStatusExt;
    for point in [
        "before_root_create",
        "after_root_create",
        "before_initialize",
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
        let (base, c) = native_context();
        let result = process(
            &c,
            &format!("abort:{point}"),
            &format!("FRESH-crash-{point}"),
            None,
        );
        assert_eq!(result.status.signal(), Some(6), "{point}");
        let before = image(base.path(), &format!("FRESH-crash-{point}-before-reentry"));
        let reopened = super::super::fresh_entry::entry_with_hook(&c, LATER, |_| Ok(())).await;
        if [
            "before_root_create",
            "after_root_create",
            "before_initialize",
        ]
        .contains(&point)
        {
            drop(admit(&reopened.unwrap(), Recovery::Preserve).await.unwrap());
        } else if ["after_receipt_link", "after_receipt_publish"].contains(&point) {
            let profile = reopened.unwrap();
            drop(admit(&profile, Recovery::Preserve).await.unwrap());
            assert_eq!(
                image(base.path(), &format!("FRESH-crash-{point}-after-reentry")),
                before
            );
        } else {
            assert!(reopened.is_err(), "{point} partial must refuse");
            assert_eq!(
                image(base.path(), &format!("FRESH-crash-{point}-after-reentry")),
                before
            );
        }
    }
}
