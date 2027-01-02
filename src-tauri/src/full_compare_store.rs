//! Checked 15004 effects. All entry points run inside the owner's Tx E.
use super::*;
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(in super::super) enum Write {
    Consume(Packet),
    Settle(Packet, String),
    Accept(Packet, String, String),
    Edit(String, String, String),
    Remove(String, String),
    Purge(String, String, String),
    Cleanup(Vec<String>),
    ClearAudit(String, String, i64),
    Expire(Vec<String>),
    CleanupFailure(Vec<String>, String),
}
impl Write {
    pub(in super::super) fn binding(&self) -> (String, String, String) {
        let (kind, id) = match self {
            Self::Consume(p) => ("p4_consume", p.attempt.as_str()),
            Self::Settle(p, _) => ("p4_settle", p.attempt.as_str()),
            Self::Accept(p, _, _) => ("p4_accept", p.attempt.as_str()),
            Self::Edit(id, ..) => ("p4_revise", id.as_str()),
            Self::Remove(id, _) => ("p4_remove", id.as_str()),
            Self::Purge(id, ..) => ("p4_purge", id.as_str()),
            Self::ClearAudit(..)
            | Self::Cleanup(_)
            | Self::Expire(_)
            | Self::CleanupFailure(..) => ("p4_cleanup", ""),
        };
        (
            kind.into(),
            id.into(),
            sha256_hex(&serde_json::to_vec(self).expect("typed comparison")),
        )
    }
    pub(in super::super) async fn check(
        &self,
        c: &mut SqliteConnection,
    ) -> Result<(), MigrationError> {
        match self {
            Self::Consume(p) => {
                p.live(c, true).await?;
                if !p.within(now(), DISCLOSURE_SECS) {
                    return Err(stale());
                }
                if count(c,"SELECT COUNT(*) FROM p4_attempt WHERE expiry<=unixepoch() OR cleanup_error IS NOT NULL").await?!=0{return Err(fail("core_cleanup_pending"))}
            }
            Self::Settle(p, outcome) => {
                if outcome == "candidate" {
                    p.live(c, true).await?;
                }
                let expected = if outcome == "rejected" || outcome == "expired" {
                    "candidate"
                } else {
                    "uncertain"
                };
                attempt(c, p, expected).await?;
                if (outcome == "candidate" && !p.within(now(), DISCLOSURE_SECS))
                    || (outcome == "rejected" && !p.within(now(), REVIEW_SECS))
                {
                    return Err(stale());
                }
            }
            Self::Accept(p, raw, body) => {
                p.live(c, true).await?;
                attempt(c, p, "candidate").await?;
                if !p.within(now(), REVIEW_SECS) {
                    return Err(stale());
                }
                // Only the legacy archival operation has these physical CHECKs.
                // A transient U3 session never inserts p4_input or p4_archive.
                if p.dialogue.is_some() { return Err(invalid()); }
                if p.sources.len() > 32 || p.wire()?.len() > 8192 ||
                    p.manifest()?.len() > 32768 || raw.len() > 32768 || body.len()>32768 {
                    return Err(fail("core_storage_format"));
                }
                check_text(p, raw, body)?;
            }
            Self::Remove(id, head) | Self::Edit(id, head, _) | Self::Purge(id, head, _) => {
                let state: Option<String> =
                    sqlx::query_scalar("SELECT state FROM p4_hypothesis WHERE id=? AND head=?")
                        .bind(id)
                        .bind(head)
                        .fetch_optional(&mut *c)
                        .await
                        .map_err(sql_fail)?;
                if state.is_none()
                    || (!matches!(self, Self::Remove(..)) && state.as_deref() != Some("current"))
                {
                    return Err(stale());
                }
                if let Self::Edit(_, _, text) = self {
                    let (packet, raw) = archive(c, id).await?;
                    check_text(&packet, &raw, text)?;
                }
                if let Self::Purge(_, _, rev) = self {
                    let n:i64=sqlx::query_scalar("SELECT count(*) FROM p4_revision r JOIN p4_text t ON t.revision=r.id WHERE r.id=? AND r.hypothesis=? AND r.id<>?").bind(rev).bind(id).bind(head).fetch_one(c).await.map_err(sql_fail)?;
                    if n != 1 {
                        return Err(stale());
                    }
                }
            }
            Self::ClearAudit(id, outcome, expiry) => {
                // The owner verifies the graph first. Accept only terminal rows
                // with no live references. Unknown delivery is never a decision.
                let eligible:i64=sqlx::query_scalar(
                    "SELECT count(*) FROM p4_attempt a
                     WHERE a.id=? AND a.outcome=? AND a.expiry=? AND a.retries=0
                     AND a.outcome IN ('failed','cancelled','stale','invalid','insufficient','none','rejected','expired','removed')
                     AND unixepoch() >= max(a.consumed,coalesce(a.generated,0),coalesce(a.closed,0))
                     AND unixepoch() < a.expiry
                     AND NOT EXISTS(SELECT 1 FROM p4_input WHERE attempt=a.id)
                     AND NOT EXISTS(SELECT 1 FROM p4_adoption WHERE attempt=a.id)
                     AND NOT EXISTS(SELECT 1 FROM p4_hypothesis WHERE attempt=a.id)"
                ).bind(id).bind(outcome).bind(expiry).fetch_one(c).await.map_err(sql_fail)?;
                if eligible != 1 {
                    return Err(stale());
                }
            }
            Self::Expire(ids) => {
                if ids.is_empty() || ids != &abandoned(c).await? {
                    return Err(stale());
                }
            }
            Self::Cleanup(ids) | Self::CleanupFailure(ids, _) => {
                if ids.is_empty() || ids != &due(c).await? {
                    return Err(stale());
                }
            }
        }
        Ok(())
    }
    pub(in super::super) async fn write(
        &self,
        c: &mut SqliteConnection,
    ) -> Result<(), MigrationError> {
        let t = now();
        match self {
            Self::Consume(p) => {
                sqlx::query("INSERT INTO p4_attempt(id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,evaluator,safety,output_version,prepared,consumed,outcome,expiry) VALUES(?,?,?,?,?,'gemini',?,'zh-TW',1,?,?,?,1,?,?,?,'uncertain',?)")
 .bind(&p.attempt).bind(&p.consent).bind(&p.packet).bind(p.digest()?).bind(&p.purpose).bind(&p.model).bind(p.protocol()).bind(p.protocol()).bind(p.protocol()).bind(p.protocol()).bind(p.prepared).bind(t).bind(t+TTL).execute(c).await.map_err(sql_fail)?;
            }
            Self::Settle(p, outcome) => {
                if outcome == "candidate" {
                    sqlx::query("UPDATE p4_attempt SET outcome='candidate',generated=? WHERE id=?")
                        .bind(t)
                        .bind(&p.attempt)
                        .execute(c)
                        .await
                        .map_err(sql_fail)?;
                } else {
                    sqlx::query("UPDATE p4_attempt SET outcome=? WHERE id=?")
                        .bind(outcome)
                        .bind(&p.attempt)
                        .execute(c)
                        .await
                        .map_err(sql_fail)?;
                }
            }
            Self::Accept(p, raw, body) => {
                let edited = check_text(p, raw, body)?;
                let id = random_id("")?;
                let rev = random_id("")?;
                sqlx::query("UPDATE p4_attempt SET outcome='accepted',expiry=NULL WHERE id=?")
                    .bind(&p.attempt)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("INSERT INTO p4_hypothesis VALUES(?,?,?,'current',NULL,NULL)")
                    .bind(&id)
                    .bind(&p.attempt)
                    .bind(&rev)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                revision(c, &id, &rev, None, body, t, edited).await?;
                sqlx::query("INSERT INTO p4_archive VALUES(?,?,?,?)")
                    .bind(&id)
                    .bind(p.wire()?.into_bytes())
                    .bind(p.manifest()?.into_bytes())
                    .bind(raw.as_bytes())
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                let reply = Reply::parse(p, raw)?;
                let reading = reply.reading()?;
                for (i, s) in p.sources.iter().enumerate() {
                    sqlx::query("INSERT INTO p4_input VALUES(?,?,?,?,?,?,'user',?,?)")
                        .bind(&p.attempt)
                        .bind(i as i64 + 1)
                        .bind(s.kind())
                        .bind(&s.pin.id)
                        .bind(&s.pin.revision)
                        .bind(sha256_hex(s.body.as_bytes()))
                        .bind(reading.citations[i].role == "support")
                        .bind(reading.citations[i].role == "counter")
                        .execute(&mut *c)
                        .await
                        .map_err(sql_fail)?;
                }
            }
            Self::Edit(id, head, body) => {
                let rev = random_id("")?;
                revision(c, id, &rev, Some(head), body, t, true).await?;
                sqlx::query("UPDATE p4_hypothesis SET head=? WHERE id=?")
                    .bind(&rev)
                    .bind(id)
                    .execute(c)
                    .await
                    .map_err(sql_fail)?;
            }
            Self::Purge(id, _, rev) => {
                sqlx::query("DELETE FROM p4_text WHERE revision=?")
                    .bind(rev)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                event(c, id, rev, "purge", t).await?;
            }
            Self::Remove(id, _) => {
                let a: String = sqlx::query_scalar("SELECT attempt FROM p4_hypothesis WHERE id=?")
                    .bind(id)
                    .fetch_one(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("DELETE FROM p4_hypothesis WHERE id=?")
                    .bind(id)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("DELETE FROM p4_input WHERE attempt=?")
                    .bind(&a)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("UPDATE p4_attempt SET outcome='removed',closed=?,expiry=? WHERE id=?")
                    .bind(t)
                    .bind(t + TTL)
                    .bind(&a)
                    .execute(c)
                    .await
                    .map_err(sql_fail)?;
            }
            Self::Expire(ids) => {
                for id in ids {
                    if sqlx::query("UPDATE p4_attempt SET outcome='expired' WHERE id=? AND outcome='candidate'").bind(id).execute(&mut *c).await.map_err(sql_fail)?.rows_affected()!=1{return Err(stale())}
                }
            }
            Self::CleanupFailure(ids, reason) => {
                for id in ids {
                    if sqlx::query("UPDATE p4_attempt SET retries=retries+1,cleanup_error=? WHERE id=? AND expiry<=?").bind(reason).bind(id).bind(t).execute(&mut *c).await.map_err(sql_fail)?.rows_affected()!=1{return Err(stale())}
                }
            }
            Self::ClearAudit(id,outcome,expiry) => {
                if sqlx::query("DELETE FROM p4_attempt WHERE id=? AND outcome=? AND expiry=? AND expiry>unixepoch()")
                    .bind(id).bind(outcome).bind(expiry).execute(c).await.map_err(sql_fail)?.rows_affected()!=1 {
                    return Err(stale());
                }
            }
            Self::Cleanup(ids) => {
                for id in ids {
                    if sqlx::query("DELETE FROM p4_attempt WHERE id=? AND expiry<=?")
                        .bind(id)
                        .bind(t)
                        .execute(&mut *c)
                        .await
                        .map_err(sql_fail)?
                        .rows_affected()
                        != 1
                    {
                        return Err(stale());
                    }
                }
            }
        }
        Ok(())
    }
}
pub(super) async fn attempt(
    c: &mut SqliteConnection,
    p: &Packet,
    status: &str,
) -> Result<(), MigrationError> {
    let n:i64=sqlx::query_scalar("SELECT count(*) FROM p4_attempt WHERE id=? AND packet=? AND consent=? AND digest=? AND outcome=? AND expiry>? AND purpose=? AND harness=? AND prompt=harness AND evaluator=harness AND output_version=harness AND safety=1")
 .bind(&p.attempt).bind(&p.packet).bind(&p.consent).bind(p.digest()?).bind(status).bind(now()).bind(&p.purpose).bind(p.protocol()).fetch_one(c).await.map_err(sql_fail)?;
    if n != 1 {
        return Err(stale());
    }
    Ok(())
}
fn check_text(p: &Packet, raw: &str, body: &str) -> Result<bool, MigrationError> {
    let reply = Reply::parse(p, raw)?;
    let reading = reply.reading()?;
    let citations = &reading.citations;
    if !text(body) || citations.iter().any(|v| body.contains(&v.quote)) {
        return Err(invalid());
    }
    Ok(reading.hypothesis != body)
}
async fn revision(
    c: &mut SqliteConnection,
    id: &str,
    rev: &str,
    previous: Option<&str>,
    body: &str,
    t: i64,
    edited: bool,
) -> Result<(), MigrationError> {
    let author = if edited { "user_edited" } else { "ai_accepted" };
    sqlx::query(
        "INSERT INTO p4_revision SELECT ?,?,count(*)+1,?,?,?,? FROM p4_revision WHERE hypothesis=?",
    )
    .bind(rev)
    .bind(id)
    .bind(previous)
    .bind(author)
    .bind(t)
    .bind(sha256_hex(body.as_bytes()))
    .bind(id)
    .execute(&mut *c)
    .await
    .map_err(sql_fail)?;
    sqlx::query("INSERT INTO p4_text VALUES(?,?)")
        .bind(rev)
        .bind(body)
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    event(
        c,
        id,
        rev,
        if previous.is_some() {
            "revise"
        } else if edited {
            "edit_accept"
        } else {
            "accept"
        },
        t,
    )
    .await
}
async fn event(
    c: &mut SqliteConnection,
    id: &str,
    rev: &str,
    action: &str,
    t: i64,
) -> Result<(), MigrationError> {
    sqlx::query(
        "INSERT INTO p4_event SELECT ?,count(*)+1,?,?,?,? FROM p4_event WHERE hypothesis=?",
    )
    .bind(id)
    .bind(rev)
    .bind(action)
    .bind(if action == "invalidate" {
        "system"
    } else {
        "user"
    })
    .bind(t)
    .bind(id)
    .execute(c)
    .await
    .map_err(sql_fail)?;
    Ok(())
}
pub(super) async fn abandoned(c: &mut SqliteConnection) -> Result<Vec<String>, MigrationError> {
    sqlx::query_scalar(
        "SELECT id FROM p4_attempt WHERE outcome='candidate' ORDER BY expiry,id LIMIT 32",
    )
    .fetch_all(c)
    .await
    .map_err(sql_fail)
}
pub(super) async fn due(c: &mut SqliteConnection) -> Result<Vec<String>, MigrationError> {
    sqlx::query_scalar("SELECT id FROM p4_attempt WHERE expiry<=? ORDER BY expiry,id LIMIT 32")
        .bind(now())
        .fetch_all(c)
        .await
        .map_err(sql_fail)
}
pub(in super::super) async fn invalidate(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    // Re-evaluate in the very same transaction as source lifecycle writes.
    let affected:Vec<(String,String,String)>=sqlx::query_as(
        "SELECT h.id,h.head, CASE
          WHEN max((i.kind='moment' AND s.lifecycle_state IS NOT 'active') OR
                   (i.kind='answer' AND a.id IS NULL)) THEN 'deleted'
          WHEN max(coalesce(f.skipped,0)) THEN 'ineligible'
          ELSE 'corrected' END
         FROM p4_hypothesis h JOIN p4_input i ON i.attempt=h.attempt
         LEFT JOIN source_heads s ON i.kind='moment' AND s.id=i.target
         LEFT JOIN core_moment_flags f ON f.source=s.id
         LEFT JOIN core_records a ON i.kind='answer' AND a.id=i.target AND a.kind='answer'
           AND EXISTS (SELECT 1 FROM core_revisions r WHERE r.id=a.head AND r.state='reviewed')
         WHERE h.state='current' AND (
          (i.kind='moment' AND (s.current_revision_id IS NOT i.revision OR s.lifecycle_state IS NOT 'active' OR f.skipped=1))
          OR (i.kind='answer' AND a.head IS NOT i.revision))
         GROUP BY h.id,h.head")
        .fetch_all(&mut *c).await.map_err(sql_fail)?;
    for (id, head, reason) in affected {
        let t = now();
        sqlx::query("DELETE FROM p4_archive WHERE hypothesis=?")
            .bind(&id)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        sqlx::query("DELETE FROM p4_text WHERE revision IN (SELECT id FROM p4_revision WHERE hypothesis=? AND id<>?)").bind(&id).bind(&head).execute(&mut *c).await.map_err(sql_fail)?;
        sqlx::query(
            "UPDATE p4_hypothesis SET state='invalidated',invalidated=?,reason=? WHERE id=?",
        )
        .bind(t)
        .bind(reason)
        .bind(&id)
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
        event(c, &id, &head, "invalidate", t).await?;
    }
    Ok(())
}
fn utf8(v: Vec<u8>) -> Result<String, MigrationError> {
    String::from_utf8(v).map_err(|_| invalid())
}
pub(super) async fn archive(
    c: &mut SqliteConnection,
    id: &str,
) -> Result<(Packet, String), MigrationError> {
    let row: (Vec<u8>, Vec<u8>, Vec<u8>) =
        sqlx::query_as("SELECT wire,manifest,original FROM p4_archive WHERE hypothesis=?")
            .bind(id)
            .fetch_one(&mut *c)
            .await
            .map_err(sql_fail)?;
    let manifest = utf8(row.1)?;
    let v: Value = serde_json::from_str(&manifest).map_err(|_| invalid())?;
    let p: Packet = serde_json::from_value(v["packet"].clone()).map_err(|_| invalid())?;
    p.live(c, false).await?;
    if p.wire()?.as_bytes() != row.0 || p.manifest()? != manifest {
        return Err(invalid());
    }
    Ok((p, utf8(row.2)?))
}
pub(in super::super) async fn verify(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    // Unlinked attempts have no content, and unused purposes fail closed in this slice.
    for q in [
 "SELECT count(*) FROM p4_attempt a LEFT JOIN p4_adoption d ON d.attempt=a.id WHERE (a.outcome='adopted')<>(d.revision IS NOT NULL) OR d.adopted<a.generated",
 "SELECT count(*) FROM p4_adoption d JOIN a_understanding_revisions r ON r.id=d.revision WHERE r.author NOT IN ('adopted_ai','assisted') OR
   (SELECT count(*) FROM p4_input WHERE attempt=d.attempt)<2 OR
   (SELECT max(ordinal) FROM p4_input WHERE attempt=d.attempt)<>(SELECT count(*) FROM p4_input WHERE attempt=d.attempt) OR
   NOT EXISTS(SELECT 1 FROM p4_input WHERE attempt=d.attempt AND kind='moment') OR
   EXISTS(SELECT 1 FROM p4_input i WHERE i.attempt=d.attempt AND i.kind='moment'
      AND EXISTS(SELECT 1 FROM source_heads WHERE id=i.target AND lifecycle_state='active')
      AND NOT EXISTS(SELECT 1 FROM a_understanding_revision_sources s WHERE s.understanding_revision_id=d.revision AND s.source_id=i.target AND s.source_revision_id=i.revision))",
 "SELECT count(*) FROM p4_attempt WHERE (retries=0)<>(cleanup_error IS NULL) OR (expiry IS NULL AND retries<>0) OR id=packet OR packet=consent OR consent=id",
 "SELECT count(*) FROM p4_input i LEFT JOIN p4_hypothesis h ON i.attempt=h.attempt
    JOIN p4_attempt a ON a.id=i.attempt
    WHERE (a.outcome<>'adopted' AND (h.id IS NULL OR i.kind NOT IN ('moment','answer'))) OR i.ordinal>32 OR i.author<>'user'
       OR (a.outcome='adopted' AND (i.kind NOT IN ('moment','view') OR i.supports+i.counters<>0))
       OR i.supports+i.counters>1
       OR (a.purpose='tension_review' AND (i.kind<>'moment' OR i.ordinal>2 OR i.supports<>(i.ordinal=1) OR i.counters<>(i.ordinal=2)))",
 "SELECT count(*) FROM p4_attempt a JOIN p4_hypothesis h ON h.attempt=a.id
    WHERE a.purpose IN ('recurrence_review','change_review') AND (
    (SELECT count(*) FROM p4_input WHERE attempt=a.id AND kind='moment')<3 OR
    (SELECT count(*) FROM p4_input WHERE attempt=a.id AND kind='answer' AND supports+counters=1)<2 OR
    (SELECT count(*) FROM p4_input WHERE attempt=a.id AND kind='moment' AND supports=1)<2 OR
    (SELECT max(ordinal) FROM p4_input WHERE attempt=a.id)<>(SELECT count(*) FROM p4_input WHERE attempt=a.id))",
 "SELECT count(*) FROM p4_attempt a LEFT JOIN p4_hypothesis h ON h.attempt=a.id WHERE (a.outcome='accepted')<>(h.id IS NOT NULL) OR a.purpose NOT IN ('tension_review','perspective_question','recurrence_review','change_review','view_draft') OR (a.purpose='perspective_question' AND a.outcome IN ('accepted','adopted','removed')) OR a.model<>'gemini-3.1-flash-lite' OR a.locale<>'zh-TW' OR a.safety<>1 OR a.prompt<>a.harness OR a.evaluator<>a.harness OR a.output_version<>a.harness
 OR NOT (a.harness=1 OR (a.harness IN (2,3,4,5) AND a.purpose IN ('tension_review','perspective_question') AND a.outcome NOT IN ('accepted','adopted','removed'))) OR a.prepared<=0 OR a.generated IS NOT NULL AND a.outcome NOT IN ('candidate','accepted','adopted','expired','stale','rejected','cancelled','removed') OR (a.outcome IN ('removed','rejected','expired') AND a.generated IS NULL)",
 "SELECT count(*) FROM p4_hypothesis h WHERE NOT EXISTS(SELECT 1 FROM p4_input i WHERE i.attempt=h.attempt AND i.ordinal=2) OR (h.state='current')<>EXISTS(SELECT 1 FROM p4_archive a WHERE a.hypothesis=h.id) OR NOT EXISTS(SELECT 1 FROM p4_text t WHERE t.revision=h.head)",
 "SELECT count(*) FROM p4_revision r JOIN p4_hypothesis h ON h.id=r.hypothesis LEFT JOIN p4_text t ON t.revision=r.id WHERE (t.revision IS NOT NULL)<>(h.head=r.id OR (h.state='current' AND NOT EXISTS(SELECT 1 FROM p4_event e WHERE e.revision=r.id AND e.action='purge'))) OR r.seq>1 AND NOT EXISTS(SELECT 1 FROM p4_revision b WHERE b.id=r.previous AND b.seq+1=r.seq AND b.reviewed<=r.reviewed)",
 "SELECT count(*) FROM p4_event e JOIN p4_hypothesis h ON h.id=e.hypothesis JOIN p4_revision r ON r.id=e.revision WHERE e.happened<r.reviewed OR (e.action='invalidate' AND (h.head<>e.revision OR h.invalidated IS NOT e.happened)) OR (e.action='purge' AND r.id=h.head) OR (e.seq>1 AND NOT EXISTS(SELECT 1 FROM p4_event b WHERE b.hypothesis=h.id AND b.seq+1=e.seq AND b.happened<=e.happened AND b.action<>'invalidate'))",
 "SELECT count(*) FROM p4_revision r JOIN p4_hypothesis h ON r.hypothesis=h.id JOIN p4_attempt a ON a.id=h.attempt WHERE r.reviewed<a.generated OR (r.id=h.head)<>(r.seq=(SELECT max(seq) FROM p4_revision WHERE hypothesis=h.id)) OR (SELECT count(*) FROM p4_event e WHERE e.revision=r.id AND e.action IN ('accept','edit_accept','revise'))<>1 OR NOT EXISTS (SELECT 1 FROM p4_event e WHERE e.revision=r.id AND e.happened=r.reviewed AND e.action=CASE WHEN r.seq>1 THEN 'revise' WHEN r.author='ai_accepted' THEN 'accept' ELSE 'edit_accept' END)"
 ]{if count(c,q).await?!=0{return Err(invalid())}}
    // An adopted draft has no archive. Check its ordered historical pins
    // against their exact revisions while those exist. Missing, removed
    // content must never be replaced with the current version.
    for row in sqlx::query(
        "SELECT i.kind,i.target,i.revision,i.digest,
                coalesce(m.source_id,v.understanding_id,a.record),
                coalesce(m.authorship,v.author,a.author),
                coalesce(mt.content,vt.body,at.text)
         FROM p4_input i
         LEFT JOIN source_revisions m ON i.kind='moment' AND m.id=i.revision
         LEFT JOIN source_revision_content mt ON mt.revision_id=m.id
         LEFT JOIN a_understanding_revisions v ON i.kind='view' AND v.id=i.revision
         LEFT JOIN a_understanding_revision_content vt ON vt.revision_id=v.id
         LEFT JOIN core_revisions a ON i.kind='answer' AND a.id=i.revision
         LEFT JOIN core_record_text at ON at.revision=a.id",
    )
    .fetch_all(&mut *c)
    .await
    .map_err(sql_fail)?
    {
        let rev: &str = row.get(2);
        let valid = match row.get::<&str, _>(0) {
            "moment" => {
                id_ok(row.get(1), "a-moment-")
                    && rev.strip_prefix("v5sr_").is_some_and(|id| {
                        id.len() == 64
                            && id
                                .bytes()
                                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
                    })
            }
            "view" => id_ok(row.get(1), "u_") && id_ok(rev, "ur_"),
            "answer" => id_ok(row.get(1), "cr_") && id_ok(rev, "ar_"),
            _ => false,
        };
        let target: Option<&str> = row.get(4);
        let author: Option<&str> = row.get(5);
        let body: Option<&str> = row.get(6);
        if !valid
            || target.is_some_and(|id| id != row.get::<&str, _>(1))
            || author.is_some_and(|a| a != "user")
            || body.is_some_and(|body| sha256_hex(body.as_bytes()) != row.get::<&str, _>(3))
        {
            return Err(invalid());
        }
    }
    for row in sqlx::query("SELECT id,packet,consent FROM p4_attempt UNION ALL SELECT id,head,attempt FROM p4_hypothesis").fetch_all(&mut *c).await.map_err(sql_fail)?{
 for i in 0..3{if !id_ok(row.get(i),""){return Err(invalid())}}
 }
    for row in sqlx::query(
        "SELECT r.id,r.digest,t.body FROM p4_revision r LEFT JOIN p4_text t ON r.id=t.revision",
    )
    .fetch_all(&mut *c)
    .await
    .map_err(sql_fail)?
    {
        if !id_ok(row.get(0), "") {
            return Err(invalid());
        }
        if let Some(body) = row.get::<Option<String>, _>(2) {
            if !text(&body) || sha256_hex(body.as_bytes()) != row.get::<String, _>(1) {
                return Err(invalid());
            }
        }
    }
    for row in sqlx::query("SELECT h.id,h.attempt,h.state,a.digest,a.packet,a.consent,a.prepared,a.purpose FROM p4_hypothesis h JOIN p4_attempt a ON a.id=h.attempt").fetch_all(&mut *c).await.map_err(sql_fail)?{
 let id:&str=row.get(0);
 let status:&str=row.get(2);
 let n:i64=sqlx::query_scalar("SELECT count(*) FROM p4_event WHERE hypothesis=? AND action='invalidate'").bind(id).fetch_one(&mut *c).await.map_err(sql_fail)?;
 if n!=i64::from(status=="invalidated"){return Err(invalid())}
 if status=="invalidated"{continue}
 let (p,raw)=archive(c,id).await?;
 if p.purpose!=row.get::<String,_>(7)||p.attempt!=row.get::<String,_>(1)||p.digest()?!=row.get::<String,_>(3)||p.packet!=row.get::<String,_>(4)||p.consent!=row.get::<String,_>(5)||p.prepared!=row.get::<i64,_>(6){return Err(invalid())}
 let response=Reply::parse(&p,&raw)?;
 let reading=response.reading()?;
 let rows=sqlx::query("SELECT ordinal,kind,target,revision,digest,supports,counters FROM p4_input WHERE attempt=? ORDER BY ordinal")
     .bind(&p.attempt).fetch_all(&mut *c).await.map_err(sql_fail)?;
 if rows.len()!=p.sources.len(){return Err(invalid())}
 for (i,(source,input)) in p.sources.iter().zip(&rows).enumerate(){
    let role=&reading.citations[i].role;
    if input.get::<i64,_>(0)!=i as i64+1 || input.get::<&str,_>(1)!=source.kind()
    || input.get::<&str,_>(2)!=source.pin.id || input.get::<&str,_>(3)!=source.pin.revision
    || input.get::<String,_>(4)!=sha256_hex(source.body.as_bytes())
    || input.get::<bool,_>(5)!=(role=="support") || input.get::<bool,_>(6)!=(role=="counter") {return Err(invalid())}
 }
 for r in sqlx::query("SELECT r.seq,r.author,t.body FROM p4_text t JOIN p4_revision r ON t.revision=r.id WHERE r.hypothesis=?").bind(id).fetch_all(&mut *c).await.map_err(sql_fail)?{
 let edited=check_text(&p,&raw,r.get(2))?;
 if r.get::<i64,_>(0)==1 && edited!=(r.get::<String,_>(1)=="user_edited"){return Err(invalid())}
 }
 }
    Ok(())
}
