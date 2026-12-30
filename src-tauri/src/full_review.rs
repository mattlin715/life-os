//! One explicit adoption or one reviewed reference, atomic with a new understanding.
//! Inputs and provider text come only from the unexpired native ticket.
use super::*;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Review {
    packet: Packet,
    title: Option<String>,
    body: String,
    adopted: Option<String>,
    key: String,
    candidate: Candidate,
}
impl Review {
    pub(super) async fn check(
        &self,
        c: &mut SqliteConnection,
        id: &str,
    ) -> Result<(), MigrationError> {
        check_text(&self.title, &self.body)?;
        self.packet.check(c).await?;
        if self.packet.purpose == "question"
            || (self.packet.purpose == "draft") != self.adopted.is_some()
        {
            return Err(invalid());
        }
        let n:i64=sqlx::query_scalar("SELECT count(*) FROM core_attempts WHERE id=? AND purpose=? AND outcome='sent' AND expiry>? AND packet_digest=?")
 .bind(id).bind(&self.packet.purpose).bind(now()).bind(sha256_hex(self.packet.body.as_bytes())).fetch_one(&mut *c).await.map_err(sql_fail)?;
        if n != 1 {
            return Err(invalid());
        }
        Ok(())
    }
    pub(super) async fn write(
        &self,
        c: &mut SqliteConnection,
        id: &str,
        at: &str,
    ) -> Result<(), MigrationError> {
        let target = &self.packet.target;
        let u = random_id("u_")?;
        let r = if self.adopted.is_some() {
            format!("ur_{}", self.key)
        } else {
            random_id("ur_")?
        };
        let author = match &self.adopted {
            None => "user",
            Some(_) if self.body == self.candidate.text => "adopted_ai",
            Some(_) => "assisted",
        };
        sqlx::query("INSERT INTO a_understanding_heads VALUES(?,?,?,?)")
            .bind(&u)
            .bind(&r)
            .bind(at)
            .bind(at)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        sqlx::query("INSERT INTO a_understanding_revisions VALUES(?,?,1,NULL,?,?)")
            .bind(&r)
            .bind(&u)
            .bind(author)
            .bind(at)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        sqlx::query("INSERT INTO a_understanding_revision_content VALUES(?,?,?)")
            .bind(&r)
            .bind(&self.title)
            .bind(&self.body)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        sqlx::query("INSERT INTO a_understanding_revision_sources VALUES(?,1,'start','bound',?,?)")
            .bind(&r)
            .bind(&target.id)
            .bind(&target.revision)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        if let Some(adopted) = &self.adopted {
            ledger::confirm(
                c,
                &target.revision,
                "draft",
                &r,
                &serde_json::to_string(&self.candidate).map_err(|_| invalid())?,
            )
            .await?;
            sqlx::query("INSERT INTO core_assistance VALUES(?,?,?)")
                .bind(&r)
                .bind(id)
                .bind(adopted)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
        } else {
            let record = random_id("cr_")?;
            let rev = format!("rr_{}", self.key);
            let kind = if self.packet.purpose == "counterexample" {
                "response"
            } else {
                "observation"
            };
            let text = serde_json::to_string(&self.candidate).map_err(|_| invalid())?;
            ledger::confirm(c, &target.revision, kind, &rev, &text).await?;
            sqlx::query("INSERT INTO core_records VALUES(?,?,?)")
                .bind(&record)
                .bind(kind)
                .bind(&rev)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            sqlx::query("INSERT INTO core_revisions VALUES(?,?,NULL,'ai',?,?,'reviewed')")
                .bind(&rev)
                .bind(&record)
                .bind(id)
                .bind(at)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            sqlx::query("INSERT INTO core_record_text VALUES(?,?)")
                .bind(&rev)
                .bind(text)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            sqlx::query("INSERT INTO core_inputs VALUES(?,1,'moment',?,NULL,'bound')")
                .bind(&rev)
                .bind(&target.revision)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            if let Some(a) = &self.packet.answer {
                let q: String = sqlx::query_scalar(
                    "SELECT parent_revision FROM core_inputs WHERE revision=? AND role='question'",
                )
                .bind(a)
                .fetch_one(&mut *c)
                .await
                .map_err(sql_fail)?;
                for (order, role, parent) in [(2, "question", &q), (3, "answer", a)] {
                    sqlx::query("INSERT INTO core_inputs VALUES(?,?,?,NULL,?,'bound')")
                        .bind(&rev)
                        .bind(order)
                        .bind(role)
                        .bind(parent)
                        .execute(&mut *c)
                        .await
                        .map_err(sql_fail)?;
                }
            }
            if kind == "response" {
                for (order, role) in [(4, "observation"), (5, "interpretation"), (6, "supplement")]
                {
                    sqlx::query("INSERT INTO core_inputs VALUES(?,?,?,NULL,NULL,'session_only')")
                        .bind(&rev)
                        .bind(order)
                        .bind(role)
                        .execute(&mut *c)
                        .await
                        .map_err(sql_fail)?;
                }
            }
            sqlx::query("INSERT INTO core_view_links VALUES(?,1,'record',NULL,?,'bound')")
                .bind(&r)
                .bind(&rev)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
        }
        sqlx::query("UPDATE core_attempts SET expiry=NULL WHERE id=?")
            .bind(id)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        Ok(())
    }
}
pub(in super::super) async fn after_view_delete(
    c: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    sqlx::query("DELETE FROM core_records WHERE kind IN ('observation','response') AND NOT EXISTS(SELECT 1 FROM core_view_links v WHERE v.record_revision=core_records.head) AND NOT EXISTS(SELECT 1 FROM core_inputs i WHERE i.parent_revision=core_records.head)").execute(&mut *c).await.map_err(sql_fail)?;
    ledger::removed_views(c).await?;
    sqlx::query("UPDATE core_attempts SET expiry=consumed_at+2592000 WHERE expiry IS NULL AND NOT EXISTS(SELECT 1 FROM core_revisions r WHERE r.attempt=core_attempts.id) AND NOT EXISTS(SELECT 1 FROM core_assistance a WHERE a.attempt=core_attempts.id)").execute(c).await.map_err(sql_fail)?;
    Ok(())
}
impl Session {
    pub(in super::super) async fn adopt(
        &self,
        id: &str,
        epoch: &str,
        selected: bool,
    ) -> Result<Value, MigrationError> {
        let mut state = self.0.lock().await;
        let t = state
            .as_mut()
            .filter(|t| t.current(id, epoch) && t.packet.purpose == "draft" && t.result.is_some())
            .ok_or_else(invalid)?;
        t.adopted = if selected { Some(api::clock()?) } else { None };
        Ok(json!({"adopted":selected}))
    }
    pub(in super::super) async fn retain(
        &self,
        owner: &Owner,
        id: &str,
        epoch: &str,
        title: Option<String>,
        body: String,
        category: &str,
    ) -> Result<Value, MigrationError> {
        let mut state = self.0.lock().await;
        let t = state
            .as_ref()
            .filter(|t| {
                t.current(id, epoch) && t.result.is_some() && t.packet.purpose != "question"
            })
            .ok_or_else(invalid)?;
        if !matches!(
            (category, t.packet.purpose.as_str(), t.adopted.is_some()),
            ("adoption", "draft", true)
                | (
                    "reference",
                    "feedback" | "alternate" | "counterexample",
                    false
                )
        ) {
            return Err(invalid());
        }
        check_text(&title, &body)?;
        // core_record_text on 15004 stores the complete serialized candidate.
        if category == "reference" &&
            serde_json::to_vec(t.result.as_ref().ok_or_else(invalid)?).map_err(|_|invalid())?.len() > 32768 {
            return Err(fail("core_storage_format"));
        }
        let t = state.take().ok_or_else(invalid)?;
        drop(state);
        let review = Review {
            packet: t.packet,
            title,
            body,
            adopted: t.adopted,
            key: t.candidate_id.ok_or_else(invalid)?,
            candidate: t.result.ok_or_else(invalid)?,
        };
        commit(owner, id, Action::Retain(review)).await?;
        Ok(json!({"saved":true}))
    }
}

