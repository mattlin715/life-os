use super::*;

fn lock_only() -> (TempDir, ControlledSyntheticRoot) {
    let base=tempfile::tempdir().unwrap();
    fs::set_permissions(base.path(),fs::Permissions::from_mode(0o700)).unwrap();
    let root=base.path().join("v15-a");
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
    drop(fresh_file(&root.join(LOCK)).unwrap());
    (base,ControlledSyntheticRoot::fixture_native_context(&root))
}

#[tokio::test]
async fn init_repair_valid_lock_only_reuses_inode_and_reopens() {
    let (base,control)=lock_only();let before=file_identity(&control.root.join(LOCK)).unwrap();
    let profile=bootstrap_controlled(&control,AT).await.expect("authorized lock-only initialization must complete");
    assert_eq!(before,file_identity(&control.root.join(LOCK)).unwrap());
    assert_eq!(fs::read(control.root.join(LOCK)).unwrap(),b"");
    let evidence=fs::read_to_string(base.path().join(init_repair::RECORD)).unwrap();
    let records:Vec<Value>=evidence.lines().map(|l|serde_json::from_str(l).unwrap()).collect();
    assert_eq!(records.len(),2);assert_eq!(records[0]["stage"],"intent");assert_eq!(records[1]["stage"],"published");
    assert_eq!(records[0]["lock"]["inode"],before.1);
    let owner=admit(&profile,Recovery::Preserve).await.unwrap();
    let saved=moment(&owner).await;let id=saved.result_id.unwrap();drop(owner);
    let reopened=bootstrap_controlled(&control,NEXT).await.unwrap();
    let owner=admit(&reopened,Recovery::Preserve).await.unwrap();
    assert_eq!(api::Api::new(owner).moment(&id,None).await.unwrap()["content"],"synthetic source");
    assert_eq!(evidence,fs::read_to_string(base.path().join(init_repair::RECORD)).unwrap());
    snapshot(&profile,"INIT-REPAIR-success-profile");
    if let Some(dir)=std::env::var_os("AF1_EVIDENCE_DIR") {
        fs::write(PathBuf::from(dir).join("INIT-REPAIR-success-record.jsonl"),evidence).unwrap();
    }
}

fn capture(base:&Path,label:&str)->BTreeMap<String,String> {
    fn walk(root:&Path,dir:&Path,out:&mut BTreeMap<String,String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let p=entry.unwrap().path();let m=fs::symlink_metadata(&p).unwrap();
            let name=p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            let value=if m.file_type().is_symlink(){format!("link:{:?}",fs::read_link(&p).unwrap())}
                else if m.is_file(){sha256_hex(&fs::read(&p).unwrap())}else{"dir".into()};
            out.insert(name,format!("{}:{}:{}:{}:{}:{}:{value}",m.dev(),m.ino(),m.uid(),m.gid(),m.mode(),m.nlink()));
            if m.is_dir() && !m.file_type().is_symlink(){walk(root,&p,out);}
        }
    }
    let mut out=BTreeMap::new();walk(base,base,&mut out);
    if let Some(d)=std::env::var_os("AF1_EVIDENCE_DIR") {
        let p=PathBuf::from(d).join(format!("{label}.json"));
        fs::write(p,serde_json::to_vec_pretty(&out).unwrap()).unwrap();
    }
    out
}

#[tokio::test]
async fn init_repair_unknown_contents_and_bad_shapes_zero_database_writes() {
    for (i,name) in [DB,RECEIPT,".v15-a-init.pending.db",".v15-a-init.pending.receipt.json","v15-a-synthetic.db-journal","unknown"].into_iter().enumerate() {
        let (base,control)=lock_only();fs::write(control.root.join(name),b"preserve exact unknown bytes").unwrap();
        let before=capture(base.path(),&format!("repair-content-{i}-before"));
        assert!(init_repair::complete_with_hook(&control,AT, |_|Ok(())).await.is_err());
        assert_eq!(before,capture(base.path(),&format!("repair-content-{i}-after")));
    }
    for kind in ["nonempty","permissions","link","hardlink","directory","root-mode"] {
        let (base,control)=lock_only();let path=control.root.join(LOCK);
        match kind {
            "nonempty"=>fs::write(&path,b"unknown lock content").unwrap(),
            "permissions"=>fs::set_permissions(&path,fs::Permissions::from_mode(0o644)).unwrap(),
            "link"=>{fs::remove_file(&path).unwrap();fs::write(base.path().join("target"),b"keep").unwrap();std::os::unix::fs::symlink(base.path().join("target"),&path).unwrap();},
            "hardlink"=>fs::hard_link(&path,base.path().join("second-name")).unwrap(),
            "directory"=>{fs::remove_file(&path).unwrap();fs::create_dir(&path).unwrap();},
            "root-mode"=>fs::set_permissions(&control.root,fs::Permissions::from_mode(0o750)).unwrap(),
            _=>unreachable!(),
        }
        let before=capture(base.path(),&format!("repair-shape-{kind}-before"));
        assert!(init_repair::complete_with_hook(&control,AT, |_|Ok(())).await.is_err());
        assert_eq!(before,capture(base.path(),&format!("repair-shape-{kind}-after")));
    }
    println!("6 unexpected-content + 6 shape cases: no DB writes, all bytes/identities preserved");
}

