use super::*;
use api::{Api, Input};

fn input(value: Value) -> Input { serde_json::from_value(value).unwrap() }

#[test]
#[ignore = "Fresh synthetic stdin fixture for browser tests; not Android IPC or a standalone acceptance case"]
fn p3_browser_native_fixture() {
    browser_fixture(false,false);
}

#[test]
#[ignore = "Month-scale synthetic browser fixture, fresh temporary root only"]
fn v15_month_browser_fixture() {
    browser_fixture(true,false);
}

async fn seed_month(owner: &Owner) {
    // Deliberately span local midnight in Taipei. No clock or fixture capability in IPC.
    for n in 1..=25 {
        let at = format!("2026-11-{:02}T{}:30:00.000Z", (n+1)/2, if n%2==0 {16} else {15});
        let content = match n {
            1 => "散步時想起了 ＡＢＣ 茶店。".into(),
            2 => "清除後不該找到的字串".into(),
            23 => "我已經說了，對方仍然沒回應。".into(),
            24 => "線索還不夠，先不下結論。".into(),
            25 => "希望被理解，當時卻沒說出口。".into(),
            _ => format!("散步日記 {n:02}，今天繞了另一條路。"),
        };
        let m = submit(owner,Request::Moment{content},&at).await;
        if n<=12 {
            let id=m.result_id.unwrap();
            let revision=m.revision.unwrap();
            let u=submit(owner,Request::Create {
                title: if n==1 {None} else {Some(format!("散步時的想法 {n:02}"))},
                body:format!("第 {n:02} 次，我想多留意不同的情境。"),
                sources:vec![SourceChoice::Add{source:id.clone(),revision:revision.clone(),role:"start".into()}],
            },&at).await;
            if n==2 {
                submit(owner,Request::DeleteMoment{id,expected:revision},LATER).await;
            } else if n==1 {
                submit(owner,Request::CorrectMoment{id,expected:revision,content:"散步時想起了 ＮＥＷ 茶店。".into()},NEXT).await;
                submit(owner,Request::Revise{id:u.result_id.unwrap(),expected:u.revision.unwrap(),
                    title:None,body:"原來在不同的地方，我會有不同的想法。".into(),
                    sources:vec![SourceChoice::Keep(1)]},NEXT).await;
            }
        }
    }
}

