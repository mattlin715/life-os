use super::*;

fn control(lock:bool)->(TempDir,ControlledSyntheticRoot) {
    let base=tempfile::tempdir().unwrap();fs::set_permissions(base.path(),fs::Permissions::from_mode(0o700)).unwrap();
    let root=base.path().join("v15-a");fs::create_dir(&root).unwrap();fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
    if lock {drop(fresh_file(&root.join(LOCK)).unwrap());}
    (base,ControlledSyntheticRoot::fixture_native_context(&root))
}
fn snapshot(base:&Path,label:&str)->BTreeMap<String,String> {
    fn walk(root:&Path,p:&Path,out:&mut BTreeMap<String,String>) {
        for e in fs::read_dir(p).unwrap(){let p=e.unwrap().path();let m=fs::symlink_metadata(&p).unwrap();
            let content=if m.file_type().is_symlink(){format!("link:{:?}",fs::read_link(&p).unwrap())}
                else if m.is_file(){sha256_hex(&fs::read(&p).unwrap())}else{"directory".into()};
            out.insert(p.strip_prefix(root).unwrap().to_string_lossy().into_owned(),format!("{}:{}:{}:{}:{}:{}:{content}",m.dev(),m.ino(),m.uid(),m.gid(),m.mode(),m.nlink()));
            if m.is_dir() && !m.file_type().is_symlink(){walk(root,&p,out);}
        }
    }
    let mut out=BTreeMap::new();walk(base,base,&mut out);
    if let Some(d)=std::env::var_os("AF1_EVIDENCE_DIR"){fs::write(PathBuf::from(d).join(format!("{label}.json")),serde_json::to_vec_pretty(&out).unwrap()).unwrap();}
    out
}
fn intent()->Value {json!({"format":"life-os/a-lock-only-completion-20261205/1","stage":"intent","application_id":APP,"root_leaf":"v15-a"})}
fn write_record(base:&Path,bytes:&[u8]) {
    let mut f=fresh_file(&base.join(init_repair::RECORD)).unwrap();f.write_all(bytes).unwrap();
}
fn bounded(code:&str){assert!(code.len()<=128 && code.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'_'||b==b':'),"{code}");}