#[tokio::test]
async fn init_repair_busy_and_existing_evidence_preserved() {
    let (base,control)=lock_only();let lock=OpenOptions::new().read(true).write(true).open(control.root.join(LOCK)).unwrap();
    file_lock::try_lock(&lock).unwrap();let before=capture(base.path(),"repair-busy-before");
    assert_eq!(init_repair::complete_with_hook(&control,AT, |_|Ok(())).await.err().unwrap().code,"storage_busy_preserved");
    assert_eq!(before,capture(base.path(),"repair-busy-after"));drop(lock);
    for kind in ["empty","unknown","link","directory"] {
        let (base,control)=lock_only();let record=base.path().join(init_repair::RECORD);
        match kind {
            "empty"=>fs::write(&record,b"").unwrap(),
            "unknown"=>fs::write(&record,b"incomplete or unknown prior attempt").unwrap(),
            "link"=>std::os::unix::fs::symlink(base.path().join("absent"),&record).unwrap(),
            "directory"=>fs::create_dir(&record).unwrap(),_=>unreachable!(),
        }
        let before=capture(base.path(),&format!("repair-record-{kind}-before"));
        assert_eq!(init_repair::complete_with_hook(&control,AT, |_|Ok(())).await.err().unwrap().code,"a_init_repair_already_attempted_preserved");
        assert_eq!(before,capture(base.path(),&format!("repair-record-{kind}-after")));
    }
}

#[tokio::test]
async fn init_repair_identity_and_inventory_races_stop_before_database() {
    for stage in ["repair_before_lock","repair_locked","repair_before_initialize"] {
        for kind in ["inode","content","extra","symlink"] {
            let (base,control)=lock_only();let mut changed=None;
            let result=init_repair::complete_with_hook(&control,AT,|point|{
                if point==stage {
                    let lock=control.root.join(LOCK);
                    match kind {
                        "inode"=>{fs::rename(&lock,base.path().join("preserved-old-lock")).unwrap();drop(fresh_file(&lock).unwrap());},
                        "content"=>fs::write(&lock,b"external alteration; preserve").unwrap(),
                        "extra"=>fs::write(control.root.join("new-unknown"),b"keep unknown").unwrap(),
                        "symlink"=>{fs::rename(&lock,base.path().join("preserved-old-lock")).unwrap();std::os::unix::fs::symlink(base.path().join("preserved-old-lock"),lock).unwrap();},
                        _=>unreachable!(),
                    }
                    changed=Some(capture(&control.root,&format!("repair-race-{stage}-{kind}-changed")));
                }Ok(())
            }).await;
            assert!(result.is_err(),"{stage}/{kind}");
            assert_eq!(changed.unwrap(),capture(&control.root,&format!("repair-race-{stage}-{kind}-after")));
            assert!(!control.root.join(DB).exists());assert!(!control.root.join(RECEIPT).exists());
            if stage=="repair_before_initialize" {assert!(base.path().join(init_repair::RECORD).exists());}
        }
    }
    println!("12 controlled races refused without database or receipt creation");
}

#[tokio::test]
async fn init_repair_failure_is_not_retried_and_original_lock_stays_owned() {
    for stage in ["repair_recorded","repair_before_initialize","after_lock","after_pending_file","after_ddl","after_contract","after_commit","after_pending_receipt","after_live_link","after_live_publish","after_receipt_link","after_receipt_publish"] {
        let (base,control)=lock_only();let identity=file_identity(&control.root.join(LOCK)).unwrap();
        let result=init_repair::complete_with_hook(&control,AT,|point|{
            let other=OpenOptions::new().read(true).write(true).open(control.root.join(LOCK)).unwrap();
            if point!="repair_before_lock" {assert!(matches!(file_lock::try_lock(&other),Err(std::fs::TryLockError::WouldBlock)));}
            if point==stage {Err(fail("fixture_repair_stop"))}else{Ok(())}
        }).await;
        assert_eq!(result.err().unwrap().code,"fixture_repair_stop");
        assert_eq!(identity,file_identity(&control.root.join(LOCK)).unwrap());
        let record=fs::read_to_string(base.path().join(init_repair::RECORD)).unwrap();
        assert!(record.contains("\"stage\":\"intent\""));assert!(record.contains("fixture_repair_stop"));
        let before=capture(base.path(),&format!("repair-failure-{stage}-before-reentry"));
        assert!(init_repair::complete_with_hook(&control,NEXT, |_|panic!("must not retry")).await.is_err());
        assert_eq!(before,capture(base.path(),&format!("repair-failure-{stage}-after-reentry")));
    }
    println!("12 failure points retain evidence and exact lock; no automatic completion retry");
}

