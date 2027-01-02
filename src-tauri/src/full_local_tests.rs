use super::*;

fn prefs(gen: i64) -> Value {
    json!({"kind":"local","change":{"kind":"set_preferences","generation":gen,"expand_references":false,"tone":5,"font":1,"locale":"ja","frequency":"month","days":365,"last_review_day":"2026-11-30"}})
}

#[tokio::test]
async fn core_real_database_identity_generation_cas_and_reopen() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let ready = api.ready().await.unwrap();
    assert_eq!(ready["schema_version"], 15004);
    #[cfg(feature = "android-v15-lab")]
    {
        assert_eq!(ready["application_id"], "com.lifeos.review.v15.lab");
        assert_eq!(ready["contract_id"], "life-os/android-v15-lab/schema-3");
        assert!(!native_identity_matches(
            "com.lifeos.review.v15.core",
            Path::new("/data/user/0/com.lifeos.review.v15.lab")
        ));
        assert!(!native_identity_matches(
            APP,
            Path::new("/data/user/0/com.lifeos.review.v15.core")
        ));
    }
    #[cfg(not(feature = "android-v15-lab"))]
    {
        assert_eq!(ready["application_id"], "com.lifeos.review.v15.core");
        assert!(!native_identity_matches(
            APP,
            Path::new("/data/user/0/com.lifeos.review.v15.a")
        ));
        assert!(!native_identity_matches(
            "com.lifeos.review.v15.a",
            Path::new("/data/user/0/com.lifeos.review.v15.core")
        ));
    }
    let handle = api.begin(input(prefs(0))).await.unwrap();
    let mut bad = prefs(0);
    bad["change"]["days"] = json!(2);
    assert!(api
        .submit(handle["handle"].as_str().unwrap(), input(bad))
        .await
        .is_err());
    let receipt = save(&api, prefs(0)).await;
    assert_eq!(receipt["state"], "committed_current");
    assert!(receipt["result_id"].is_null());
    assert!(api.begin(input(prefs(0))).await.is_err());
    let stale = api
        .submit(handle["handle"].as_str().unwrap(), input(prefs(0)))
        .await
        .unwrap_err();
    assert_eq!(stale.code, "core_stale_settings");
    let operations = api.operations().await.unwrap();
    assert!(operations
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["view"]["state"] == "not_applied" && o["kind"] == "set_preferences"));
    let mut wrong = prefs(1);
    wrong["change"]["days"] = json!(366);
    assert!(api.begin(input(wrong)).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let stored = api.local().await.unwrap();
    assert_eq!(stored["preferences"]["generation"], 1);
    assert_eq!(stored["preferences"]["expand_references"], false);
    assert_eq!(stored["preferences"]["days"], 365);
    assert_eq!(stored["preferences"]["last_review_day"], "2026-11-30");
    assert_eq!(stored["preferences"]["locale"], "ja");
}