#[cfg(feature="android-v15-full")]
#[test]
#[ignore = "Local synthetic reviewed answer UI fixture only"]
fn v15_answer_browser_fixture() {
    browser_fixture(false,true)
}
fn browser_fixture(month:bool,_answer:bool) {
    use std::io::{BufRead, Write};
    let runtime=tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let (_temp,_profile,owner)=runtime.block_on(fixture());
    if month { runtime.block_on(seed_month(&owner)); }
    #[cfg(feature="android-v15-full")]
    if _answer {
        runtime.block_on(async {
            let m=submit(&owner,Request::Moment{content:"合成散步片刻".into()},"2026-11-08T12:00:00.000Z").await;
            reflection::examples::exercise(&owner,m.result_id.unwrap(),m.revision.unwrap()).await;
        });
    }
    snapshot(&_profile,"P3-browser-initial");
    let api=Api::new(owner);
    let stdin=std::io::stdin();
    for line in stdin.lock().lines() {
        let line=line.unwrap();
        let envelope:Value=serde_json::from_str(&line).unwrap();
        if envelope["command"]=="fixture_shutdown" { snapshot(&_profile,"P3-browser-final"); break; }
        let command=envelope["command"].as_str().unwrap();
        let a=&envelope["args"];
        let text=|key:&str|a[key].as_str().unwrap_or("");
        let optional=|key:&str|a[key].as_str();
        let result=runtime.block_on(async {
            match command {
                "v15_a_storage_status"=>api.ready().await,
                #[cfg(feature="android-v15-full")]
                "v15_core"=>match serde_json::from_value::<super::super::full_ipc::Command>(a["request"].clone()){
                    Ok(cmd)=>cmd.run(&api).await,
                    Err(_)=>Err(fail("core_invalid_command")),
                },
                #[cfg(all(feature="android-v15-full",not(target_os="android")))]
                "fixture_transport" if a["confirmed"]==true=>api.comparison.fixture_exchange(&api.owner,text("token"),text("scenario")).await,
                #[cfg(all(feature="android-v15-full",not(target_os="android")))]
                "fixture_question" if a["confirmed"]==true=>reflection::examples::offline_reply(&api,text("token")).await,
                "fixture_full_export" if a["confirmed"]==true=>api.export_fixture().await,
                "v15_a_moment_list"=>api.moments(a["limit"].as_u64().unwrap_or(10) as usize,optional("cursor")).await,
                "v15_a_moment_get"=>api.moment(text("id"),optional("revision")).await,
                "v15_a_understanding_list"=>api.understandings(a["limit"].as_u64().unwrap_or(10) as usize,optional("cursor")).await,
                "v15_a_understanding_get"=>api.understanding(text("id"),optional("revision")).await,
                "v15_a_understanding_by_moment"=>api.by_moment(text("id")).await,
                "v15_a_begin_edit"=>match serde_json::from_value(a["request"].clone()) {Ok(r)=>api.begin(r).await,Err(_)=>Err(fail("a_invalid_input"))},
                "v15_a_submit"=>match serde_json::from_value(a["request"].clone()) {Ok(r)=>api.submit(text("handle"),r).await,Err(_)=>Err(fail("a_invalid_input"))},
                "v15_a_abandon_edit"=>api.abandon(text("handle")).await.map(|_|Value::Null),
                "v15_a_operation_status"=>api.status(text("opId")).await,
                "v15_a_operation_list"=>api.operations().await,
                "v15_a_resolve_pending" if a["confirmed"]==true=>api.resolve(text("opId")).await,
                "v15_a_acknowledge_operation"=>api.acknowledge(text("opId"),a["confirmed"]==true).await,
                _=>Err(fail("a_fixed_command_only")),
            }
        });
        let response=match result {Ok(v)=>json!({"ok":true,"value":v}),Err(e)=>json!({"ok":false,"code":e.code})};
        println!("A_BRIDGE_REPLY {response}");std::io::stdout().flush().unwrap();
    }
}
async fn save(api: &Api, value: Value) -> Value {
    let request=input(value);
    let h=api.begin(request.clone()).await.unwrap();
    api.submit(h["handle"].as_str().unwrap(),request).await.unwrap()
}

#[test]
fn p2_input_rejects_paths_sql_faults_op_id_and_unknown_fields() {
    for (key,value) in [("path",json!("/other/profile")),("sql",json!("SELECT 1")),("fault",json!("after_p")),("op_id",json!("op_old")),("at",json!(AT))] {
        let mut request=json!({"kind":"moment_create","content":"synthetic"});
        request[key]=value;
        assert!(serde_json::from_value::<Input>(request).is_err(),"{key}");
    }
    assert!(serde_json::from_value::<Input>(json!({"kind":"restore","content":"synthetic"})).is_err());
}

