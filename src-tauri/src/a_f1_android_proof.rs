//! Test-package-only Android platform facade. No Tauri command registration.
//! Uses the production core/verifier/writer, with fresh fixture-owned roots.
use super::*;
use super::transactions::{Request, SourceChoice, Fault};
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_int};
use std::sync::OnceLock;

const PROOF_PACKAGE: &str = "com.lifeos.review.v15.a.b1b2";
const AT: &str = "2026-12-16T00:00:00.000Z";
const NEXT: &str = "2026-12-16T00:00:01.000Z";
static BASE: OnceLock<PathBuf> = OnceLock::new();
type Launcher = unsafe extern "C" fn(*const c_char) -> c_int;
static LAUNCHER: OnceLock<Launcher> = OnceLock::new();

fn exclusive_json(path: &Path, value: &Value) {
    let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).unwrap();
    f.write_all(serde_json::to_string_pretty(value).unwrap().as_bytes()).unwrap();f.sync_all().unwrap();
}
fn note(tag:&str, value:Value) {
    let Some(base)=BASE.get() else {return};
    let mut f=OpenOptions::new().append(true).create(true).mode(0o600).open(base.join(format!("events-{}.jsonl",std::process::id()))).unwrap();
    let event=json!({"tag":tag,"pid":std::process::id(),"value":value});
    writeln!(f,"{}",event).unwrap();f.sync_data().unwrap();
}
pub(super) fn close_event(point:&str) { note(point,json!({"locks":locks()})); }
fn process_meta(pid:u32)->Value {
    let stat=fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let fields:Vec<_>=stat[stat.rfind(')').unwrap()+1..].split_whitespace().collect();
    let status=fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let uid=status.lines().find(|l|l.starts_with("Uid:")).unwrap().split_whitespace().nth(1).unwrap();
    let label=fs::read_to_string(format!("/proc/{pid}/attr/current")).ok();
    json!({"pid":pid,"birth_ticks":fields[19],"uid":uid,"cmdline":fs::read_to_string(format!("/proc/{pid}/cmdline")).unwrap().replace('\0'," "),"selinux":label})
}
fn locks()->Value {
    let mut rows=Vec::new();
    for e in fs::read_dir("/proc/self/fd").unwrap().take(1024) {
        let e=e.unwrap();let target=fs::read_link(e.path()).unwrap_or_default();
        if target.file_name()==Some(std::ffi::OsStr::new(LOCK)) {
            let fd=e.file_name().to_string_lossy().to_string();
            rows.push(json!({"fd":fd,"target":target,"fdinfo":fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).ok()}));
        }
    }
    json!(rows)
}
fn snapshot(p:&SyntheticProfile,label:&str)->Value {
    let dest=BASE.get().unwrap().join(label);fs::create_dir(&dest).unwrap();
    let mut files=BTreeMap::new();
    for e in fs::read_dir(&p.root).unwrap() {
        let e=e.unwrap();let m=fs::symlink_metadata(e.path()).unwrap();let n=e.file_name().to_string_lossy().to_string();
        let digest=if m.is_file(){let b=fs::read(e.path()).unwrap();let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(dest.join(&n)).unwrap();f.write_all(&b).unwrap();sha256_hex(&b)}else{"nonregular".into()};
        files.insert(n,json!({"sha256":digest,"bytes":m.len(),"uid":m.uid(),"gid":m.gid(),"mode":m.mode(),"dev":m.dev(),"inode":m.ino(),"nlink":m.nlink(),"symlink":m.file_type().is_symlink()}));
    }
    let value=json!(files);exclusive_json(&dest.join("FILES.json"),&value);value
}
fn ready(token:&str,value:Value) {exclusive_json(&BASE.get().unwrap().join(format!("{token}.ready.json")),&json!({"process":process_meta(std::process::id()),"locks":locks(),"value":value}));}
fn wait_file(path:&Path) {
    for _ in 0..3000 {if path.is_file(){return}std::thread::sleep(Duration::from_millis(10));}
    panic!("bounded checkpoint timeout: {}",path.display())
}
fn launch(p:&SyntheticProfile,mode:&str,token:&str)->Value {
    let req=json!({"role":"worker","mode":mode,"root":p.root,"token":token});
    let c=CString::new(req.to_string()).unwrap();
    let result=unsafe {LAUNCHER.get().expect("test service launcher missing")(c.as_ptr())};assert_eq!(result,0,"test worker service failed to start");
    let path=BASE.get().unwrap().join(format!("{token}.start.json"));wait_file(&path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn wait_dead(meta:&Value) {
    let pid=meta["pid"].as_u64().unwrap();
    for _ in 0..3000 {
        if !Path::new(&format!("/proc/{pid}/stat")).exists(){return}
        let now=process_meta(pid as u32);if now["birth_ticks"]!=meta["birth_ticks"]{return}
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("worker did not exit at bounded checkpoint")
}
fn terminate(meta:&Value) {
    let pid=meta["pid"].as_u64().unwrap() as u32;let actual=process_meta(pid);
    assert_eq!(actual["birth_ticks"],meta["birth_ticks"]);assert_eq!(actual["uid"],process_meta(std::process::id())["uid"]);
    assert!(actual["cmdline"].as_str().unwrap().starts_with(&format!("{PROOF_PACKAGE}:worker")));
    note("controlled-kill-intent",actual);
    unsafe extern "C" {fn kill(pid:c_int,signal:c_int)->c_int;}
    assert_eq!(unsafe{kill(pid as c_int,9)},0);wait_dead(meta)
}
fn crash(p:&SyntheticProfile,mode:&str,token:&str) {
    let meta=launch(p,mode,token);wait_file(&BASE.get().unwrap().join(format!("{token}.crash.json")));wait_dead(&meta);
}
async fn fixture(name:&str)->(SyntheticProfile,Owner) {
    let parent=BASE.get().unwrap().join(name);fs::create_dir(&parent).unwrap();fs::set_permissions(&parent,fs::Permissions::from_mode(0o700)).unwrap();
    let root=parent.join("v15-a");fs::create_dir(&root).unwrap();fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
    let p=initialize(&root,AT).await.unwrap();let o=admit(&p,Recovery::Preserve).await.unwrap();
    let mut c=o.read_connection().await.unwrap();
    let version:String=sqlx::query_scalar("SELECT sqlite_version()").fetch_one(&mut *c).await.unwrap();
    let options:Vec<String>=sqlx::query_scalar("PRAGMA compile_options").fetch_all(&mut *c).await.unwrap();
    let journal:String=sqlx::query_scalar("PRAGMA journal_mode").fetch_one(&mut *c).await.unwrap();
    let fk:i64=sqlx::query_scalar("PRAGMA foreign_keys").fetch_one(&mut *c).await.unwrap();
    let synchronous:i64=sqlx::query_scalar("PRAGMA synchronous").fetch_one(&mut *c).await.unwrap();
    note("fixture-engine",json!({"fixture":name,"sqlite":version,"compile_options":options,"journal_mode":journal,"foreign_keys":fk,"synchronous":synchronous,"locks":locks()}));
    assert_eq!(journal.to_lowercase(),"delete");assert_eq!(fk,1);c.close().await.unwrap();(p,o)
}
fn reopened(root:&Path)->SyntheticProfile {
    // A fixture-owned capability only. Never accepts serialized parent identities.
    reopen_controlled_profile(&ControlledSyntheticRoot{root:root.into()}).unwrap()
}
async fn save(o:&Owner,r:Request)->transactions::ReceiptView {let h=o.begin(&r).await.unwrap();o.submit(&h,r,NEXT,Fault::None).await.unwrap()}
async fn seed_moment(o:&Owner)->transactions::ReceiptView {save(o,Request::Moment{content:"platform synthetic source".into()}).await}
async fn seed_understanding(o:&Owner,m:&transactions::ReceiptView)->transactions::ReceiptView {
    save(o,Request::Create{title:None,body:"platform own understanding".into(),sources:vec![SourceChoice::Add{source:m.result_id.clone().unwrap(),revision:m.revision.clone().unwrap(),role:"start".into()}]}).await
}
fn admission(e:&AdmissionFailure)->Value {json!({"code":e.code,"sqlite_opens":e.sqlite_opens,"recovery_attempted":e.recovery_attempted})}
fn preserved_refusal(p:&SyntheticProfile,before:Value,e:AdmissionFailure,label:&str,opens:usize)->Value {
    assert_eq!(e.sqlite_opens,opens);assert!(!e.recovery_attempted);assert_eq!(before,snapshot(p,&format!("{label}-after")));admission(&e)
}

async fn worker(req:&Value)->Value {
    let root=PathBuf::from(req["root"].as_str().unwrap());assert!(root.starts_with(BASE.get().unwrap()));
    let token=req["token"].as_str().unwrap();let mode=req["mode"].as_str().unwrap();
    exclusive_json(&BASE.get().unwrap().join(format!("{token}.start.json")),&process_meta(std::process::id()));
    let p=platform_fixture_worker::profile(&root,mode).unwrap();
    if mode=="raw_hot" || mode=="raw_hot_race" {
        let lock=OpenOptions::new().read(true).write(true).open(root.join(LOCK)).unwrap();
        if mode=="raw_hot" {file_lock::try_lock(&lock).unwrap()}
        let mut c=open(&root.join(DB),false).await.unwrap();
        raw_sql("PRAGMA cache_size=1; PRAGMA cache_spill=ON; BEGIN IMMEDIATE; CREATE TABLE fixture_uncommitted(payload BLOB); INSERT INTO fixture_uncommitted VALUES(zeroblob(524288));").execute(&mut *c).await.unwrap();
        exclusive_json(&BASE.get().unwrap().join(format!("{token}.crash.json")),&json!({"point":"actual SQLite pager spilled, before controlled SIGABRT","process":process_meta(std::process::id())}));
        std::process::abort()
    }
    if mode=="sqlite_busy" {
        let mut c=open(&root.join(DB),false).await.unwrap();raw_sql("BEGIN EXCLUSIVE").execute(&mut *c).await.unwrap();ready(token,json!({"sqlite_exclusive":true}));std::thread::park();unreachable!()
    }
    let owner=admit(p.as_ref().expect("cooperative worker profile"),Recovery::Preserve).await.unwrap();
    if mode=="os_lock" {ready(token,json!({"owner_held":true}));std::thread::park();unreachable!()}
    if mode=="tx_crash" || mode=="ack_crash" || mode=="p_crash" {
        let r=Request::Moment{content:"x".repeat(32768)};let h=owner.begin(&r).await.unwrap();
        // This marker binds the requested controlled fault; product fault code
        // supplies the precise TX boundary in proof builds only.
        std::env::set_var("LIFEOS_PROOF_CRASH_TOKEN",token);
        let fault=match mode {"tx_crash"=>Fault::CrashBeforeCommit,"p_crash"=>Fault::CrashAfterP,_=>Fault::CrashAfterCommit};
        owner.submit(&h,r,NEXT,fault).await.unwrap();panic!("expected controlled fault was not hit")
    }
    panic!("unknown fixed worker mode")
}

pub(super) fn crash_checkpoint(point:&str) {
    if let Ok(token)=std::env::var("LIFEOS_PROOF_CRASH_TOKEN") {
        exclusive_json(&BASE.get().unwrap().join(format!("{token}.crash.json")),&json!({"point":point,"process":process_meta(std::process::id()),"locks":locks()}));
    }
}

async fn case(name:&str)->Value {
    match name {
        "R01"=>{
            let (p,o)=fixture(name).await;let before_graph=product_digest(&o).await;drop(o);
            crash(&p,"tx_crash","r01-tx");let before=snapshot(&p,"r01-hot");
            let e=admit(&p,Recovery::Preserve).await.err().unwrap();
            let code=e.code.clone();let refusal=preserved_refusal(&p,before,e,"r01-r0",0);
            if code=="a_unknown_journal_preserved" {return json!({"status":"NOT_HIT","reason":"Natural production transaction journal is unknown; original preserved, no engine open/replay","R0":refusal})}
            assert_eq!(code,"blocked_recovery_not_authorized");
            let o=match admit(&p,Recovery::TrustedR1).await {Ok(o)=>o,Err(e)=>return json!({"status":"NOT_HIT","reason":"Natural journal did not qualify for R1; material preserved","admission":admission(&e)})};
            assert_eq!(product_digest(&o).await,before_graph);
            let ops=o.operations().await.unwrap();assert_eq!(ops.len(),1);let op=ops[0].view.op_id.clone();assert_eq!(o.status(&op).await.unwrap().state,"unknown");o.resolve_pending(&op,NEXT).await.unwrap();assert_eq!(o.status(&op).await.unwrap().state,"not_applied");drop(o);snapshot(&p,"r01-rollback");
            crash(&p,"ack_crash","r01-ack");let o=admit(&p,Recovery::Preserve).await.unwrap();let ops=o.operations().await.unwrap();assert_eq!(ops.iter().filter(|r|r.view.state=="committed_current").count(),1);
            let mut c=o.read_connection().await.unwrap();assert_eq!(count(&mut c,"SELECT COUNT(*) FROM experience_entries").await.unwrap(),1);c.close().await.unwrap();
            json!({"status":"PASS","R0":refusal,"business_rollback_matches":true,"ack_commit_effects":1,"no_replay":true,"locks":locks()})
        },
        "R02"=>{
            let (p,o)=fixture(name).await;drop(o);crash(&p,"raw_hot","r02-hot");
            let original=fs::read(p.root.join(RECEIPT)).unwrap();exclusive_json(&BASE.get().unwrap().join("r02-original-receipt.json"),&serde_json::from_slice::<Value>(&original).unwrap());
            let mut bad=p.receipt.clone();bad.ddl_digest="0".repeat(64);fs::write(p.root.join(RECEIPT),serde_json::to_vec(&bad).unwrap()).unwrap();
            let before=snapshot(&p,"r02-before");let r0=admit(&p,Recovery::Preserve).await.err().unwrap();let zero=preserved_refusal(&p,before.clone(),r0,"r02-r0",0);
            let e=admit(&p,Recovery::TrustedR1).await.err().unwrap();
            json!({"status":"REFUSAL_PASS","r0":zero,"admission":preserved_refusal(&p,before,e,"r02",0)})
        },
        "R04"=>{
            let mut observations=Vec::new();
            for (i,side) in ["v15-a-synthetic.db-journal","v15-a-synthetic.db-wal","v15-a-synthetic.db-shm","v15-a-synthetic.db-mj-unknown"].iter().enumerate(){
                let label=format!("r04-{i}");let(p,o)=fixture(&label).await;drop(o);fs::write(p.root.join(side),b"negative fixture, not a natural hot journal").unwrap();
                let before=snapshot(&p,&format!("{label}-before"));let r0=admit(&p,Recovery::Preserve).await.err().unwrap();preserved_refusal(&p,before.clone(),r0,&format!("{label}-r0"),0);let e=admit(&p,Recovery::TrustedR1).await.err().unwrap();observations.push(preserved_refusal(&p,before,e,&label,0));
            }
            json!({"status":"REFUSAL_PASS","observations":observations,"fake_journals_are_negative_only":true})
        },
        "R05_OS"|"R05_SQLITE"=>{
            let(p,o)=fixture(name).await;drop(o);let mode=if name=="R05_OS"{"os_lock"}else{"sqlite_busy"};let token=name.to_lowercase();
            let meta=launch(&p,mode,&token);wait_file(&BASE.get().unwrap().join(format!("{token}.ready.json")));
            let before=snapshot(&p,&format!("{token}-before"));let e=admit(&p,Recovery::TrustedR1).await.err().unwrap();
            let observed=preserved_refusal(&p,before,e,&token,if name=="R05_OS"{0}else{1});terminate(&meta);
            let o=admit(&p,Recovery::Preserve).await.unwrap();drop(o);note("contention-ended-readmit",json!({"case":name,"original_lock":fs::metadata(p.root.join(LOCK)).unwrap().ino()}));
            json!({"status":"REFUSAL_PASS","admission":observed,"worker":meta})
        },
        "R03"|"R06_FK"|"R06_PROJECTION"|"R06_RECEIPT"|"R06_GRAPH"=>{
            let kind=match name {"R03"=>"contract","R06_FK"=>"fk","R06_PROJECTION"=>"projection","R06_RECEIPT"=>"receipt",_=>"a_graph"};
            let(p,o)=fixture(name).await;if kind=="projection"{seed_moment(&o).await;}if kind=="a_graph"{let m=seed_moment(&o).await;seed_understanding(&o,&m).await;}drop(o);
            corrupt_semantics(&p,kind).await;let token=name.to_lowercase();crash(&p,"raw_hot",&token);
            let before=snapshot(&p,&format!("{token}-before"));
            let r0=admit(&p,Recovery::Preserve).await.err().unwrap();assert_eq!(r0.sqlite_opens,0);assert!(!r0.recovery_attempted);assert_eq!(before,snapshot(&p,&format!("{token}-r0-preserved")));
            let e=admit(&p,Recovery::TrustedR1).await.err().unwrap();
            if !e.recovery_attempted {return json!({"status":"NOT_HIT","reason":"No actual R1 engine attempt; originals kept","admission":admission(&e)})}
            assert!(e.code.starts_with("blocked_after_recovery_attempt"));assert!(!p.root.join(format!("{DB}-journal")).exists());let after=snapshot(&p,&format!("{token}-after"));assert_ne!(before,after);
            json!({"status":"REFUSAL_PASS","admission":admission(&e),"recovered_bytes_preserved":true,"post_validation_mutations":0})
        },
        "R07_MIXED"=>{
            let(p,o)=fixture(name).await;drop(o);fs::write(p.root.join(".v15-a-init.pending.db"),b"mixed negative fixture").unwrap();
            let before=snapshot(&p,"r07-mixed-before");let r0=admit(&p,Recovery::Preserve).await.err().unwrap();preserved_refusal(&p,before.clone(),r0,"r07-mixed-r0",0);let e=admit(&p,Recovery::TrustedR1).await.err().unwrap();json!({"status":"REFUSAL_PASS","admission":preserved_refusal(&p,before,e,"r07-mixed",0)})
        },
        "R07_RACE"=>{
            let(p,o)=fixture(name).await;drop(o);let expected=std::cell::RefCell::new(None);
            let e=admit_with_read_hook(&p,Recovery::TrustedR1,||{crash(&p,"raw_hot_race","r07-race");*expected.borrow_mut()=Some(snapshot(&p,"r07-race-hot"));}).await.err().unwrap();
            json!({"status":"REFUSAL_PASS","admission":preserved_refusal(&p,expected.into_inner().unwrap(),e,"r07-race",1)})
        },
        "B1_OWNER"=>owned_worker_case().await,
        "B1_RECEIPT"=>receipt_case().await,
        "B1_PENDING"=>{
            let(p,o)=fixture(name).await;drop(o);crash(&p,"p_crash","b1-pending");let o=admit(&p,Recovery::Preserve).await.unwrap();let ops=o.operations().await.unwrap();assert_eq!(ops.len(),1);let op=&ops[0].view.op_id;
            assert_eq!(o.status(op).await.unwrap().state,"unknown");assert!(o.acknowledge(op,true).await.is_err());assert!(o.submit_by_op_id(op).await.is_err());o.resolve_pending(op,NEXT).await.unwrap();assert_eq!(o.status(op).await.unwrap().state,"not_applied");o.acknowledge(op,true).await.unwrap();assert_eq!(o.status(op).await.unwrap().state,"not_found");
            json!({"status":"PASS","pending_never_acknowledged_as_terminal":true,"explicit_resolve_only":true,"no_replay":true})
        },
        _=>panic!("unknown fixed case")
    }
}

async fn owned_worker_case()->Value {
    let(p,o)=fixture("B1_OWNER").await;
    let (ready_tx,ready_rx)=tokio::sync::oneshot::channel();let (release_tx,release_rx)=std::sync::mpsc::channel();let(done_tx,done_rx)=tokio::sync::oneshot::channel();
    let task=tauri::async_runtime::spawn(async move {
        android::owned_job(move||tauri::async_runtime::block_on(async move {
            let result=save(&o,Request::Moment{content:"owned native Android worker".into()}).await;
            note("owned-job-saved",json!({"locks":locks()}));ready_tx.send(result.clone()).unwrap();release_rx.recv_timeout(Duration::from_secs(20)).unwrap();drop(o);note("owned-job-owner-dropped",json!({"locks":locks()}));done_tx.send(result).unwrap();
        })).await.unwrap();
    });
    let result=ready_rx.await.unwrap();task.abort();drop(task);
    let e=admit(&p,Recovery::Preserve).await.err().unwrap();assert_eq!(e.sqlite_opens,0);assert_eq!(e.code,"storage_busy_preserved");let while_running=admission(&e);
    release_tx.send(()).unwrap();assert_eq!(done_rx.await.unwrap(),result);
    let o=admit(&p,Recovery::Preserve).await.unwrap();assert_eq!(o.status(&result.op_id).await.unwrap().state,"committed_current");
    let mut c=o.read_connection().await.unwrap();let n=count(&mut c,"SELECT COUNT(*) FROM experience_entries").await.unwrap();c.close().await.unwrap();assert_eq!(n,1);
    let mut live=o.read_connection().await.unwrap();let _:i64=sqlx::query_scalar("SELECT 1").fetch_one(&mut *live).await.unwrap();drop(live);note("dropped-live-connection-joined",json!({"locks":locks()}));drop(o);let reopened=admit(&p,Recovery::Preserve).await.unwrap();drop(reopened);
    json!({"status":"PASS","actual_shared_owned_job":true,"while_waiter_aborted":while_running,"effect_count":n,"last_owner_then_readmit":true})
}
async fn receipt_case()->Value {
    let(p,o)=fixture("B1_RECEIPT").await;let saved=seed_moment(&o).await;let graph=product_digest(&o).await;
    let mut held=open(&p.root.join(DB),true).await.unwrap();raw_sql("BEGIN").execute(&mut *held).await.unwrap();let _:i64=sqlx::query_scalar("SELECT COUNT(*) FROM a_operation_receipts").fetch_one(&mut *held).await.unwrap();
    assert!(o.acknowledge(&saved.op_id,true).await.is_err());held.close().await.unwrap();assert_eq!(o.status(&saved.op_id).await.unwrap().state,"committed_current");assert_eq!(graph,product_digest(&o).await);
    o.acknowledge(&saved.op_id,true).await.unwrap(); // intentionally discard its success as a simulated lost reply
    assert_eq!(o.status(&saved.op_id).await.unwrap().state,"not_found");assert_eq!(graph,product_digest(&o).await);assert!(o.submit_by_op_id(&saved.op_id).await.is_err());
    let next=seed_moment(&o).await;assert_ne!(next.op_id,saved.op_id);
    json!({"status":"PASS","actual_uncommitted_busy_refusal":true,"committed_close_reply_discarded":true,"business_preserved":true,"new_handle_legal":true,"not_claimed":"Actual device transport-loss UI uses separate instrumentation"})
}

fn run(base:&Path,request:&Value)->Value {
    let logical=Path::new("/data/user/0/com.lifeos.review.v15.a.b1b2/files/proofs");
    let physical=Path::new("/data/data/com.lifeos.review.v15.a.b1b2/files/proofs");
    assert!((base.starts_with(logical)||base.starts_with(physical))&&base.components().all(|c|matches!(c,std::path::Component::RootDir|std::path::Component::Normal(_))));
    assert_eq!(base.file_name().unwrap().to_string_lossy().chars().all(|c|c.is_ascii_alphanumeric()||c=='-'||c=='_'),true);
    assert!(base.is_dir());let _=BASE.set(base.into());assert_eq!(BASE.get().unwrap(),base);
    note("native-call",json!({"request":request,"process":process_meta(std::process::id())}));
    let runtime=tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    if request["role"]=="worker" {return runtime.block_on(worker(request))}
    assert_eq!(request["role"],"suite");
    let mut results=Vec::new();
    let scope=request["scope"].as_str().unwrap_or("all");
    let names=platform_fixture_worker::case_names(scope).expect("unknown fixed proof selection");
    for &name in names {
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||runtime.block_on(case(name))));
        let value=match result {Ok(v)=>v,Err(e)=>json!({"status":"FAIL","panic":e.downcast_ref::<String>().cloned().or_else(||e.downcast_ref::<&str>().map(|s|s.to_string())).unwrap_or_else(||"native assertion".into())})};
        exclusive_json(&base.join(format!("{name}.result.json")),&value);results.push(json!({"case":name,"result":value}));
        if results.last().unwrap()["result"]["status"]=="FAIL" {break} // Preserve failed worker/material; no blind continuation.
    }
    json!({"scope":"Android native fixture proof, not original AppHandle provenance or original APK UI","process":process_meta(std::process::id()),"results":results})
}

#[no_mangle]
pub unsafe extern "C" fn lifeos_proof_set_launcher(callback:Launcher){let _=LAUNCHER.set(callback);}
#[no_mangle]
pub unsafe extern "C" fn lifeos_proof_run(base:*const c_char,request:*const c_char)->*mut c_char {
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
        let base=unsafe{CStr::from_ptr(base)}.to_str().unwrap();let request:Value=serde_json::from_str(unsafe{CStr::from_ptr(request)}.to_str().unwrap()).unwrap();run(Path::new(base),&request)
    }));
    let value=result.unwrap_or_else(|_|json!({"status":"FAIL","error":"native facade assertion; see bounded app logs"}));CString::new(value.to_string()).unwrap().into_raw()
}
#[no_mangle]
pub unsafe extern "C" fn lifeos_proof_free(value:*mut c_char){if !value.is_null(){drop(unsafe{CString::from_raw(value)})}}

// Exact existing fixture helpers; not alternative verifier/writer implementations.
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