#[tokio::test]
async fn core_named_revision_reminder_and_skip_scrub() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m=save(&api,json!({"kind":"named","title":"舊標題","moment":{"kind":"moment_create","content":"合成野餐"}})).await;
    let id = m["result_id"].as_str().unwrap();
    let rev = m["revision"].as_str().unwrap();
    let v=save(&api,json!({"kind":"u_create","body":"本人觀點","sources":[{"action":"add","source":id,"revision":rev,"role":"start"}]})).await;
    let uid = v["result_id"].as_str().unwrap();
    let urev = v["revision"].as_str().unwrap();
    let note = json!({"kind":"local","change":{"kind":"set_view_flags","id":uid,"expected":urev,"generation":0,"paused":true,"reminder":"記得帶水"}});
    let skip = json!({"kind":"local","change":{"kind":"set_moment_flags","id":id,"expected":rev,"generation":0,"skipped":true}});
    for r in [note.clone(), skip.clone()] {
        assert_eq!(save(&api, r.clone()).await["state"], "committed_current");
        assert!(api.begin(input(r)).await.is_err());
    }
    let corrected=save(&api,json!({"kind":"named","title":"新標題","moment":{"kind":"moment_correct","id":id,"expected":rev,"content":"合成野餐"}})).await;
    assert_eq!(corrected["state"], "committed_current");
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let flags = api.local().await.unwrap();
    assert_eq!(flags["views"][uid]["reminder"], "記得帶水");
    assert_eq!(flags["moments"][id]["skipped"], true);
    assert_eq!(api.moment(id, Some(rev)).await.unwrap()["name"], "舊標題");
    assert_eq!(
        api.moments(10, None).await.unwrap()["items"][0]["name"],
        "新標題"
    );
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["momentTitles"], 2);
    assert_eq!(doc["manifest"]["omittedByPolicy"]["privateReminders"], 1);
    assert!(!doc.to_string().contains("記得帶水"));
    assert!(doc["momentTitles"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["revision"] == rev && v["title"] == "舊標題"));
    let proof = Some((
        doc["exportedAt"].as_str().unwrap(),
        doc["manifest"]["bundleDigest"].as_str().unwrap(),
    ));
    assert_eq!(api.snapshot(proof).await.unwrap(), doc);
    assert!(api
        .snapshot(Some(("2000-01-01T00:00:00Z", "")))
        .await
        .is_err());
    let mut old = skip;
    old["change"]["generation"] = json!(1);
    assert!(api.begin(input(old)).await.is_err());
    assert!(!api
        .export_fixture()
        .await
        .unwrap()
        .to_string()
        .contains("記得帶水"));
    let deleted = save(
        &api,
        json!({"kind":"moment_delete","id":id,"expected":corrected["revision"]}),
    )
    .await;
    assert_eq!(
        api.snapshot(proof).await.unwrap_err().code,
        "core_export_changed"
    );
    assert_eq!(deleted["state"], "committed_deleted");
    assert!(api.local().await.unwrap()["moments"][id].is_null());
    assert_eq!(
        api.understanding(uid, None).await.unwrap()["refs"][0]["state"],
        "removed"
    );
    assert_eq!(
        save(&api, json!({"kind":"u_delete","id":uid,"expected":urev})).await["state"],
        "committed_deleted"
    );
    assert!(api.local().await.unwrap()["views"][uid].is_null());
    assert!(!api
        .export_fixture()
        .await
        .unwrap()
        .to_string()
        .contains("標題"));
}

#[tokio::test]
async fn core_feedback_rejection_keeps_one_saved_pair_and_no_observation() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(&api, json!({"kind":"moment_create","content":"散步時到公園。"})).await;
    reflection::examples::rejected_feedback(
        &api.owner,
        m["result_id"].as_str().unwrap().into(),
        m["revision"].as_str().unwrap().into(),
    ).await;
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["records"], 2);
    assert_eq!(doc["manifest"]["counts"]["attempts"], 2);
    assert!(!api.export_fixture().await.unwrap().to_string().contains("不應保留的觀察"));
}

#[tokio::test]
async fn core_offline_reflection_consumption_and_scrub() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"散步時我停下來。"}),
    )
    .await;
    let id = m["result_id"].as_str().unwrap();
    let rev = m["revision"].as_str().unwrap();
    reflection::examples::exercise(&api.owner, id.to_owned(), rev.to_owned()).await;
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["records"], 2);
    assert_eq!(doc["manifest"]["counts"]["attempts"], 2);
    let corrected = save(
        &api,
        json!({"kind":"moment_correct","id":id,"expected":rev,"content":"我在家裡。"}),
    )
    .await;
    let doc = api.snapshot(None).await.unwrap().to_string();
    assert!(!doc.contains("你最在意哪一段"));
    assert!(doc.contains("合成回答有說出口"));
    save(
        &api,
        json!({"kind":"moment_delete","id":id,"expected":corrected["revision"]}),
    )
    .await;
    let doc = api.snapshot(None).await.unwrap();
    assert!(!doc.to_string().contains("合成回答"));
    assert_eq!(doc["manifest"]["counts"]["records"], 0);
}

