use super::*;

async fn run(api: &Api, cmd: Value) -> Result<Value, MigrationError> {
    serde_json::from_value::<full_ipc::Command>(cmd)
        .unwrap()
        .run(api)
        .await
}
async fn action(api: &Api, r: Value) -> Result<Value, MigrationError> {
    run(api, json!({"op":"comparison","request":r})).await
}
async fn pins(api: &Api) -> Vec<Value> {
    let mut result = Vec::new();
    for body in ["合成甲，會議時我說了想法。", "合成乙，電話中我選擇先聽。"]
    {
        let m = save(api, json!({"kind":"moment_create","content":body})).await;
        result.push(json!({"id":m["result_id"],"revision":m["revision"]}));
    }
    result
}
async fn preview(api: &Api, pins: &[Value]) -> Value {
    let p = action(
        api,
        json!({"action":"preview","pins":pins,"independent":true}),
    )
    .await
    .unwrap();
    assert!(!p["body"].as_str().unwrap().contains("a-moment-"));
    assert!(p["body"].as_str().unwrap().contains("電話"));
    p["token"].clone()
}
async fn send(api: &Api, token: &Value) -> Result<Value, MigrationError> {
    run(
        api,
        json!({"op":"comparison_send","confirmed":true,"token":token}),
    )
    .await
}
async fn accept(api: &Api, token: &Value) -> Result<Value, MigrationError> {
    action(
        api,
        json!({"action":"accept","token":token,"body":"當時我的選擇可能不同。","confirmed":true}),
    )
    .await
}

#[tokio::test]
async fn comparison_eligibility_one_shot_and_rejection() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    for (pins, independent) in [
        (vec![&m[0]], true),
        (vec![&m[0], &m[0]], true),
        (m.iter().collect(), false),
    ] {
        assert!(action(
            &api,
            json!({"action":"preview","pins":pins,"independent":independent})
        )
        .await
        .is_err());
    }
    assert!(serde_json::from_value::<full_ipc::Command>(json!({"op":"comparison","request":{"action":"preview","pins":m,"independent":true,"raw":"forged"}})).is_err());
    let token = preview(&api, &m).await;
    assert!(run(
        &api,
        json!({"op":"comparison_send","confirmed":false,"token":token})
    )
    .await
    .is_err());
    action(&api, json!({"action":"cancel","token":token}))
        .await
        .unwrap();
    assert!(send(&api, &token).await.is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        json!([])
    );
    let token = preview(&api, &m).await;
    let answer = send(&api, &token).await.unwrap();
    assert_eq!(answer["citations"][1]["role"], "counter");
    assert!(send(&api, &token).await.is_err());
    action(
        &api,
        json!({"action":"reject","token":token,"confirmed":true}),
    )
    .await
    .unwrap();
    assert!(accept(&api, &token).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAttempts"][0]["outcome"], "rejected");
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert!(!doc.to_string().contains("兩次的情境可能"));
}
#[tokio::test]
async fn comparison_accept_edit_reopen_invalidate_remove() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let token = preview(&api, &m).await;
    send(&api, &token).await.unwrap();
    accept(&api, &token).await.unwrap();
    assert!(accept(&api, &token).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["comparisonInputs"], 2);
    assert_eq!(doc["manifest"]["counts"].as_object().unwrap().len(), 40);
    assert_eq!(doc["comparisonAttempts"][0]["outcome"], "accepted");
    assert!(doc["comparisonArchives"][0]["wire"]
        .as_str()
        .unwrap()
        .contains("合成甲"));
    let first = &doc["hypotheses"][0];
    let edit = json!({"action":"edit","id":first["id"],"head":first["head"],"body":"另一個我接受的解釋","confirmed":true});
    action(&api, edit.clone()).await.unwrap();
    assert!(action(&api, edit).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert_eq!(
        api.snapshot(None).await.unwrap()["manifest"]["counts"]["hypothesisTexts"],
        2
    );
    save(&api,json!({"kind":"moment_correct","id":m[0]["id"],"expected":m[0]["revision"],"content":"已更正的片刻。"})).await;
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["hypotheses"][0]["state"], "invalidated");
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert_eq!(doc["hypothesisTexts"][0]["body"], "另一個我接受的解釋");
    assert!(!doc.to_string().contains("當時我的選擇可能不同"));
    assert!(!doc.to_string().contains("兩次的情境可能"));
    let h = &doc["hypotheses"][0];
    action(
        &api,
        json!({"action":"remove","id":h["id"],"head":h["head"],"confirmed":true}),
    )
    .await
    .unwrap();
    let doc = api.snapshot(None).await.unwrap();
    assert!(!doc.to_string().contains("另一個我接受的解釋"));
    assert_eq!(doc["hypotheses"], json!([]));
    assert_eq!(doc["comparisonInputs"], json!([]));
    assert_eq!(doc["comparisonAttempts"][0]["outcome"], "removed");
    assert_eq!(doc["manifest"]["counts"]["sources"], 2);
}

