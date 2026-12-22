//! V15-FULL-02. A decision is bound to one native revision, never to a packet digest.
//! All mutations run inside the owning checked transaction.
use super::*;
fn invalid() -> MigrationError {
    fail("core_decision_mismatch")
}
fn suffix(id: &str) -> Result<&str, MigrationError> {
    let (_, key) = id.split_once('_').ok_or_else(invalid)?;
    if key.len() != 32
        || !key
            .bytes()
            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
    {
        return Err(invalid());
    }
    Ok(key)
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Revision {
    source: String,
    subject: String,
    key: String,
    digest: String,
}
impl Revision {
    pub(super) fn from_text(
        source: &str,
        subject: &str,
        key: &str,
        text: &str,
    ) -> Result<Self, MigrationError> {
        // v1 is an ordered JSON tuple. Compound output uses the exact serialized Candidate.
        let digest = sha256_hex(
            &serde_json::to_vec(&("core-review-1", subject, source, key, text))
                .map_err(|_| invalid())?,
        );
        Ok(Self {
            source: source.into(),
            subject: subject.into(),
            key: key.into(),
            digest,
        })
    }
    pub(super) async fn append(
        &self,
        c: &mut SqliteConnection,
        action: &str,
        actor: &str,
    ) -> Result<(), MigrationError> {
        sqlx::query("INSERT INTO core_review_events(event_id,source_revision,subject,revision_id,digest,action,actor,occurred_at) VALUES(?,?,?,?,?,?,?,?)")
        .bind(random_id("")?).bind(&self.source).bind(&self.subject).bind(&self.key).bind(&self.digest).bind(action).bind(actor).bind(time::OffsetDateTime::now_utc().unix_timestamp())
        .execute(c).await.map_err(sql_fail)?;
        Ok(())
    }
}
pub(super) async fn confirm(
    c: &mut SqliteConnection,
    source: &str,
    kind: &str,
    id: &str,
    text: &str,
) -> Result<(), MigrationError> {
    Revision::from_text(source, kind, suffix(id)?, text)?
        .append(c, "confirmed", "user")
        .await
}
pub(super) async fn mark(
    c: &mut SqliteConnection,
    id: &str,
    action: &str,
) -> Result<(), MigrationError> {
    let key = suffix(id)?;
    let prior:Option<(String,String,String,String)>=sqlx::query_as("SELECT source_revision,subject,digest,action FROM core_review_events WHERE revision_id=? ORDER BY seq DESC LIMIT 1").bind(key).fetch_optional(&mut *c).await.map_err(sql_fail)?;
    let Some((source, subject, digest, last)) = prior else {
        return Err(invalid());
    };
    if last == "purged" {
        return Ok(());
    }
    let item = Revision {
        source,
        subject,
        key: key.to_owned(),
        digest,
    };
    if action != "purged" {
        item.append(
            c,
            action,
            if matches!(action, "corrected" | "deleted") {
                "user"
            } else {
                "system"
            },
        )
        .await?;
    }
    if matches!(action, "deleted" | "invalidated" | "purged") {
        item.append(
            c,
            "purged",
            if action == "purged" { "user" } else { "system" },
        )
        .await?;
    }
    Ok(())
}
pub(super) async fn removed_views(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    // No identifier or generated body is copied into the event stream on removal.
    let ids:Vec<String>=sqlx::query_scalar("SELECT 'rr_'||e.revision_id FROM core_review_events e WHERE e.action='confirmed' AND e.subject IN ('draft','response','observation') AND NOT EXISTS(SELECT 1 FROM core_review_events q WHERE q.revision_id=e.revision_id AND q.action='purged') AND NOT EXISTS(SELECT 1 FROM core_revisions r WHERE r.id='rr_'||e.revision_id) AND NOT EXISTS(SELECT 1 FROM core_assistance a WHERE a.revision='ur_'||e.revision_id)").fetch_all(&mut *c).await.map_err(sql_fail)?;
    for id in ids {
        mark(c, &id, "deleted").await?
    }
    Ok(())
}
pub(super) async fn verify(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    // SQL constrains individual rows. Verify transitions and actor ownership over
    // each revision in sequence order, including when its body has been cleared.
    let mut last = std::collections::BTreeMap::<String, String>::new();
    for (key, subject, action, actor) in sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT revision_id,subject,action,actor FROM core_review_events ORDER BY seq",
    )
    .fetch_all(&mut *c)
    .await
    .map_err(sql_fail)?
    {
        let prev = last.get(&key).map(String::as_str);
        let ok = match (prev, action.as_str(), actor.as_str()) {
            (None, "confirmed", "user") => true,
            (None, "rejected", "user") => matches!(
                subject.as_str(),
                "draft" | "question" | "observation" | "response"
            ),
            (None, "skipped", "user") => subject == "question",
            (Some("confirmed"), "corrected", "user") => subject == "answer",
            (Some("confirmed" | "corrected"), "superseded", "system") => subject == "answer",
            (Some("confirmed"), "invalidated", "system") => {
                matches!(subject.as_str(), "question" | "observation" | "response")
            }
            (Some("confirmed" | "corrected" | "superseded"), "deleted", "user") => true,
            (Some("deleted" | "invalidated"), "purged", "system") => true,
            (Some("superseded"), "purged", "user") => subject == "answer",
            _ => false,
        };
        if !ok {
            return Err(invalid());
        }
        last.insert(key, action);
    }
    if last
        .values()
        .any(|s| matches!(s.as_str(), "deleted" | "invalidated"))
    {
        return Err(invalid());
    }
    for q in [
        "SELECT count(*) FROM core_review_events e JOIN source_revisions r ON r.id=e.source_revision JOIN source_heads h ON h.id=r.source_id WHERE h.lifecycle_state<>'active'",
        "SELECT count(*) FROM core_review_events e LEFT JOIN core_review_events first ON first.revision_id=e.revision_id AND first.action IN ('confirmed','skipped','rejected') WHERE first.seq IS NULL OR e.seq<first.seq OR e.digest<>first.digest OR e.subject<>first.subject OR e.source_revision<>first.source_revision OR (e.seq>first.seq AND first.action<>'confirmed')",
        "SELECT count(*) FROM core_review_events e WHERE e.action='confirmed' AND NOT EXISTS(SELECT 1 FROM core_review_events p WHERE p.revision_id=e.revision_id AND p.action='purged') AND NOT EXISTS(SELECT 1 FROM core_revisions r WHERE substr(r.id,4)=e.revision_id) AND NOT EXISTS(SELECT 1 FROM core_assistance a WHERE a.revision='ur_'||e.revision_id AND e.subject='draft')",
        "SELECT count(*) FROM core_revisions r JOIN core_records h ON h.id=r.record JOIN core_inputs i ON i.revision=r.id AND i.ordinal=1 LEFT JOIN core_review_events e ON e.revision_id=substr(r.id,4) AND e.action='confirmed' WHERE e.subject IS NOT h.kind OR e.source_revision IS NOT i.source_revision OR (r.state='invalidated')<>EXISTS(SELECT 1 FROM core_review_events p WHERE p.revision_id=e.revision_id AND p.action='purged') OR (r.id<>h.head)<>EXISTS(SELECT 1 FROM core_review_events s WHERE s.revision_id=e.revision_id AND s.action='superseded') OR (r.previous IS NOT NULL)<>EXISTS(SELECT 1 FROM core_review_events k WHERE k.revision_id=e.revision_id AND k.action='corrected')",
        "SELECT count(*) FROM core_assistance a JOIN a_understanding_revision_sources s ON s.understanding_revision_id=a.revision AND s.ordinal=1 WHERE s.state='bound' AND NOT EXISTS(SELECT 1 FROM core_review_events e WHERE e.action='confirmed' AND e.subject='draft' AND e.source_revision=s.source_revision_id AND a.revision='ur_'||e.revision_id)"
    ]{if count(c,q).await?!=0{return Err(invalid())}}
    let rows=sqlx::query_as::<_,(String,String,String,String,String)>("SELECT e.source_revision,e.subject,e.revision_id,e.digest,t.text FROM core_review_events e JOIN core_record_text t ON substr(t.revision,4)=e.revision_id WHERE e.action='confirmed'").fetch_all(c).await.map_err(sql_fail)?;
    for (source, subject, key, digest, text) in rows {
        if Revision::from_text(&source, &subject, &key, &text)?.digest != digest {
            return Err(invalid());
        }
    }
    Ok(())
}