#[tokio::test]
async fn core_offline_adoption_undo_retention_and_delete() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"合成散步片刻"}),
    )
    .await;
    let id = m["result_id"].as_str().unwrap();
    let rev = m["revision"].as_str().unwrap();
    reflection::review::exercise(&api.owner, id.into(), rev.into()).await;
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["assistance"], 2);
    assert_eq!(doc["manifest"]["counts"]["viewLinks"], 1);
    assert_eq!(doc["manifest"]["counts"]["records"], 1);
    for (text, author) in [
        ("原草稿", "adopted_ai"),
        ("已經自行改寫", "assisted"),
        ("自己寫的理解", "user"),
    ] {
        let item = doc["understandingRevisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["body"] == text)
            .unwrap();
        assert_eq!(item["author"], author);
        let uid = item["understanding_id"].as_str().unwrap();
        assert_eq!(
            api.understanding(uid, None).await.unwrap()["author"],
            author
        );
        let pinned = api.understanding(uid, None).await.unwrap();
        if author == "user" {
            assert_eq!(pinned["references"][0]["reference"]["text"], "其他角度");
        } else {
            assert_eq!(pinned["references"], json!([]));
        }
        let deleted = save(
            &api,
            json!({"kind":"u_delete","id":uid,"expected":item["id"]}),
        )
        .await;
        assert_eq!(deleted["state"], "committed_deleted");
    }
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["manifest"]["counts"]["assistance"], 0);
    assert_eq!(doc["manifest"]["counts"]["records"], 0);
    assert!(!doc.to_string().contains("其他角度"));
    assert_eq!(
        api.moment(id, None).await.unwrap()["content"],
        "合成散步片刻"
    );
}