#[tokio::test]
async fn comparison_source_changes_block_send_and_accept() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let mut m = pins(&api).await;
    let token = preview(&api, &m).await;
    let updated=save(&api,json!({"kind":"moment_correct","id":m[0]["id"],"expected":m[0]["revision"],"content":"另外一次會議。"})).await;
    assert!(send(&api, &token).await.is_err());
    m[0]["revision"] = updated["revision"].clone();
    let token = preview(&api, &m).await;
    send(&api, &token).await.unwrap();
    save(
        &api,
        json!({"kind":"moment_delete","id":m[1]["id"],"expected":m[1]["revision"]}),
    )
    .await;
    assert!(accept(&api, &token).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert!(doc["hypotheses"].as_array().unwrap().is_empty());
    assert!(!doc.to_string().contains("合成乙"));
}

#[tokio::test]
async fn comparison_disconnect_unknown_reopen_no_replay() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let token = preview(&api, &m).await;
    compare::disconnect_and_late_reply(&api, token.as_str().unwrap())
        .await
        .unwrap();
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert!(send(&api, &token).await.is_err());
    assert!(accept(&api, &token).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAttempts"][0]["outcome"], "uncertain");
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert_eq!(doc["comparisonInputs"], json!([]));
}

#[tokio::test]
async fn comparison_purge_one_revision_delete_source_and_keep_last_text() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let token = preview(&api, &m).await;
    let raw = send(&api, &token).await.unwrap();
    action(
        &api,
        json!({"action":"accept","body":raw["hypothesis"],"token":token,"confirmed":true}),
    )
    .await
    .unwrap();
    let first = &api.snapshot(None).await.unwrap()["hypotheses"][0];
    action(&api,json!({"action":"edit","body":"另一個說法","id":first["id"],"head":first["head"],"confirmed":true})).await.unwrap();
    let h = &api.snapshot(None).await.unwrap()["hypotheses"][0];
    let purge = json!({"action":"purge","id":h["id"],"head":h["head"],"revision":first["head"],"confirmed":true});
    action(&api, purge.clone()).await.unwrap();
    assert!(action(&api, purge).await.is_err());
    for pin in m {
        save(
            &api,
            json!({"kind":"moment_delete","id":pin["id"],"expected":pin["revision"]}),
        )
        .await;
    }
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["hypotheses"][0]["state"], "invalidated");
    assert_eq!(doc["hypothesisTexts"][0]["body"], "另一個說法");
    for marker in ["合成甲", "合成乙", "兩次的情境可能"] {
        assert!(!doc.to_string().contains(marker))
    }
}

#[tokio::test]
async fn comparison_orphan_expires_without_rejection_or_replay() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let token = preview(&api, &pins(&api).await).await;
    send(&api, &token).await.unwrap();
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAttempts"][0]["outcome"], "candidate");
    assert!(!doc.to_string().contains("兩次的情境可能"));
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    api.ready().await.unwrap();
    assert!(accept(&api, &token).await.is_err());
    assert!(send(&api, &token).await.is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"][0]["outcome"],
        "expired"
    );
}

