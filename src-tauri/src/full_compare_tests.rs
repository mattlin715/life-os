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
    assert!(action(&api, clear_audit(&doc["comparisonAttempts"][0]))
        .await
        .is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        doc["comparisonAttempts"]
    );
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

async fn saved_answer(api: &Api, pin: &Value) -> Value {
    run(api, json!({"op":"answers","target":pin}))
        .await
        .unwrap()[0]
        .clone()
}
fn change_answer(row: &Value, edit: Value) -> Value {
    json!({"kind":"local","change":{"kind":"review_answer","id":row["id"],"proof":row["impact"]["proof"],"edit":edit}})
}

#[tokio::test]
async fn comparison_timeline_consent_relevance_and_answer_invalidation() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let mut items = vec![];
    for (i, body) in [
        "散步時我想先準備",
        "出發前我想到散步的話題",
        "合成音樂會我改成傾聽",
    ]
    .iter()
    .enumerate()
    {
        let m = submit(
            &api.owner,
            Request::Moment {
                content: body.to_string(),
            },
            &format!("2026-11-0{}T10:00:00.000Z", i + 1),
        )
        .await;
        let id = m.result_id.unwrap();
        let rev = m.revision.unwrap();
        if i < 2 {
            reflection::examples::exercise(&api.owner, id.clone(), rev.clone()).await
        }
        items.push(json!({"id":id,"revision":rev}));
    }
    let first = saved_answer(&api, &items[0]).await;
    let second = saved_answer(&api, &items[1]).await;
    save(
        &api,
        change_answer(
            &second,
            json!({"action":"correct","body":"我想先把想法寫下來"}),
        ),
    )
    .await;
    let later = saved_answer(&api, &items[1]).await;
    let answer_pin = |v: &Value| json!({"id":v["record"],"revision":v["id"]});
    items.extend([answer_pin(&first), answer_pin(&later)]);
    let req = json!({"action":"recurrence","pins":items,"independent":true,
        "window":{"from":"2026-11-01","through":"2026-11-03","offset_minutes":480,"relevant":true}});
    for (path, value) in [
        ("/independent", json!(false)),
        ("/window/relevant", json!(false)),
        ("/window/from", json!("2026-11-02")),
        ("/window/through", json!("2026-02-31")),
        ("/window/offset_minutes", json!(841)),
        ("/pins/4", answer_pin(&second)),
        ("/pins/4", answer_pin(&first)),
        ("/pins/0", items[2].clone()),
        ("/pins", json!(&items[..4])),
        ("/pins", json!(&items[1..])),
    ] {
        let mut bad = req.clone();
        *bad.pointer_mut(path).unwrap() = value;
        assert!(action(&api, bad).await.is_err(), "{path}");
    }
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        json!([])
    );
    let old_edit = change_answer(&first, json!({"action":"delete"}));
    for mode in ["recurrence", "change"] {
        let mut cmd = req.clone();
        cmd["action"] = json!(mode);
        let p = action(&api, cmd).await.unwrap();
        let body = p["body"].as_str().unwrap();
        assert!(
            !body.contains("你最在意哪一段") && !body.contains("v5sr_") && !body.contains("cr_")
        );
        assert!(body.contains("我想先把想法寫下來"));
        let response = send(&api, &p["token"]).await.unwrap();
        assert_eq!(response["result"], mode);
        assert_eq!(response["citations"].as_array().unwrap().len(), 5);
        assert_eq!(response["citations"][2]["role"], "counter");
        accept(&api, &p["token"]).await.unwrap();
    }
    assert!(api.begin(input(old_edit)).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonArchives"].as_array().unwrap().len(), 2);
    assert_eq!(doc["comparisonInputs"].as_array().unwrap().len(), 10);
    let pending = action(&api, req.clone()).await.unwrap();
    let fresh = saved_answer(&api, &items[0]).await;
    assert_eq!(fresh["impact"]["comparisons"], 2);
    save(
        &api,
        change_answer(
            &fresh,
            json!({"action":"correct","body":"修訂後的本人回答"}),
        ),
    )
    .await;
    assert!(send(&api, &pending["token"]).await.is_err());
    assert!(action(&api, req.clone()).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert!(doc["hypotheses"]
        .as_array()
        .unwrap()
        .iter()
        .all(|h| h["state"] == "invalidated"));
    assert_eq!(doc["hypothesisTexts"].as_array().unwrap().len(), 2);
    let mut next = req;
    let refreshed = saved_answer(&api, &items[0]).await;
    next["pins"][3] = answer_pin(&refreshed);
    let token = action(&api, next).await.unwrap()["token"].clone();
    send(&api, &token).await.unwrap();
    accept(&api, &token).await.unwrap();
    let row = saved_answer(&api, &items[1]).await;
    assert_eq!(row["impact"]["comparisons"], 1);
    save(&api, change_answer(&row, json!({"action":"delete"}))).await;
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert!(!doc.to_string().contains("我想先把想法寫下來"));
    assert_eq!(doc["hypothesisTexts"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn comparison_draft_select_undo_exact_create_revise_and_remove() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let sources=m.iter().enumerate().map(|(i,m)|json!({"action":"add","source":m["id"],"revision":m["revision"],"role":if i==0{"start"}else{"later"}})).collect::<Vec<_>>();
    let draft = json!({"action":"draft","pins":m});
    let create = json!({"kind":"u_create","title":"新的合成理解","body":"我自己改過的文字","sources":sources});
    let save_draft =
        |t: &Value, v: &Value| json!({"action":"save_draft","token":t,"value":v,"confirmed":true});
    let select = |t: &Value| json!({"action":"select_draft","token":t,"confirmed":true});
    assert!(action(&api, json!({"action":"draft","pins":[m[0]]}))
        .await
        .is_err());
    assert!(
        action(&api, json!({"action":"draft","pins":m,"target":m[0]}))
            .await
            .is_err()
    );
    for phase in 0..5 {
        let p = action(&api, draft.clone()).await.unwrap();
        let t = &p["token"];
        let reply = send(&api, t).await.unwrap();
        assert_eq!(reply["result"], "draft");
        assert!(accept(&api, t).await.is_err());
        if phase == 0 {
            assert!(action(&api, save_draft(t, &create)).await.is_err());
            continue;
        }
        action(&api, select(t)).await.unwrap();
        assert!(action(&api, select(t)).await.is_err());
        match phase {
            1 => {
                action(&api, json!({"action":"cancel","token":t}))
                    .await
                    .unwrap();
            }
            2 => {
                let mut changed = create.clone();
                changed["sources"] = json!([sources[0]]);
                assert!(action(&api, save_draft(t, &changed)).await.is_err());
            }
            3 => {
                let mut changed = create.clone();
                changed["sources"] = json!([sources[1], sources[0]]);
                assert!(action(&api, save_draft(t, &changed)).await.is_err());
            }
            _ => {
                assert!(action(&api, save_draft(&json!("other-session"), &create))
                    .await
                    .is_err());
                action(&api, save_draft(t, &create)).await.unwrap();
            }
        }
        assert!(action(&api, save_draft(t, &create)).await.is_err());
    }
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAdoptions"].as_array().unwrap().len(), 1);
    assert_eq!(doc["comparisonInputs"].as_array().unwrap().len(), 2);
    assert_eq!(doc["understandingRevisions"][0]["author"], "assisted");
    assert_eq!(doc["hypotheses"], json!([]));
    assert_eq!(doc["assistance"], json!([]));
    assert!(!doc.to_string().contains("再想想自己在意的事"));
    let prior = &doc["understandings"][0];
    let view = json!({"id":prior["id"],"revision":prior["current_revision_id"]});
    assert!(action(&api, json!({"action":"draft","pins":[m[0],view]}))
        .await
        .is_err());
    let mut user = create.clone();
    user["body"] = json!("我想先好好準備");
    let u = save(&api, user).await;
    let view = json!({"id":u["result_id"],"revision":u["revision"]});
    let p = action(
        &api,
        json!({"action":"draft","pins":[m[0],view],"target":view}),
    )
    .await
    .unwrap();
    let t = &p["token"];
    assert!(!p["body"].as_str().unwrap().contains("電話"));
    let reply = send(&api, t).await.unwrap();
    action(&api, select(t)).await.unwrap();
    let revise = json!({"kind":"u_revise","title":null,"body":reply["text"],"id":view["id"],"expected":view["revision"],"sources":[{"action":"keep","ordinal":1},{"action":"keep","ordinal":2}]});
    let result = action(&api, save_draft(t, &revise)).await.unwrap();
    assert_eq!(result["result_id"], view["id"]);
    drop(api);
    {
        let mut c = open(&profile.root.join(DB), false).await.unwrap();
        // Direct UPDATE is forbidden even under a write guard. Exercise
        // independent load-time checks with synthetic replacement rows.
        for change in [
            "INSERT OR REPLACE INTO p4_input SELECT attempt,ordinal,kind,target,revision,lower(hex(zeroblob(32))),author,supports,counters FROM p4_input WHERE kind='view'",
            "INSERT OR REPLACE INTO p4_input SELECT attempt,ordinal,kind,target,revision,lower(hex(zeroblob(32))),author,supports,counters FROM p4_input WHERE kind='moment'",
            "INSERT OR REPLACE INTO p4_input SELECT attempt,ordinal,kind,'u_00000000000000000000000000000000',revision,digest,author,supports,counters FROM p4_input WHERE kind='view'",
            "DELETE FROM p4_input WHERE kind='view'",
            "DELETE FROM p4_adoption",
        ] {
            compare::verify(&mut c).await.unwrap();
            raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
                .execute(&mut *c)
                .await
                .unwrap();
            raw_sql(change).execute(&mut *c).await.unwrap();
            raw_sql("DELETE FROM v5_compatibility_write_guard")
                .execute(&mut *c)
                .await
                .unwrap();
            assert!(compare::verify(&mut c).await.is_err(), "{change}");
            raw_sql("ROLLBACK").execute(&mut *c).await.unwrap();
        }
    }
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAdoptions"].as_array().unwrap().len(), 2);
    assert_eq!(doc["comparisonArchives"], json!([]));
    assert!(doc["understandingRevisions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == result["revision"] && r["author"] == "adopted_ai"));
    save(
        &api,
        json!({"kind":"moment_delete","id":m[0]["id"],"expected":m[0]["revision"]}),
    )
    .await;
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAdoptions"].as_array().unwrap().len(), 2);
    for u in doc["understandings"].as_array().unwrap() {
        save(
            &api,
            json!({"kind":"u_delete","id":u["id"],"expected":u["current_revision_id"]}),
        )
        .await;
    }
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAdoptions"], json!([]));
    assert_eq!(doc["comparisonInputs"], json!([]));
    assert_eq!(
        doc["comparisonAttempts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["outcome"] == "removed")
            .count(),
        2
    );
}

fn service_envelope() -> Value {
    json!({"modelVersion":"gemini-3.1-flash-lite","candidates":[{
        "finishReason":"STOP","content":{"role":"model","parts":[{"text":r#"{"result":"none"}"#}]}
    }]})
}
fn lease() -> Result<String, MigrationError> {
    Ok("offline-lease".into())
}

#[tokio::test]
async fn comparison_transport_known_failure_and_interruption_are_distinct() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    for (code, status) in [
        ("core_quota", "failed"),
        ("core_access_refused", "failed"),
        ("core_service_unavailable", "failed"),
        ("core_invalid_reflection", "invalid"),
        ("core_transmission_unknown", "uncertain"),
    ] {
        let p = action(
            &api,
            json!({"action":"preview","pins":m,"independent":true}),
        )
        .await
        .unwrap();
        let token = p["token"].as_str().unwrap();
        let calls = std::cell::Cell::new(0);
        let result = api
            .comparison
            .exchange(&api.owner, token, "offline-lease", lease, |body| {
                calls.set(calls.get() + 1);
                assert_eq!(body.as_bytes(), p["body"].as_str().unwrap().as_bytes());
                async { Err(fail(code)) }
            })
            .await;
        assert!(result.is_err());
        assert_eq!(calls.get(), 1);
        assert!(send(&api, &p["token"]).await.is_err());
        let doc = api.snapshot(None).await.unwrap();
        let row = doc["comparisonAttempts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["packet"] == token)
            .unwrap();
        assert_eq!(row["outcome"], status, "{code}");
        assert!(doc["comparisonArchives"].as_array().unwrap().is_empty());
        assert!(doc["comparisonInputs"].as_array().unwrap().is_empty());
    }
}

#[tokio::test]
async fn comparison_transport_rejects_wrong_role_and_late_source_change() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let t = preview(&api, &m).await;
    let mut v = service_envelope();
    v["candidates"][0]["content"]["role"] = json!("user");
    assert!(api
        .comparison
        .exchange(
            &api.owner,
            t.as_str().unwrap(),
            "offline-lease",
            lease,
            |_| async { Ok(v.to_string().into_bytes()) }
        )
        .await
        .is_err());
    let t = preview(&api, &m).await;
    let result=api.comparison.exchange(&api.owner,t.as_str().unwrap(),"offline-lease",lease,|_|async{
        save(&api,json!({"kind":"moment_correct","id":m[0]["id"],"expected":m[0]["revision"],"content":"已改變的本人片刻"})).await;
        Ok(service_envelope().to_string().into_bytes())
    }).await;
    assert!(result.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(
        doc["comparisonAttempts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["packet"] == t)
            .unwrap()["outcome"],
        "stale"
    );
    assert_eq!(doc["comparisonArchives"], json!([]));
}

#[test]
fn comparison_transport_status_allowlist() {
    for code in [200, 204, 301, 302, 307, 308, 400, 401, 403, 413, 429, 500, 503] {
        let result = reflection::check_service_status(code);
        if code == 200 {
            result.unwrap();
            continue;
        }
        assert_eq!(
            result.unwrap_err().code,
            match code {
                401 | 403 => "core_access_refused",
                400 => "core_provider_request",
                413 => "core_provider_capacity",
                429 => "core_quota",
                _ => "core_service_unavailable",
            }
        );
    }
}

#[tokio::test]
async fn comparison_transport_revocation_and_supersession() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let t = preview(&api, &m).await;
    let token = t.as_str().unwrap();
    assert!(api
        .comparison
        .exchange(&api.owner, token, "different", lease, |_| async {
            panic!("revoked")
        })
        .await
        .is_err());
    assert!(send(&api, &t).await.is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        json!([])
    );

    let t = preview(&api, &m).await;
    let token = t.as_str().unwrap();
    assert!(api
        .comparison
        .exchange(
            &api.owner,
            token,
            "offline-lease",
            || Ok("background".into()),
            |_| async { panic!("background") }
        )
        .await
        .is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"][0]["outcome"],
        "cancelled"
    );
    let t = preview(&api, &m).await;
    let changed = std::cell::Cell::new(false);
    let reply = api
        .comparison
        .exchange(
            &api.owner,
            t.as_str().unwrap(),
            "offline-lease",
            || {
                if changed.get() {
                    Ok("background".into())
                } else {
                    lease()
                }
            },
            |_| async {
                changed.set(true);
                Ok(service_envelope().to_string().into_bytes())
            },
        )
        .await;
    assert_eq!(reply.unwrap_err().code, "core_comparison_changed");
    let doc = api.snapshot(None).await.unwrap();
    assert!(doc["comparisonAttempts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["packet"] == t && a["outcome"] == "stale"));

    let t = preview(&api, &m).await;
    let mut next = Value::Null;
    let result = api
        .comparison
        .exchange(
            &api.owner,
            t.as_str().unwrap(),
            "offline-lease",
            lease,
            |_| async {
                action(&api, json!({"action":"cancel","token":t}))
                    .await
                    .unwrap();
                next = preview(&api, &m).await;
                Ok(service_envelope().to_string().into_bytes())
            },
        )
        .await;
    assert!(result.is_err());
    assert!(send(&api, &t).await.is_err());
    assert!(accept(&api, &t).await.is_err());
    send(&api, &next).await.unwrap();
    assert_ne!(next, t);
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonArchives"],
        json!([])
    );
}

#[tokio::test]
async fn comparison_transport_preference_change_before_dispatch() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let t = preview(&api, &m).await;
    save(&api, prefs(0)).await;
    let result = api
        .comparison
        .exchange(
            &api.owner,
            t.as_str().unwrap(),
            "offline-lease",
            lease,
            |_| async { panic!("settings changed") },
        )
        .await;
    assert!(result.is_err());
    assert!(send(&api, &t).await.is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        json!([])
    );
}

#[tokio::test]
async fn comparison_review_no_candidate_or_adoption_after_prohibited_output() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    for (purpose, reply) in [
        (
            "perspective",
            json!({"result":"question","question":"你想知道「あなたはうつ病です」嗎？"}),
        ),
        ("draft", json!({"result":"draft","text":"我患有憂鬱症。"})),
    ] {
        let p = action(&api, json!({"action":purpose,"pins":m}))
            .await
            .unwrap();
        let token = p["token"].as_str().unwrap();
        let mut v = service_envelope();
        v["candidates"][0]["content"]["parts"][0]["text"] = json!(reply.to_string());
        let result = api
            .comparison
            .exchange(&api.owner, token, "offline-lease", lease, |_| async {
                Ok(v.to_string().into_bytes())
            })
            .await;
        assert_eq!(result.unwrap_err().code, "core_comparison_reply_invalid");
        assert!(action(
            &api,
            json!({"action":"select_draft","token":token,"confirmed":true})
        )
        .await
        .is_err());
        assert!(accept(&api, &p["token"]).await.is_err());
        assert!(send(&api, &p["token"]).await.is_err());
    }
    let doc = api.snapshot(None).await.unwrap();
    let attempts = doc["comparisonAttempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert!(attempts.iter().all(|a| a["outcome"] == "invalid"));
    for name in [
        "comparisonArchives",
        "comparisonInputs",
        "comparisonAdoptions",
        "hypotheses",
    ] {
        assert_eq!(doc[name], json!([]), "{name}");
    }
    for marker in ["あなたはうつ病です", "我患有憂鬱症"] {
        assert!(!doc.to_string().contains(marker));
    }
}

#[tokio::test]
async fn comparison_review_user_edits_are_not_generated_claims() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let t = preview(&api, &m).await;
    send(&api, &t).await.unwrap();
    let written = "我想記得，朋友說的是 You should leave，不是我的想法。";
    action(
        &api,
        json!({"action":"accept","body":written,"token":t,"confirmed":true}),
    )
    .await
    .unwrap();
    let doc = api.snapshot(None).await.unwrap();
    assert!(doc["hypothesisTexts"].to_string().contains(written));
    assert!(doc["hypothesisRevisions"]
        .to_string()
        .contains("user_edited"));
}

fn clear_audit(a: &Value) -> Value {
    json!({"action":"clear_audit","id":a["id"],"outcome":a["outcome"],"expiry":a["expiry"],"confirmed":true})
}

#[tokio::test]
async fn comparison_cleanup_exact_terminal_only() {
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let token = preview(&api, &m).await;
    send(&api, &token).await.unwrap();
    let doc = api.snapshot(None).await.unwrap();
    let candidate = clear_audit(&doc["comparisonAttempts"][0]);
    assert!(action(&api, candidate.clone()).await.is_err());
    action(
        &api,
        json!({"action":"reject","token":token,"confirmed":true}),
    )
    .await
    .unwrap();
    let rejected = api.snapshot(None).await.unwrap();
    let row = &rejected["comparisonAttempts"][0];
    let clear = clear_audit(row);
    assert!(action(&api, candidate).await.is_err());
    for (field, bad) in [
        ("confirmed", json!(false)),
        ("outcome", json!("expired")),
        ("id", json!("missing")),
        ("expiry", json!(row["expiry"].as_i64().unwrap() + 1)),
    ] {
        let mut wrong = clear.clone();
        wrong[field] = bad;
        assert!(action(&api, wrong).await.is_err());
    }
    let another = preview(&api, &m).await;
    send(&api, &another).await.unwrap();
    accept(&api, &another).await.unwrap();
    let before = api.snapshot(None).await.unwrap();
    let accepted = before["comparisonAttempts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["outcome"] == "accepted")
        .unwrap();
    let mut forbidden = clear.clone();
    forbidden["id"] = accepted["id"].clone();
    assert!(action(&api, forbidden).await.is_err());
    let (a, b) = tokio::join!(action(&api, clear.clone()), action(&api, clear.clone()));
    assert_ne!(a.is_ok(), b.is_ok());
    assert!(api
        .snapshot(Some((
            before["exportedAt"].as_str().unwrap(),
            before["manifest"]["bundleDigest"].as_str().unwrap()
        )))
        .await
        .is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert!(action(&api, clear).await.is_err());
    let after = api.snapshot(None).await.unwrap();
    assert_eq!(after["comparisonAttempts"], json!([accepted]));
    for key in [
        "sources",
        "sourceRevisions",
        "hypotheses",
        "comparisonInputs",
        "comparisonArchives",
        "hypothesisTexts",
    ] {
        assert_eq!(before[key], after[key]);
    }
}
#[tokio::test]
async fn comparison_cleanup_pending_rollback_and_ack_loss() {
    use transactions::{Fault, Request};
    let (_t, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let token = preview(&api, &pins(&api).await).await;
    send(&api, &token).await.unwrap();
    action(
        &api,
        json!({"action":"reject","token":token,"confirmed":true}),
    )
    .await
    .unwrap();
    let before = api.snapshot(None).await.unwrap();
    let row = &before["comparisonAttempts"][0];
    let change = || {
        Request::Compare(Box::new(compare::Write::ClearAudit(
            row["id"].as_str().unwrap().into(),
            "rejected".into(),
            row["expiry"].as_i64().unwrap(),
        )))
    };
    let h = api.owner.begin(&change()).await.unwrap();
    assert_eq!(
        api.owner
            .submit(&h, change(), &api::clock().unwrap(), Fault::AfterP)
            .await
            .err()
            .unwrap()
            .code,
        "a_injected_after_p_unknown"
    );
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let op = api
        .owner
        .operations()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.view.state == "unknown" && r.kind == "p4_cleanup")
        .unwrap()
        .view
        .op_id;
    assert!(action(&api, clear_audit(row)).await.is_err());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        before["comparisonAttempts"]
    );
    assert_eq!(api.resolve(&op).await.unwrap()["state"], "not_applied");
    for (fault, code) in [
        (Fault::BeforeCommit, "a_injected_before_commit"),
        (Fault::AfterCommitAck, "a_ack_lost_unknown"),
    ] {
        let h = api.owner.begin(&change()).await.unwrap();
        let err = api
            .owner
            .submit(&h, change(), &api::clock().unwrap(), fault)
            .await
            .err()
            .unwrap();
        assert_eq!(err.code, code);
        if fault == Fault::BeforeCommit {
            assert_eq!(
                api.snapshot(None).await.unwrap()["comparisonAttempts"],
                before["comparisonAttempts"]
            );
        }
    }
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert_eq!(
        api.snapshot(None).await.unwrap()["comparisonAttempts"],
        json!([])
    );
    let ops = api.owner.operations().await.unwrap();
    assert_eq!(
        ops.iter()
            .filter(|o| o.kind == "p4_cleanup" && o.view.state == "committed_current")
            .count(),
        1
    );
    assert!(action(&api, clear_audit(row)).await.is_err());
}

#[tokio::test]
async fn u3_two_events_then_explicit_clarifications_only() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let start = |independent| json!({"action":"dialogue","pins":m,"independent":independent});
    let next = |token:&Value, note:&str, include_previous:bool| json!({"action":"clarify","token":token,"note":note,"include_previous":include_previous});
    assert!(action(&api, start(false)).await.is_err());
    let a = action(&api, start(true)).await.unwrap();
    assert_eq!(a["round"], 1);
    assert!(action(&api, next(&a["token"],"還沒同意",false)).await.is_err());
    let answer = send(&api,&a["token"]).await.unwrap();
    assert_eq!(answer["result"],"dialogue");
    assert!(send(&api,&a["token"]).await.is_err());
    assert!(accept(&api,&a["token"]).await.is_err());
    let b = action(&api,next(&a["token"],"只剩三分鐘",false)).await.unwrap();
    assert_eq!(b["round"], 2);
    let wire=b["body"].as_str().unwrap();
    assert!(wire.contains("只剩三分鐘"));
    assert!(!wire.contains(answer["question"].as_str().unwrap()));
    assert_ne!(a["digest"],b["digest"]);
    assert!(action(&api,next(&a["token"],"舊令牌",false)).await.is_err());
    send(&api,&b["token"]).await.unwrap();
    let c=action(&api,next(&b["token"],"上次換了搭檔",false)).await.unwrap();
    assert_eq!(c["round"],3);
    assert!(!c["body"].as_str().unwrap().contains("只剩三分鐘"));
    send(&api,&c["token"]).await.unwrap();
    let d=action(&api,next(&c["token"],"第四次",true)).await.unwrap();
    assert_eq!(d["round"],4);
    assert_eq!(d["notes"],json!(["上次換了搭檔","第四次"]));
    let d_wire=d["body"].as_str().unwrap();
    assert!(d_wire.contains("上次換了搭檔") && d_wire.contains("第四次"));
    assert!(!d_wire.contains("只剩三分鐘"));
    assert!(!d_wire.contains(answer["question"].as_str().unwrap()));
    send(&api,&d["token"]).await.unwrap();
    action(&api,json!({"action":"reject","token":d["token"],"confirmed":true})).await.unwrap();
    let doc=api.snapshot(None).await.unwrap();
    assert_eq!(doc["comparisonAttempts"].as_array().unwrap().len(),4);
    for value in ["只剩三分鐘","上次換了搭檔","第四次",answer["question"].as_str().unwrap()] {
        assert!(!doc.to_string().contains(value));
    }
    assert_eq!(doc["comparisonArchives"],json!([]));
    assert_eq!(doc["hypotheses"],json!([]));
}

#[tokio::test]
async fn u3_views_mixed_explicit_carry_and_drift() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let m = pins(&api).await;
    let mut views=vec![];
    for body in ["我看重表達","我也想先了解對方"] {
        let u=save(&api,json!({"kind":"u_create","body":body,"sources":[{"action":"add","source":m[0]["id"],"revision":m[0]["revision"],"role":"start"}]})).await;
        views.push(json!({"id":u["result_id"],"revision":u["revision"]}));
    }
    compare::dialogue::exercise_validation(&api.owner,serde_json::from_value(json!(views)).unwrap()).await;
    let start=|items:Value|json!({"action":"dialogue","pins":items,"independent":false});
    let next=|t:&Value,n:&str,prev:bool|json!({"action":"clarify","token":t,"note":n,"include_previous":prev});
    let read=|t:&Value|json!({"action":"read_dialogue","token":t});
    assert!(action(&api,start(json!([views[0]]))).await.is_err());
    let p=action(&api,start(json!(views))).await.unwrap();
    assert!(!p["body"].as_str().unwrap().contains("合成甲"));
    assert!(run(&api,json!({"op":"comparison_send","confirmed":false,"token":p["token"]})).await.is_err());
    assert!(api.snapshot(None).await.unwrap()["comparisonAttempts"].as_array().unwrap().is_empty());
    send(&api,&p["token"]).await.unwrap();
    assert!(action(&api,read(&p["token"])).await.is_ok());
    for (n,old) in [("第一輪沒有舊補充",true),(" ",false)]{
        assert!(action(&api,next(&p["token"],n,old)).await.is_err());
    }
    let b=action(&api,next(&p["token"],"剩三分鐘",false)).await.unwrap();
    send(&api,&b["token"]).await.unwrap();
    let c=action(&api,next(&b["token"],"例外一",true)).await.unwrap();
    assert_eq!(c["notes"],json!(["剩三分鐘","例外一"]));
    action(&api,json!({"action":"cancel","token":c["token"]})).await.unwrap();
    assert!(send(&api,&c["token"]).await.is_err());
    let mixed=start(json!([m[1],views[0]]));
    let d=action(&api,mixed.clone()).await.unwrap();
    assert!(!d["body"].as_str().unwrap().contains("合成甲"));
    let answer=send(&api,&d["token"]).await.unwrap();
    assert_eq!(answer["citations"][0]["kind"],"moment");
    assert_eq!(answer["citations"][1]["kind"],"view");
    save(&api,json!({"kind":"moment_correct","id":m[0]["id"],"expected":m[0]["revision"],"content":"另一件事。"})).await;
    assert!(action(&api,read(&d["token"])).await.is_err());
    assert!(action(&api,next(&d["token"],"不能繼續",false)).await.is_err());
    assert!(action(&api,mixed).await.is_err());
    save(&api,json!({"kind":"moment_delete","id":m[1]["id"],"expected":m[1]["revision"]})).await;
    assert!(action(&api,json!({"action":"dialogue","pins":m,"independent":true})).await.is_err());
}

#[tokio::test]
async fn u3_capacity_exact_large_sources_views_and_export() {
    let (_tmp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let mut picks=vec![];
    let mut bodies=vec![];
    for i in 0..32 {
        let sample=["合成中文。","English only. ","日本語の例。","中文 English 日 🐈\n"][i%4];
        let body=format!("{i} {}",sample.repeat(if i < 4 { 3100 } else { 900 }));
        let m=save(&api,json!({"kind":"named","title":null,"moment":{"kind":"moment_create","content":body}})).await;
        picks.push(json!({"id":m["result_id"],"revision":m["revision"]}));
        bodies.push(body);
        if i==1 {
            let p=action(&api,json!({"action":"dialogue","pins":picks,"independent":true})).await.unwrap();
            assert!(p["body"].as_str().unwrap().len()>8192);
            action(&api,json!({"action":"cancel","token":p["token"]})).await.unwrap();
        }
    }
    for i in 0..5 {
        let body=format!("{i} {}", "當時的理解 View 見方".repeat(600));
        let v=save(&api,json!({"kind":"u_create","body":body,"sources":[{"action":"add","source":picks[i]["id"],"revision":picks[i]["revision"],"role":"start"}]})).await;
        picks.push(json!({"id":v["result_id"],"revision":v["revision"]}));
        bodies.push(body);
    }
    let cmd=json!({"action":"dialogue","pins":picks,"independent":false});
    let p=action(&api,cmd.clone()).await.unwrap();
    let raw=p["body"].as_str().unwrap();
    assert!(raw.len()>400000);
    eprintln!("U3 exact wire {} bytes for {} selections",raw.len(),bodies.len());
    let wire:Value=serde_json::from_str(raw).unwrap();
    let data:Value=serde_json::from_str(wire["contents"][0]["parts"][0]["text"].as_str().unwrap().rsplit_once('\n').unwrap().1).unwrap();
    let rows=data["sources"].as_array().unwrap();
    assert_eq!(rows.len(),37);
    for (i,row) in rows.iter().enumerate(){
        assert_eq!(row["text"],bodies[i]);
        assert_eq!(row["kind"],if i<32 {"moment"}else{"view"});
    }
    assert!(api.snapshot(None).await.unwrap()["comparisonAttempts"].as_array().unwrap().is_empty());
    let result=send(&api,&p["token"]).await.unwrap();
    assert_eq!(result["citations"].as_array().unwrap().len(),37);
    let note="例外の補充".repeat(800);
    let q=action(&api,json!({"action":"clarify","token":p["token"],"note":note,"include_previous":false})).await.unwrap();
    assert!(q["body"].as_str().unwrap().contains(&note));
    assert!(send(&api,&p["token"]).await.is_err());
    drop(api);
    let api=Api::new(admit(&profile,Recovery::Preserve).await.unwrap());
    assert!(send(&api,&q["token"]).await.is_err());
    let doc=api.snapshot(None).await.unwrap();
    let exported=doc.to_string();
    assert!(!exported.contains(&note));
    assert_eq!(doc["comparisonArchives"],json!([]));
    for body in &bodies {
        assert!(exported.contains(&serde_json::to_string(body).unwrap()));
    }
    let old=action(&api,cmd.clone()).await.unwrap();
    save(&api,json!({"kind":"moment_correct","id":picks[0]["id"],"expected":picks[0]["revision"],"content":"合成更正"})).await;
    assert!(send(&api,&old["token"]).await.is_err());
    assert!(action(&api,cmd).await.is_err());
    save(&api,json!({"kind":"moment_delete","id":picks[1]["id"],"expected":picks[1]["revision"]})).await;
    assert!(!api.snapshot(None).await.unwrap().to_string().contains(&serde_json::to_string(&bodies[1]).unwrap()));
}

#[tokio::test]
async fn u5_three_moments_wire_and_clarification() {
    let (_t, _p, owner) = fixture().await;
    let api = Api::new(owner);
    let mut picks = pins(&api).await;
    let m = save(&api,json!({"kind":"named","title":null,"moment":{"kind":"moment_create","content":"合成第三件事"}})).await;
    picks.push(json!({"id":m["result_id"],"revision":m["revision"]}));
    let mut p = action(&api,json!({"action":"dialogue","pins":picks,"independent":false})).await.unwrap();
    for n in 0..=3 {
        assert_eq!(p["protocol"],5);
        let wire:Value = serde_json::from_str(p["body"].as_str().unwrap()).unwrap();
        let cfg = &wire["generationConfig"];
        assert!(cfg.get("maxOutputTokens").is_none());
        let branches = &cfg["responseJsonSchema"]["anyOf"];
        assert_eq!(branches[1]["properties"]["result"]["enum"],json!(["insufficient"]));
        let schema = &branches[0];
        let props = &schema["properties"];
        assert_eq!(schema["required"].as_array().unwrap().len(),props.as_object().unwrap().len());
        for bound in ["minItems","maxItems"] {
            assert_eq!(props["citations"][bound],3);
        }
        assert!(props.get("note_quotes").is_none());
        // Exercise the actual reply decoder with no model echo, shuffled source
        // citations, a half-width question mark and two distinct tentative readings.
        let first_alias = p["sources"][0]["alias"].clone();
        let answer = api.comparison.exchange(&api.owner,p["token"].as_str().unwrap(),"offline-lease",lease,|body|async move {
            let wire:Value=serde_json::from_str(&body).unwrap();
            let data:Value=serde_json::from_str(wire["contents"][0]["parts"][0]["text"].as_str().unwrap().rsplit_once('\n').unwrap().1).unwrap();
            assert_eq!(data["dialogue"]["notes"].as_array().unwrap().len(), n);
            let citations:Vec<_>=data["sources"].as_array().unwrap().iter().rev().map(|s|
                json!({"alias":s["alias"],"kind":s["kind"],"quote":s["text"]})).collect();
            let reply=json!({"result":"dialogue","observation":"原文寫了不同場合。","hypothesis":"也許與場合有關。",
                "alternative":"或許與當時的時間有關。","basis":"只依選取文字。","unknown":"仍缺當時的背景。",
                "question":"當時有什麼不同?  ","citations":citations});
            let mut envelope=service_envelope();
            envelope["candidates"][0]["content"]["parts"][0]["text"]=json!(reply.to_string());
            Ok(envelope.to_string().into_bytes())
        }).await.unwrap();
        assert_eq!(answer["citations"].as_array().unwrap().len(),3);
        assert_eq!(answer["citations"][0]["alias"],first_alias);
        assert!(answer.get("note_quotes").is_none());
        assert!(answer.get("notes").is_none());
        if n<3 {
            p=action(&api,json!({"action":"clarify","token":p["token"],"note":format!("第 {n} 次補充"),"include_previous":n>0})).await.unwrap();
        }
    }
}

#[tokio::test]
async fn u4_reply_failures_are_distinct_without_retry_or_retention() {
    let (_t,_p,owner)=fixture().await;
    let api=Api::new(owner);
    let picks=pins(&api).await;
    for (reason,body,expected) in [
        ("STOP",r#"{"result":"dialogue"}"#,"core_dialogue_format"),
        ("SAFETY","discarded-U4-body-8371","core_dialogue_blocked"),
        ("OTHER","discarded-U4-body-8371","core_dialogue_envelope"),
        ("MAX_TOKENS","discarded-U4-body-8371","core_output_capacity"),
    ] {
        let p=action(&api,json!({"action":"dialogue","pins":picks,"independent":true})).await.unwrap();
        let token=p["token"].as_str().unwrap();
        let mut v=service_envelope();
        v["candidates"][0]["finishReason"]=json!(reason);
        v["candidates"][0]["content"]["parts"][0]["text"]=json!(body);
        let err=api.comparison.exchange(&api.owner,token,"offline-lease",lease,|_|async {
            Ok(v.to_string().into_bytes())
        }).await.unwrap_err();
        assert_eq!(err.code,expected);
        assert!(send(&api,&p["token"]).await.is_err());
    }
    let doc=api.snapshot(None).await.unwrap();
    for row in doc["comparisonAttempts"].as_array().unwrap() {
        for key in ["harness","prompt","evaluator","output_version"] {
            assert_eq!(row[key],5);
        }
    }
    assert_eq!(doc["comparisonAttempts"].as_array().unwrap().len(),4);
    assert_eq!(doc["comparisonArchives"],json!([]));
    assert!(!doc.to_string().contains("discarded-U4-body-8371"));
}

#[tokio::test]
async fn u5_soft_pause_receipt_cap_and_multi_source_draft() {
    let (_tmp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let picks = pins(&api).await;
    // Run 35 sequential dialogue rounds (70 p4_consume + p4_settle commits),
    // verifying verified receipts are auto-acknowledged and never hit the 64-row cap.
    let mut p = action(&api, json!({"action":"dialogue","pins":picks,"independent":true})).await.unwrap();
    for round in 1..=35u16 {
        assert_eq!(p["round"], round);
        assert_eq!(p["protocol"], 5);
        let reply = send(&api, &p["token"]).await.unwrap();
        assert_eq!(reply["result"], "dialogue");
        if round < 35 {
            p = action(&api, json!({
                "action":"clarify",
                "token":p["token"],
                "note":format!("第 {round} 輪後補充"),
                "include_previous":false
            })).await.unwrap();
        }
    }
    let ops = api.owner.operations().await.unwrap();
    assert_eq!(
        ops.iter().filter(|o| o.kind == "p4_consume" || o.kind == "p4_settle").count(),
        0
    );
    // Verify multi-source manual view_draft works end-to-end and auto-acknowledges.
    let draft_pkt = action(&api, json!({"action":"draft","pins":picks,"target":null})).await.unwrap();
    let draft_reply = send(&api, &draft_pkt["token"]).await.unwrap();
    assert_eq!(draft_reply["result"], "draft");
    action(&api, json!({"action":"select_draft","token":draft_pkt["token"],"confirmed":true})).await.unwrap();
    let saved_draft = action(&api, json!({
        "action":"save_draft",
        "token":draft_pkt["token"],
        "confirmed":true,
        "value":{
            "kind":"u_create",
            "title":"手動採用起草",
            "body":"這是自己修改過的起草內容",
            "sources":[
                {"action":"add","source":picks[0]["id"],"revision":picks[0]["revision"],"role":"start"},
                {"action":"add","source":picks[1]["id"],"revision":picks[1]["revision"],"role":"later"}
            ]
        }
    })).await.unwrap();
    assert_eq!(saved_draft["state"], "committed_current");
    let ops_after = api.owner.operations().await.unwrap();
    assert!(!ops_after.iter().any(|o| o.view.op_id == saved_draft["op_id"].as_str().unwrap()));
    // Verify historical protocol-4 rows in p4_attempt remain valid across re-open.
    drop(api);
    let mut c = open(&profile.root.join(DB), false).await.unwrap();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
        .execute(&mut *c)
        .await
        .unwrap();
    sqlx::query("INSERT INTO p4_attempt(id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,evaluator,safety,output_version,prepared,consumed,outcome,expiry) VALUES(?,?,?,?, 'tension_review','gemini','gemini-3.1-flash-lite','zh-TW',1,4,4,4,1,4,?,?,'uncertain',?)")
        .bind(random_id("").unwrap())
        .bind(random_id("").unwrap())
        .bind(random_id("").unwrap())
        .bind(sha256_hex(b"vc27-protocol-4-fixture"))
        .bind(now)
        .bind(now)
        .bind(now + 2_592_000)
        .execute(&mut *c)
        .await
        .unwrap();
    raw_sql("DELETE FROM v5_compatibility_write_guard; COMMIT")
        .execute(&mut *c)
        .await
        .unwrap();
    c.close().await.unwrap();
    let reopened = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = reopened.snapshot(None).await.unwrap();
    let attempts = doc["comparisonAttempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 37);
    assert!(attempts.iter().any(|a| a["harness"] == 4));
    assert!(attempts.iter().any(|a| a["harness"] == 5));
}