#[tokio::test]
async fn core_reviewed_answer_revision_preview_drift_and_purge() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"合成散步片刻"}),
    )
    .await;
    let id = m["result_id"].as_str().unwrap();
    let rev = m["revision"].as_str().unwrap();
    reflection::examples::exercise(&api.owner, id.into(), rev.into()).await;
    let cmd = json!({"op":"answers","target":{"id":id,"revision":rev}});
    let get =
        || serde_json::from_value::<super::super::super::full_ipc::Command>(cmd.clone()).unwrap();
    let rows = get().run(&api).await.unwrap();
    assert_eq!(rows[0]["impact"]["versions"], 1);
    let edit = |row: &Value, change: Value| json!({"kind":"local","change":{"kind":"review_answer","id":row["id"],"proof":row["impact"]["proof"],"edit":change}});
    let delete = edit(&rows[0], json!({"action":"delete"}));
    let stale = api.begin(input(delete.clone())).await.unwrap();
    let mut bad = delete.clone();
    bad["change"]["proof"] = json!("stale");
    assert!(api.begin(input(bad)).await.is_err());
    assert_eq!(
        save(
            &api,
            edit(
                &rows[0],
                json!({"action":"correct","body":"本人更正後的文字"})
            )
        )
        .await["state"],
        "committed_current"
    );
    assert!(api
        .submit(stale["handle"].as_str().unwrap(), input(delete))
        .await
        .is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let rows = get().run(&api).await.unwrap();
    assert_eq!(rows[0]["impact"]["versions"], 2);
    assert_eq!(rows[0]["answer"], "本人更正後的文字");
    let history = api.snapshot(None).await.unwrap();
    assert!(history.to_string().contains("合成回答有說出口"));
    let old = &rows[0]["impact"]["older"][0];
    let purge = edit(&rows[0], json!({"action":"purge","revision":old["id"]}));
    assert!(api
        .begin(input(edit(
            &rows[0],
            json!({"action":"purge","revision":rows[0]["id"]})
        )))
        .await
        .is_err());
    assert_eq!(
        save(&api, purge.clone()).await["state"],
        "committed_current"
    );
    assert!(api.begin(input(purge)).await.is_err());
    let doc = api.snapshot(None).await.unwrap();
    assert!(!doc.to_string().contains("合成回答有說出口"));
    assert!(doc.to_string().contains("本人更正後的文字"));
    let actions: Vec<_> = doc["coreDecisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["action"].as_str().unwrap())
        .collect();
    for action in ["confirmed", "corrected", "superseded", "purged"] {
        assert!(actions.contains(&action))
    }
    let rows = get().run(&api).await.unwrap();
    assert_eq!(rows[0]["impact"]["older"], json!([]));
    let remove = edit(&rows[0], json!({"action":"delete"}));
    save(&api, remove.clone()).await;
    assert!(api.begin(input(remove)).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    assert_eq!(get().run(&api).await.unwrap(), json!([]));
    let doc = api.snapshot(None).await.unwrap().to_string();
    for item in ["本人更正後的文字", "合成回答有說出口", "你最在意哪一段"] {
        assert!(!doc.contains(item))
    }
    assert!(doc.contains("合成散步片刻"));
}

#[tokio::test]
async fn core_refuses_detached_cycles_wrong_model_and_extra_inputs() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"合成散步片刻"}),
    )
    .await;
    reflection::examples::exercise(
        &api.owner,
        m["result_id"].as_str().unwrap().into(),
        m["revision"].as_str().unwrap().into(),
    )
    .await;
    drop(api);
    let mut c = open(&profile.root.join(DB), false).await.unwrap();
    for change in [
        "UPDATE core_attempts SET model='other'",
        "UPDATE core_attempts SET prompt_version='other'",
        "UPDATE core_attempts SET prompt_version='core.single.zh-Hant.3' WHERE purpose='feedback'",
        "UPDATE core_attempts SET prompt_version='core.single.zh-Hant.2' WHERE purpose='question'",
        "UPDATE core_attempts SET purpose='alternate' WHERE purpose='question'",
        "UPDATE core_revisions SET previous=id WHERE author='user'",
        "INSERT INTO core_inputs SELECT id,6,'supplement',NULL,NULL,'session_only' FROM core_revisions WHERE author='user'",
        "UPDATE core_attempts SET expiry=NULL WHERE purpose='feedback';
         INSERT INTO core_records VALUES('fake','observation','missing_parents');
         INSERT INTO core_revisions SELECT 'missing_parents','fake',NULL,'ai',id,'t','reviewed'
           FROM core_attempts WHERE purpose='feedback';
         INSERT INTO core_record_text VALUES('missing_parents','合成');
         INSERT INTO core_inputs SELECT 'missing_parents',1,'moment',source_revision,NULL,'bound'
           FROM core_inputs WHERE ordinal=1 LIMIT 1;
         INSERT INTO core_inputs VALUES ('missing_parents',5,'interpretation',NULL,NULL,'session_only'),
                                       ('missing_parents',6,'supplement',NULL,NULL,'session_only')",
        "INSERT INTO core_revisions SELECT 'detached',record,'detached',author,attempt,reviewed_at,state FROM core_revisions WHERE author='user' LIMIT 1; INSERT INTO core_inputs SELECT 'detached',ordinal,role,source_revision,parent_revision,state FROM core_inputs WHERE revision IN (SELECT head FROM core_records WHERE kind='answer') LIMIT 2; INSERT INTO core_record_text VALUES('detached','合成孤立版本')",
    ] {
        reflection::verify(&mut c).await.unwrap();
        raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')").execute(&mut *c).await.unwrap();
        raw_sql(change).execute(&mut *c).await.unwrap();
        raw_sql("DELETE FROM v5_compatibility_write_guard").execute(&mut *c).await.unwrap();
        assert!(reflection::verify(&mut c).await.is_err(), "accepted {change}");
        raw_sql("ROLLBACK").execute(&mut *c).await.unwrap();
    }
}