#[tokio::test]
async fn init_repair_real_process_interruption_blocks_retry_or_reopens_complete_profile() {
    let (_template,profile,owner)=fixture().await;drop(owner);
    for stage in ["repair_recorded","repair_before_initialize","after_lock","after_pending_file","after_ddl","after_contract","after_commit","after_pending_receipt","after_live_link","after_live_publish","after_receipt_link","after_receipt_publish"] {
        let (base,control)=lock_only();let identity=file_identity(&control.root.join(LOCK)).unwrap();
        let p=SyntheticProfile{root:control.root.clone(),receipt:profile.receipt.clone(),identities:profile.identities.clone()};
        let label=format!("REPAIR-CRASH-{stage}");crash(&p,&format!("repair_{stage}"),&label);
        let record=fs::read(base.path().join(init_repair::RECORD)).unwrap();
        assert!(String::from_utf8_lossy(&record).contains("\"stage\":\"intent\""));
        let before=capture(base.path(),&format!("{label}-before-reentry"));
        let result=bootstrap_controlled(&control,NEXT).await;
        if stage=="after_receipt_publish" {
            let reopened=result.expect("fully published profile uses ordinary admission, not repair");
            let owner=admit(&reopened,Recovery::Preserve).await.unwrap();drop(owner);
        }else{assert!(result.is_err(),"mixed publication must stop: {stage}");}
        assert_eq!(before,capture(base.path(),&format!("{label}-after-reentry")));
        assert_eq!(record,fs::read(base.path().join(init_repair::RECORD)).unwrap());
        assert_eq!(identity,file_identity(&control.root.join(LOCK)).unwrap());
        if let Some(dir)=std::env::var_os("AF1_EVIDENCE_DIR") {
            fs::write(PathBuf::from(dir).join(format!("{label}.record.jsonl")),record).unwrap();
        }
    }
    println!("12 actual SIGABRT points; mixed states preserved, fully published state reopens without repeating initialization");
}

#[tokio::test]
async fn init_repair_evidence_publication_conflict_never_overwrites_or_opens_database() {
    let (base,control)=lock_only();let record=base.path().join(init_repair::RECORD);
    let result=init_repair::complete_with_hook(&control,AT,|stage|{
        if stage=="repair_locked" {fs::write(&record,b"concurrent record; preserve exact bytes").unwrap();}Ok(())
    }).await;
    assert!(result.is_err());assert_eq!(fs::read(&record).unwrap(),b"concurrent record; preserve exact bytes");
    assert_eq!(fs::read_dir(&control.root).unwrap().count(),1);assert!(!control.root.join(DB).exists());
    println!("create_new evidence conflict preserves unknown record and zero DB writes");
}

#[tokio::test]
async fn init_repair_root_replacement_never_redirects_initialization() {
    for stage in ["repair_before_lock","repair_locked","repair_before_initialize"] {
        let (base,control)=lock_only();let mut changed=None;
        let result=init_repair::complete_with_hook(&control,AT,|point|{
            if point==stage {
                fs::rename(&control.root,base.path().join("preserved-original-root")).unwrap();
                fs::create_dir(&control.root).unwrap();
                fs::set_permissions(&control.root,fs::Permissions::from_mode(0o700)).unwrap();
                drop(fresh_file(&control.root.join(LOCK)).unwrap());
                changed=Some((capture(&control.root,&format!("repair-root-{stage}-new-before")),
                    capture(&base.path().join("preserved-original-root"),&format!("repair-root-{stage}-original-before"))));
            }Ok(())
        }).await;
        assert!(result.is_err());let (new,original)=changed.unwrap();
        assert_eq!(new,capture(&control.root,&format!("repair-root-{stage}-new-after")));
        assert_eq!(original,capture(&base.path().join("preserved-original-root"),&format!("repair-root-{stage}-original-after")));
        assert!(!control.root.join(DB).exists());
    }
}