#[tokio::test]
async fn comparison_batch_rollback_audit_and_restart() {
    let (_t, profile, owner) = fixture().await;
    drop(owner);
    let mut c = open(&profile.root.join(DB), false).await.unwrap();
    raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
        .execute(&mut *c)
        .await
        .unwrap();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    for i in 0..34 {
        let at = if i == 33 {
            now - 2592000 + 600
        } else {
            now - 2592000
        };
        sqlx::query("INSERT INTO p4_attempt(id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,evaluator,safety,output_version,prepared,consumed,outcome,expiry) VALUES(?,?,?,?, 'tension_review','gemini','gemini-3.1-flash-lite','zh-TW',1,1,1,1,1,1,?,?,'uncertain',?)")
        .bind(random_id("").unwrap()).bind(random_id("").unwrap()).bind(random_id("").unwrap()).bind(sha256_hex(b"fixture")).bind(at).bind(at).bind(at+2592000).execute(&mut *c).await.unwrap();
    }
    raw_sql("DELETE FROM v5_compatibility_write_guard; COMMIT")
        .execute(&mut *c)
        .await
        .unwrap();
    c.close().await.unwrap();
    let o = admit(&profile, Recovery::Preserve).await.unwrap();
    assert_eq!(
        compare::sweep(&o, true, transactions::Fault::BeforeCommit)
            .await
            .unwrap_err()
            .code,
        "core_cleanup_pending"
    );
    let mut c = o.read_connection().await.unwrap();
    assert_eq!(
        count(&mut c, "SELECT count(*) FROM p4_attempt")
            .await
            .unwrap(),
        34
    );
    assert_eq!(
        count(
            &mut c,
            "SELECT count(*) FROM p4_attempt WHERE retries=1 AND cleanup_error='verify'"
        )
        .await
        .unwrap(),
        32
    );
    assert_eq!(
        count(
            &mut c,
            "SELECT count(*) FROM a_operation_receipts WHERE state='not_applied'"
        )
        .await
        .unwrap(),
        1
    );
    drop(c);
    drop(o);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    api.ready().await.unwrap();
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAttempts"].as_array().unwrap().len(), 1);
    assert_eq!(doc["comparisonAttempts"][0]["expiry"], now + 600);
}
#[tokio::test]
async fn comparison_rejects_spliced_citations_events_and_archive() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let token = preview(&api, &pins(&api).await).await;
    send(&api, &token).await.unwrap();
    accept(&api, &token).await.unwrap();
    drop(api);
    let mut c = open(&profile.root.join(DB), false).await.unwrap();
    for change in [
        "DELETE FROM p4_input WHERE ordinal=2",
        "DELETE FROM p4_event",
        "DELETE FROM p4_archive",
        "DELETE FROM p4_text",
    ] {
        compare::verify(&mut c).await.unwrap();
        raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
            .execute(&mut *c)
            .await
            .unwrap();
        let applied = raw_sql(change).execute(&mut *c).await;
        if change == "DELETE FROM p4_text" {
            assert_eq!(
                applied.unwrap_err().as_database_error().unwrap().message(),
                "p4_current_text"
            );
            raw_sql("ROLLBACK").execute(&mut *c).await.unwrap();
            continue;
        }
        applied.unwrap();
        raw_sql("DELETE FROM v5_compatibility_write_guard")
            .execute(&mut *c)
            .await
            .unwrap();
        assert!(compare::verify(&mut c).await.is_err());
        raw_sql("ROLLBACK").execute(&mut *c).await.unwrap();
    }
}

#[tokio::test]
async fn comparison_perspective_is_not_an_event_and_does_not_fetch_parents() {
    let (_t, profile, o) = fixture().await;
    let api = Api::new(o);
    let m = pins(&api).await;
    let u=save(&api,json!({"kind":"u_create","body":"我重視當下是否自在","sources":[{"action":"add","source":m[0]["id"],"revision":m[0]["revision"],"role":"start"}]})).await;
    let view = json!({"id":u["result_id"],"revision":u["revision"]});
    assert!(action(
        &api,
        json!({"action":"preview","pins":[view,m[1]],"independent":true})
    )
    .await
    .is_err());
    assert!(action(&api, json!({"action":"perspective","pins":[m[0]]}))
        .await
        .is_err());
    assert!(
        action(&api, json!({"action":"perspective","pins":[view,view]}))
            .await
            .is_err()
    );
    for items in [
        vec![view.clone()],
        vec![view.clone(), m[1].clone()],
        m.clone(),
    ] {
        let p = action(&api, json!({"action":"perspective","pins":items}))
            .await
            .unwrap();
        assert_eq!(p["purpose"], "perspective_question");
        let wire = p["body"].as_str().unwrap();
        assert_eq!(wire.contains("當下是否自在"), items.contains(&view));
        assert_eq!(wire.contains("合成乙"), items.contains(&m[1]));
        assert_eq!(wire.contains("合成甲"), items.contains(&m[0]));
        assert!(!wire.contains(view["id"].as_str().unwrap()));
        assert_eq!(send(&api, &p["token"]).await.unwrap()["result"], "question");
        assert!(accept(&api, &p["token"]).await.is_err());
        action(&api, json!({"action":"cancel","token":p["token"]}))
            .await
            .unwrap();
    }
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["hypotheses"], json!([]));
    assert_eq!(doc["comparisonInputs"], json!([]));
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert!(!doc.to_string().contains("當時在意的哪一部分"));
    let p = action(&api, json!({"action":"perspective","pins":[view]}))
        .await
        .unwrap();
    save(&api,json!({"kind":"moment_correct","id":m[0]["id"],"expected":m[0]["revision"],"content":"更正後的內容"})).await;
    assert!(send(&api, &p["token"]).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert!(
        action(&api, json!({"action":"perspective","pins":[view,m[1]]}))
            .await
            .is_err()
    );
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}