#[tokio::test]
async fn core_rejects_mixed_15001_through_15003_files_without_mutation() {
    let (_temp, profile, owner) = fixture().await;
    drop(owner);
    for name in [
        "v15-a-synthetic.db",
        "v15-a-fresh.receipt.json",
        ".v15-a.lock",
        "v15-core-15003-synthetic.db",
        "v15-core-15003-fresh.receipt.json",
        ".v15-core-15003.lock",
        "v15-core-synthetic.db",
        "v15-core-fresh.receipt.json",
        ".v15-core.lock",
    ] {
        let path = profile.root.join(name);
        std::fs::write(&path, b"older synthetic sentinel").unwrap();
        let before = std::fs::read(profile.root.join(DB)).unwrap();
        assert!(admit(&profile, Recovery::Preserve).await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"older synthetic sentinel");
        assert_eq!(std::fs::read(profile.root.join(DB)).unwrap(), before);
        std::fs::remove_file(path).unwrap();
    }
}

#[tokio::test]
async fn core_local_filters_intersect_reverse_cas_clear_and_purge() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"合成散步片刻"}),
    )
    .await;
    let id = &m["result_id"];
    let rev = &m["revision"];
    let term = |f: &str, a: &str, b: &str| json!({"facet":f,"term":a,"counterpart":b});
    let pair = term("value_conflict", "安定", "冒險");
    let reversed = term("value_conflict", "冒險", "安定");
    let feeling = term("emotion", "合成感受", "");
    let action = |generation: i64, terms: Value| json!({"kind":"local","change":{"kind":"set_filter_terms","id":id,"expected":rev,"generation":generation,"terms":terms}});
    for bad in [
        json!([pair, reversed]),
        json!([term("relationship", "家人", "其他")]),
        json!([term("identity", "X", "")]),
        json!([term("value_conflict", "a", "")]),
    ] {
        assert!(api.begin(input(action(0, bad))).await.is_err());
    }
    let put = action(0, json!([pair, feeling, term("theme", "公園", "")]));
    save(&api, put.clone()).await;
    assert!(api.begin(input(put.clone())).await.is_err());
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let find = |terms: Value| {
        serde_json::from_value::<super::super::super::full_ipc::Command>(
            json!({"op":"match_terms","terms":terms}),
        )
        .unwrap()
    };
    assert_eq!(
        find(json!([feeling, reversed])).run(&api).await.unwrap(),
        json!([rev])
    );
    assert_eq!(
        find(json!([pair, term("theme", "散步", "")]))
            .run(&api)
            .await
            .unwrap(),
        json!([])
    );
    assert!(!api.local().await.unwrap().to_string().contains("合成感受"));
    assert_eq!(
        api.snapshot(None).await.unwrap()["filterTerms"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    save(&api, action(1, json!([]))).await;
    assert_eq!(find(json!([feeling])).run(&api).await.unwrap(), json!([]));
    assert!(api.begin(input(put)).await.is_err());
    save(&api, action(2, json!([feeling]))).await;
    save(
        &api,
        json!({"kind":"moment_correct","id":id,"expected":rev,"content":"合成更正"}),
    )
    .await;
    let doc = api.snapshot(None).await.unwrap();
    assert_eq!(doc["filterSets"], json!([]));
    assert!(!doc.to_string().contains("合成感受"));
}

#[tokio::test]
async fn core_decisions_distinguish_explicit_actions_and_scrub_on_parent_delete() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(&api, json!({"kind":"moment_create","content":"合成散步"})).await;
    let id = m["result_id"].as_str().unwrap();
    let rev = m["revision"].as_str().unwrap();
    reflection::examples::decisions(&api.owner, id.into(), rev.into()).await;
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let doc = api.snapshot(None).await.unwrap();
    assert!(!doc.to_string().contains("不應留存的合成問題"));
    let rows = doc["coreDecisions"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|r| r["action"] == "rejected"));
    assert!(rows.iter().any(|r| r["action"] == "skipped"));
    assert_ne!(rows[0]["revision_id"], rows[1]["revision_id"]);
    assert_ne!(rows[0]["digest"], rows[1]["digest"]);
    for a in doc["attempts"].as_array().unwrap() {
        assert_eq!(a["outcome"], "sent");
        assert!(a["expiry"].is_i64());
        assert!(rows.iter().all(|r| a["packet_digest"] != r["digest"]));
    }
    let corrected = save(
        &api,
        json!({"kind":"moment_correct","id":id,"expected":rev,"content":"合成更正"}),
    )
    .await;
    assert_eq!(
        api.snapshot(None).await.unwrap()["coreDecisions"],
        doc["coreDecisions"]
    );
    save(
        &api,
        json!({"kind":"moment_delete","id":id,"expected":corrected["revision"]}),
    )
    .await;
    drop(api);
    let api = Api::new(admit(&profile, Recovery::Preserve).await.unwrap());
    let scrubbed = api.snapshot(None).await.unwrap();
    assert_eq!(scrubbed["coreDecisions"], json!([]));
    for r in rows {
        assert!(!scrubbed.to_string().contains(r["digest"].as_str().unwrap()))
    }
}