#[tokio::test]
async fn p2_fixed_api_journey_exact_sources_revisions_and_followup() {
    let (_t,_p,o)=fixture().await;
    let api=Api::new(o);
    assert_eq!(api.ready().await.unwrap()["schema_version"],VERSION);
    let m=save(&api,json!({"kind":"moment_create","content":"synthetic first moment"})).await;
    let sources=json!([{"action":"add","source":m["result_id"],"revision":m["revision"],"role":"start"}]);
    let u=save(&api,json!({"kind":"u_create","title":null,"body":"my synthetic understanding","sources":sources})).await;
    let v=save(&api,json!({"kind":"u_revise","id":u["result_id"],"expected":u["revision"],"title":null,"body":"my revised view","sources":[{"action":"keep","ordinal":1}]})).await;
    let follow=save(&api,json!({"kind":"moment_create_linked","content":"later synthetic moment","understanding":u["result_id"],"expected":v["revision"]})).await;
    let detail=api.moment(follow["result_id"].as_str().unwrap(),None).await.unwrap();
    assert_eq!(detail["links"][0]["revision"],v["revision"]);
    let current=api.understanding(u["result_id"].as_str().unwrap(),None).await.unwrap();
    assert_eq!(current["seq"],2);assert_eq!(current["refs"].as_array().unwrap().len(),1);
    assert_eq!(current["refs"][0]["revision"],m["revision"]);
    assert_eq!(current["predecessor"], u["revision"]);
    let first=api.understanding(u["result_id"].as_str().unwrap(),current["predecessor"].as_str()).await.unwrap();
    assert!(first["predecessor"].is_null());
    assert!(first["created_at"].is_string());
    assert_eq!(first["created_at"],current["created_at"]);
    assert_eq!(first["saved_at"],first["created_at"]);
    assert!(current["saved_at"].as_str().unwrap() >= first["saved_at"].as_str().unwrap());
    let entries = api.moments(10,None).await.unwrap();
    let linked = entries["items"].as_array().unwrap().iter().find(|e| e["id"]==follow["result_id"]).unwrap();
    assert_eq!(linked["links"],detail["links"]);
    assert!(api.understanding(u["result_id"].as_str().unwrap(),m["revision"].as_str()).await.is_err());
    assert_eq!(api.understanding(u["result_id"].as_str().unwrap(),u["revision"].as_str()).await.unwrap()["body"],"my synthetic understanding");
    let a=api.moments(1,None).await.unwrap();
    let b=api.moments(1,a["cursor"].as_str()).await.unwrap();
    assert_ne!(a["items"][0]["id"],b["items"][0]["id"]);
    assert!(api.understandings(10,a["cursor"].as_str()).await.is_err());
    assert!(api.moment(m["result_id"].as_str().unwrap(),follow["revision"].as_str()).await.is_err());
    assert!(api.by_moment(m["result_id"].as_str().unwrap()).await.unwrap().as_array().unwrap().contains(&u["result_id"]));
}

#[tokio::test]
async fn p2_terminal_closure_lost_response_does_not_replay_or_forbid_new_handle() {
    let (_t,_p,o)=fixture().await;
    let api=Api::new(o);
    let request=input(json!({"kind":"moment_create","content":"one original effect"}));
    let h=api.begin(request.clone()).await.unwrap();
    let token=h["handle"].as_str().unwrap();
    let (one,two)=tokio::join!(api.submit(token,request.clone()),api.submit(token,request.clone()));
    let saved=one.unwrap();assert_eq!(saved,two.unwrap());
    let op=saved["op_id"].as_str().unwrap();
    assert!(api.acknowledge(op,false).await.is_err());
    assert_eq!(api.status(op).await.unwrap()["state"],"committed_current");
    // A real receipt DELETE commits; the transport fixture discards its reply.
    // This is deliberately labelled simulated reply loss, not a device IPC run.
    let dropped_reply=api.acknowledge(op,true).await.unwrap();
    assert_eq!(dropped_reply["closure"],"closed");drop(dropped_reply);
    assert_eq!(api.status(op).await.unwrap()["state"],"not_found");
    assert!(api.submit(op,request).await.is_err());
    assert_eq!(api.moments(50,None).await.unwrap()["items"].as_array().unwrap().len(),1);
    assert_eq!(api.moment(saved["result_id"].as_str().unwrap(),None).await.unwrap()["content"],"one original effect");
    let next=save(&api,json!({"kind":"moment_create","content":"new intentional legal operation"})).await;
    assert_ne!(saved["result_id"],next["result_id"]);
    assert_eq!(api.moments(50,None).await.unwrap()["items"].as_array().unwrap().len(),2);
}