#[test]
fn io_probe_original_error_loses_operation_and_errno() {
    let denied=io_fail(std::io::Error::from_raw_os_error(13));
    let missing=io_fail(std::io::Error::from_raw_os_error(2));
    assert_eq!(denied.code,"a_io_preserved");assert_eq!(denied.code,missing.code);
    println!("original errno13 and errno2 both become a_io_preserved; historic errno cannot be inferred");
}
#[test]
fn io_probe_lock_only_does_not_start_or_retry_initialization() {
    let (base,c)=control(true);let before=snapshot(base.path(),"IO-lock-only-before");
    for _ in 0..2 {let s=super::super::io_probe::code(&c);println!("{s}");assert_eq!(s,"a_diag_preserved:f1:z1:e_absent:h0:p0:c0:q0");bounded(&s);}
    assert_eq!(before,snapshot(base.path(),"IO-lock-only-after"));
    assert!(!base.path().join(init_repair::RECORD).exists());assert!(!c.root.join(DB).exists());
}
#[test]
fn io_probe_all_record_stages_and_pending_files_are_observation_only() {
    let i=serde_json::to_string(&intent()).unwrap();
    let cases=[("empty",Vec::new()),("invalid",b"private arbitrary content".to_vec()),("unknown",b"{}\n".to_vec()),
        ("intent",format!("{i}\n").into_bytes()),("stopped_io",format!("{i}\n{{\"stage\":\"stopped\",\"code\":\"a_io_preserved\"}}\n").into_bytes()),
        ("stopped",format!("{i}\n{{\"stage\":\"stopped\",\"code\":\"a_sqlite_error\"}}\n").into_bytes()),
        ("published",format!("{i}\n{{\"stage\":\"published\"}}\n").into_bytes())];
    for (state,bytes) in cases {
        let (base,c)=control(true);write_record(base.path(),&bytes);
        for name in [".v15-a-init.pending.db",".v15-a-init.pending.receipt.json"]{fresh_file(&c.root.join(name)).unwrap().write_all(b"preserved pending bytes").unwrap();}
        let before=snapshot(base.path(),&format!("IO-record-{state}-before"));let s=super::super::io_probe::code(&c);println!("{state}: {s}");bounded(&s);
        assert_eq!(s,format!("a_diag_preserved:f25:z1:e_{state}:h0:p0:c0:q0"));
        assert_eq!(before,snapshot(base.path(),&format!("IO-record-{state}-after")));
    }
}
#[tokio::test]
async fn io_probe_complete_profile_remains_blocked_and_unknown_journal_is_not_recovered() {
    let (base,c)=control(false);let p=initialize(&c.root,AT).await.unwrap();
    let before=snapshot(base.path(),"IO-complete-before");
    assert_eq!(super::super::io_probe::code(&c),"a_diag_preserved:f7:z1:e_absent:h1:p0:c1:q0");
    assert_eq!(before,snapshot(base.path(),"IO-complete-after"));
    fresh_file(&c.root.join(format!("{DB}-journal"))).unwrap().write_all(b"unknown journal: never open SQLite").unwrap();
    let before=snapshot(base.path(),"IO-journal-before");
    assert_eq!(super::super::io_probe::code(&c),"a_diag_preserved:f39:z1:e_absent:h1:p0:c1:q0");
    assert_eq!(before,snapshot(base.path(),"IO-journal-after"));
    // No Owner/admit/recovery is invoked in this probe, even for h1/c1.
    assert_eq!(p.receipt.schema_version,15001);
}
#[test]
fn io_probe_unknown_entries_links_and_oversize_evidence_preserved() {
    for kind in ["unknown","record_link","record_large","lock_link","root_missing"] {
        let (base,c)=control(true);
        match kind {
            "unknown"=>{fresh_file(&c.root.join("private-unknown-content")).unwrap().write_all(b"never display this").unwrap();},
            "record_link"=>std::os::unix::fs::symlink(base.path().join("missing"),base.path().join(init_repair::RECORD)).unwrap(),
            "record_large"=>write_record(base.path(),&vec![b'x';16385]),
            "lock_link"=>{fs::rename(c.root.join(LOCK),base.path().join("saved-lock")).unwrap();std::os::unix::fs::symlink(base.path().join("saved-lock"),c.root.join(LOCK)).unwrap();},
            "root_missing"=>{fs::remove_file(c.root.join(LOCK)).unwrap();fs::remove_dir(&c.root).unwrap();},_=>unreachable!(),
        }
        let before=snapshot(base.path(),&format!("IO-reject-{kind}-before"));let s=super::super::io_probe::code(&c);println!("{kind}: {s}");bounded(&s);
        assert!(!s.contains("private") && !s.contains("never"));assert!(!s.contains("h1:c1"));
        assert_eq!(before,snapshot(base.path(),&format!("IO-reject-{kind}-after")));
    }
}
#[test]
fn io_probe_busy_owner_does_not_write_or_bypass_lock() {
    let (base,c)=control(true);let f=OpenOptions::new().read(true).write(true).open(c.root.join(LOCK)).unwrap();file_lock::try_lock(&f).unwrap();
    let before=snapshot(base.path(),"IO-busy-before");assert_eq!(super::super::io_probe::code(&c),"a_diag_preserved:lock_busy");
    assert_eq!(before,snapshot(base.path(),"IO-busy-after"));
}

#[tokio::test]
async fn io_probe_real_prepared_files_and_stopped_io_are_not_finished_or_replayed() {
    let (base,c)=control(true);
    let failure=init_repair::complete_with_hook(&c,AT,|stage|{
        if stage=="after_pending_receipt"{Err(io_fail(std::io::Error::from_raw_os_error(13)))}else{Ok(())}
    }).await.err().unwrap();assert_eq!(failure.code,"a_io_preserved");
    let before=snapshot(base.path(),"IO-prepared-before");
    let code=super::super::io_probe::code(&c);println!("controlled synthetic fault, not a phone result: {code}");
    assert_eq!(code,"a_diag_preserved:f25:z1:e_stopped_io:h0:p1:c0:q1");bounded(&code);
    assert_eq!(before,snapshot(base.path(),"IO-prepared-after"));
    assert!(!c.root.join(DB).exists());assert!(!c.root.join(RECEIPT).exists());
}