#[tokio::test]
async fn core_local_filter_unknown_ack_reconciles_without_replay_and_delete_removes_terms() {
    let (_tmp, profile, owner) = fixture().await;
    let m = moment(&owner).await;
    let id = m.result_id.unwrap();
    let rev = m.revision.unwrap();
    let json = json!({"kind":"set_filter_terms","generation":0,"id":id,"expected":rev,
      "terms":[{"facet":"emotion","term":"同時不安","counterpart":""},{"facet":"emotion","term":"同時期待","counterpart":""}]});
    let req = Request::Local(serde_json::from_value(json).unwrap());
    let handle = owner.begin(&req).await.unwrap();
    assert!(owner
        .submit(&handle, req.clone(), LATER, Fault::AfterCommitAck)
        .await
        .unwrap_err()
        .code
        .contains("unknown"));
    let before = snapshot(&profile, "filter-ack-before");
    let op = owner
        .operations()
        .await
        .unwrap()
        .into_iter()
        .find(|o| o.kind == "set_filter_terms")
        .unwrap()
        .view
        .op_id;
    assert_eq!(owner.status(&op).await.unwrap().state, "committed_current");
    assert!(owner
        .submit(&handle, req.clone(), NEXT, Fault::None)
        .await
        .is_err());
    assert!(owner.begin(&req).await.is_err());
    assert_eq!(before, snapshot(&profile, "filter-ack-after"));
    let doc = portability::bundle(&owner, NEXT).await.unwrap();
    assert_eq!(doc["filterTerms"].as_array().unwrap().len(), 2);
    submit(&owner, Request::DeleteMoment { id, expected: rev }, NEXT).await;
    drop(owner);
    let owner = admit(&profile, Recovery::Preserve).await.unwrap();
    let doc = portability::bundle(&owner, NEXT).await.unwrap();
    assert_eq!(doc["filterTerms"], json!([]));
    assert_eq!(doc["filterSets"], json!([]));
}

#[tokio::test]
async fn core_malformed_event_history_and_changed_content_fail_closed() {
    let (_temp, profile, owner) = fixture().await;
    let api = Api::new(owner);
    let m = save(
        &api,
        json!({"kind":"moment_create","content":"合成散步記事"}),
    )
    .await;
    reflection::examples::exercise(
        &api.owner,
        m["result_id"].as_str().unwrap().into(),
        m["revision"].as_str().unwrap().into(),
    )
    .await;
    drop(api);
    let mut c = open(&profile.root.join(DB), false).await.unwrap();
    for change in [
        "INSERT INTO core_review_events SELECT NULL,'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',source_revision,subject,revision_id,digest,'invalidated','user',occurred_at FROM core_review_events WHERE subject='question'",
        "INSERT INTO core_review_events SELECT NULL,'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',source_revision,subject,revision_id,digest,'deleted','user',occurred_at FROM core_review_events WHERE subject='answer'",
        "DELETE FROM core_record_text WHERE revision IN (SELECT head FROM core_records WHERE kind='answer'); INSERT INTO core_record_text SELECT head,'與原文不同' FROM core_records WHERE kind='answer'",
        "INSERT INTO core_review_events SELECT NULL,'cccccccccccccccccccccccccccccccc',source_revision,subject,revision_id,digest,'purged','system',occurred_at FROM core_review_events WHERE subject='question'",
    ] {
        ledger::verify(&mut c).await.unwrap();
        raw_sql("BEGIN; INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')").execute(&mut *c).await.unwrap();
        raw_sql(change).execute(&mut *c).await.unwrap();
        raw_sql("DELETE FROM v5_compatibility_write_guard").execute(&mut *c).await.unwrap();
        assert!(ledger::verify(&mut c).await.is_err());
        raw_sql("ROLLBACK").execute(&mut *c).await.unwrap();
    }
}