#[tokio::test]
async fn p4_terminal_receipt_delete_not_committed_on_sqlite_busy_preserves_business() {
    let (_t,p,o)=fixture().await;
    let api=Api::new(o);
    let saved=save(&api,json!({"kind":"moment_create","content":"synthetic saved before closure failure"})).await;
    let op=saved["op_id"].as_str().unwrap();
    let before=snapshot(&p,"P4-ack-busy-before");
    // A real competing SQLite reservation refuses the DELETE before commit.
    // This fixture owns the DB; no production IPC exposes a connection or SQL.
    let mut blocker=open(&p.root.join(DB),false).await.unwrap();
    sqlx::query("BEGIN IMMEDIATE").execute(&mut *blocker).await.unwrap();
    let error=api.acknowledge(op,true).await.unwrap_err();
    assert_eq!(error.code,"storage_busy_preserved");
    sqlx::query("ROLLBACK").execute(&mut *blocker).await.unwrap();
    blocker.close().await.unwrap();
    assert_eq!(before,snapshot(&p,"P4-ack-busy-after"));
    assert_eq!(api.status(op).await.unwrap(),saved);
    assert_eq!(api.operations().await.unwrap().as_array().unwrap().len(),1);
    assert_eq!(api.moments(50,None).await.unwrap()["items"].as_array().unwrap().len(),1);
    assert_eq!(api.moment(saved["result_id"].as_str().unwrap(),None).await.unwrap()["content"],"synthetic saved before closure failure");
}