#[cfg(test)]
pub(in super::super) async fn exercise(owner: &Owner, id: String, revision: String) {
    let s = Session::default();
    let target = Target { id, revision };
    for (purpose, body) in [
        (Intent::Draft {}, "原草稿"),
        (Intent::Draft {}, "已經自行改寫"),
        (Intent::Alternate {}, "自己寫的理解"),
    ] {
        let draft = matches!(purpose, Intent::Draft {});
        let preview = s
            .preview(owner, target.clone(), purpose, "one".into())
            .await
            .unwrap();
        assert!(!preview["body"].as_str().unwrap().contains(body));
        let token = preview["token"].as_str().unwrap();
        let p = s.consume(owner, token, "one").await.unwrap();
        let candidate = json!({"text":if draft{"原草稿"}else{"其他角度"},"uncertainty":"暫時未知","citations":[{"field":"moment","quote":"散步"}]});
        s.finish(owner, token, "one", &p, candidate.to_string().as_bytes())
            .await
            .unwrap();
        if draft {
            assert!(s
                .retain(owner, token, "one", None, body.into(), "adoption")
                .await
                .is_err());
            s.adopt(token, "one", true).await.unwrap();
            s.adopt(token, "one", false).await.unwrap();
            assert!(s
                .retain(owner, token, "one", None, body.into(), "adoption")
                .await
                .is_err());
            s.adopt(token, "one", true).await.unwrap();
        } else {
            assert!(s.adopt(token, "one", true).await.is_err());
        }
        let kind = if draft { "adoption" } else { "reference" };
        s.retain(owner, token, "one", None, body.into(), kind)
            .await
            .unwrap();
        assert!(s
            .retain(owner, token, "one", None, body.into(), kind)
            .await
            .is_err());
    }
}