#[cfg(not(target_os="android"))]
#[path = "full_compare_tests.rs"]
mod comparison_tests;

#[tokio::test]
async fn core_update_never_initializes_a_missing_or_empty_profile() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(LEAF);
    assert!(p0_restart_entry(&root).await.is_err());
    assert!(!root.exists());
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(p0_restart_entry(&root).await.is_err());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
}

// Only the pinned, isolated previous Linux fixture can seed this temporary
// directory. No external database, Android filesystem or service is accepted.
#[tokio::test]
#[ignore = "requires the verified vc22 host fixture"]
async fn core_update_reopens_vc22_without_rewriting_or_rebinding() {
    check_previous_profile("LIFE_OS_VC22_TEST_BINARY", "0.4.3",
        "dabfb484cd6e8a6d84ea6ccbb07f930062fe5c7eeef41b0181f50230cb537146").await;
}

#[tokio::test]
#[ignore = "requires the verified vc23 host fixture"]
async fn core_update_reopens_vc23_without_rewriting_or_rebinding() {
    check_previous_profile("LIFE_OS_VC23_TEST_BINARY", "0.4.4",
        "6aff916df903fec22328d769d7817c2fe1959144d85df3ad04fc250be7488971").await;
}

async fn check_previous_profile(env_name: &str, version: &str, digest: &str) {
    use std::io::{BufRead, BufReader, Write};
    let binary = std::env::var(env_name).unwrap();
    assert_eq!(sha256_hex(&fs::read(&binary).unwrap()), digest);
    let temp = tempfile::tempdir().unwrap();
    let mut prior = Command::new(binary)
        .args(["v15_answer_browser_fixture", "--ignored", "--nocapture"])
        .env("TMPDIR", temp.path())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = prior.stdin.take().unwrap();
    let mut lines = BufReader::new(prior.stdout.take().unwrap()).lines();
    let mut call = |command:&str, args:Value| {
        writeln!(input, "{}", json!({"command":command,"args":args})).unwrap();
        let result = lines.by_ref().find_map(|line| {
            line.unwrap().strip_prefix("A_BRIDGE_REPLY ").map(|s| serde_json::from_str::<Value>(s).unwrap())
        }).unwrap();
        assert_eq!(result["ok"], true, "{}", result["code"]);
        result["value"].clone()
    };
    if matches!(version, "0.4.6" | "0.4.7") {
        // Create a real prior dialogue receipt with the old binary. No DB patching.
        let mut invoke = |request:Value| call("v15_core",json!({"request":request}));
        let mut pins = Vec::new();
        for content in ["合成排練時先確認順序","合成演出時先換了順序"] {
            let request = json!({"kind":"moment_create","content":content});
            let edit = invoke(json!({"op":"begin_edit","request":request}));
            let receipt = invoke(json!({"op":"submit","handle":edit["handle"],"request":request}));
            assert_eq!(receipt["state"],"committed_current");
            pins.push(json!({"id":receipt["result_id"],"revision":receipt["revision"]}));
        }
        let packet = invoke(json!({"op":"comparison","request":{"action":"dialogue","pins":pins,"independent":true}}));
        assert_eq!(packet["offline"],true);
        let token = &packet["token"];
        invoke(json!({"op":"comparison_send","token":token,"confirmed":true}));
        invoke(json!({"op":"comparison","request":{"action":"reject","token":token,"confirmed":true}}));
    }
    let mut before = call("fixture_full_export",json!({"confirmed":true}));
    if matches!(version, "0.4.6" | "0.4.7") {
        assert_eq!(before["comparisonAttempts"][0]["harness"],if version=="0.4.7" {3} else {2});
        assert_eq!(before["comparisonAttempts"][0]["outcome"],"rejected");
    }
    assert_eq!(before["application"]["version"], version);
    assert_eq!(before["manifest"]["counts"]["attempts"], 2);
    if matches!(version, "0.4.5" | "0.4.6" | "0.4.7") {
        // The U2 through U4 fixtures generated both attempts after the question upgrade.
        let attempts = before["attempts"].as_array().unwrap();
        assert_eq!(attempts.len(), 2);
        for (purpose, prompt) in [("question","core.single.zh-Hant.3"), ("feedback","core.single.zh-Hant.2")] {
            assert!(attempts.iter().any(|a| a["purpose"] == purpose && a["prompt_version"] == prompt));
        }
    } else {
        assert!(before.to_string().contains("core.single.zh-Hant.1"));
    }
    if version == "0.4.4" {
        assert!(before.to_string().contains("core.single.zh-Hant.2"));
        assert!(!before.to_string().contains("core.single.zh-Hant.3"));
    }
    let seed = fs::read_dir(temp.path()).unwrap().next().unwrap().unwrap().path();
    let root = temp.path().join(LEAF);
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    for name in [DB, RECEIPT, LOCK] {
        fs::copy(seed.join(name), root.join(name)).unwrap();
    }
    writeln!(input, "{}", json!({"command":"fixture_shutdown"})).unwrap();
    drop(input);
    for line in lines { line.unwrap(); }
    assert!(prior.wait().unwrap().success());
    let profile = reopen_controlled_profile(&ControlledSyntheticRoot::fixture_native_context(&root)).unwrap();
    let files = snapshot(&profile,version);
    let api = Api::new(p0_restart_entry(&root).await.unwrap());
    let mut after = portability::bundle(&api.owner, before["exportedAt"].as_str().unwrap()).await.unwrap();
    assert_eq!(after["application"]["version"], "0.4.8");
    for doc in [&mut before, &mut after] {
        doc["application"].as_object_mut().unwrap().remove("version");
        doc["manifest"].as_object_mut().unwrap().remove("bundleDigest");
    }
    assert!(before == after, "unexpected change in exported graph");
    drop(api);
    assert_eq!(snapshot(&profile,"vc27"), files);
}

#[tokio::test]
#[ignore = "requires the verified vc24 host fixture"]
async fn core_update_reopens_vc24_without_rewriting_or_rebinding() {
    check_previous_profile("LIFE_OS_VC24_TEST_BINARY", "0.4.5",
        "42fe7011cebf17ed74dd4de01e837881f5ddfc71f97365ec9d032a9716592a2c").await;
}

#[tokio::test]
#[ignore = "requires the verified vc25 host fixture"]
async fn core_update_reopens_vc25_without_rewriting_or_rebinding() {
    check_previous_profile("LIFE_OS_VC25_TEST_BINARY", "0.4.6",
        "89c64a132b9b86cab34eae04a905925f58d4c52ea447e5115a9975a9df6ef5fa").await;
}

#[tokio::test]
#[ignore = "requires the verified vc26 host fixture"]
async fn core_update_reopens_vc26_without_rewriting_or_rebinding() {
    check_previous_profile("LIFE_OS_VC26_TEST_BINARY", "0.4.7",
        "382d2a60aef6e967cda6d88e878e8523e6e3327b3a00860242d95a520c5524f3").await;
}