#[tokio::test]
async fn p2_delete_preview_uses_bound_snapshot_and_removed_sources_do_not_leak() {
    let (_t,_p,o)=fixture().await;
    let api=Api::new(o);
    let m=save(&api,json!({"kind":"moment_create","content":"synthetic source to remove"})).await;
    let u=save(&api,json!({"kind":"u_create","title":null,"body":"my own retained words","sources":[{"action":"add","source":m["result_id"],"revision":m["revision"],"role":"start"}]})).await;
    let deletion=input(json!({"kind":"moment_delete","id":m["result_id"],"expected":m["revision"]}));
    let first=api.begin(deletion.clone()).await.unwrap();
    assert_eq!(first["impact"]["source_references"],1);
    let revised=save(&api,json!({"kind":"u_revise","id":u["result_id"],"expected":u["revision"],"title":null,"body":"still mine","sources":[{"action":"keep","ordinal":1}]})).await;
    let e=api.submit(first["handle"].as_str().unwrap(),deletion.clone()).await.unwrap_err();
    assert_eq!(e.code,"a_stale_preview");
    assert!(api.moment(m["result_id"].as_str().unwrap(),None).await.is_ok());
    let fresh=api.begin(deletion.clone()).await.unwrap();
    assert_eq!(fresh["impact"]["source_references"],2);
    api.submit(fresh["handle"].as_str().unwrap(),deletion).await.unwrap();
    assert!(api.moment(m["result_id"].as_str().unwrap(),m["revision"].as_str()).await.is_err());
    let current=api.understanding(u["result_id"].as_str().unwrap(),None).await.unwrap();
    assert_eq!(current["body"],"still mine");
    assert_eq!(current["refs"][0]["state"],"removed");assert!(current["refs"][0]["source"].is_null());
    let d=input(json!({"kind":"u_delete","id":u["result_id"],"expected":revised["revision"]}));
    let h=api.begin(d.clone()).await.unwrap();assert_eq!(h["impact"]["revisions"],2);
    api.submit(h["handle"].as_str().unwrap(),d).await.unwrap();
    assert!(api.understanding(u["result_id"].as_str().unwrap(),None).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn p4_owned_worker_keeps_owner_after_ipc_waiter_abort_until_job_finishes() {
    let (_t,p,o)=fixture().await;
    let api=Api::new(o);
    let (ready_tx,ready_rx)=tokio::sync::oneshot::channel();
    let (release_tx,release_rx)=std::sync::mpsc::channel();
    let (done_tx,done_rx)=tokio::sync::oneshot::channel();
    let task=tauri::async_runtime::spawn(async move {
      owned_job(move || {
        let saved=tauri::async_runtime::block_on(async move {
            let saved=save(&api,json!({"kind":"moment_create","content":"one effect after lost IPC waiter"})).await;
            ready_tx.send(saved.clone()).unwrap();
            release_rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
            drop(api); // release only after all awaited SQLx connections closed
            saved
        });
        done_tx.send(saved).unwrap();
      }).await.unwrap();
    });
    let saved=tokio::time::timeout(std::time::Duration::from_secs(10),ready_rx).await.unwrap().unwrap();
    task.abort(); drop(task); // abort/drop this test's waiter, not another process
    let error=admit(&p,Recovery::Preserve).await.err().unwrap();
    assert_eq!(error.code,"storage_busy_preserved"); assert_eq!(error.sqlite_opens,0);
    release_tx.send(()).unwrap();
    assert_eq!(tokio::time::timeout(std::time::Duration::from_secs(10),done_rx).await.unwrap().unwrap(),saved);
    let owner=admit(&p,Recovery::Preserve).await.unwrap();
    assert_eq!(owner.status(saved["op_id"].as_str().unwrap()).await.unwrap().state,"committed_current");
    let mut c=owner.read_connection().await.unwrap();
    assert_eq!(count(&mut c,"SELECT COUNT(*) FROM experience_entries").await.unwrap(),1);
    c.close().await.unwrap();
}

#[tokio::test]
async fn full_portability_pins_revisions_across_reopen_and_excludes_retired_content() {
    let (_temp, profile, owner) = fixture().await;
    let m = moment(&owner).await;
    let u = submit(&owner, new_u(&m), LATER).await;
    let corrected = submit(&owner, Request::CorrectMoment {
        id: m.result_id.clone().unwrap(),
        expected: m.revision.clone().unwrap(),
        content: "已更正的測試句子".into(),
    }, LATER).await;
    let bundle = portability::bundle(&owner,NEXT).await.unwrap();
    assert_eq!(bundle["sourceRevisions"].as_array().unwrap().len(),2);
    assert_eq!(bundle["understandingSources"][0]["source_revision_id"],m.revision.clone().unwrap());
    assert_eq!(bundle["sources"][0]["current_revision_id"],corrected.revision.clone().unwrap());
    assert_eq!(bundle["manifest"]["omittedByPolicy"]["receipt"],3);
    assert!(!bundle.to_string().contains(&m.op_id));
    drop(owner);
    let owner = admit(&profile,Recovery::Preserve).await.unwrap();
    assert_eq!(bundle,portability::bundle(&owner,NEXT).await.unwrap());
    let export = tempfile::tempdir().unwrap();
    let file = portability::publish(export.path(),&bundle).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap(),bundle);
    let mut bad = bundle.clone();
    bad["sourceRevisions"][0]["authorship"]=json!("ai");
    assert!(portability::publish(export.path(),&bad).is_err());
    assert_eq!(fs::read_dir(export.path()).unwrap().count(),1);
    submit(&owner,Request::DeleteMoment{id:m.result_id.unwrap(), expected:corrected.revision.unwrap()},NEXT).await;
    let scrubbed = portability::bundle(&owner,NEXT).await.unwrap();
    let text = scrubbed.to_string();
    assert!(!text.contains("synthetic source") && !text.contains("已更正的測試句子"));
    assert_eq!(scrubbed["understandingSources"][0]["state"],"removed");
    assert_eq!(scrubbed["understandingRevisions"][0]["body"],"本人自寫的合成理解");
    submit(&owner, Request::DeleteUnderstanding{id:u.result_id.unwrap(),expected:u.revision.unwrap()},NEXT).await;
    assert!(!portability::bundle(&owner,NEXT).await.unwrap().to_string().contains("本人自寫的合成理解"));
    // Deletion cannot revoke a file previously exported by its owner.
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(file).unwrap()).unwrap(),bundle);
}

#[cfg(feature="android-v15-full")]
#[path="full_local_tests.rs"]
mod full_local_tests;
