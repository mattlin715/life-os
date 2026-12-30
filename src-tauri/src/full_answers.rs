//! Exact answer head and displayed dependency impact must survive both preview and Tx E.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Edit {
    Correct { body: String },
    Delete {},
    Purge { revision: String },
}
#[derive(Serialize)]
struct Scope {
    record: String,
    head: String,
    question: String,
    source: String,
    current: String,
    versions: Vec<String>,
    older: Vec<Value>,
    derived: Vec<String>,
    links: Vec<(String, i64)>,
    comparisons: Vec<(String, String)>,
}
impl Scope {
    fn digest(&self) -> Result<String, MigrationError> {
        Ok(sha256_hex(
            &serde_json::to_vec(self).map_err(|_| fail("core_answer_scope"))?,
        ))
    }
}
fn stale() -> MigrationError {
    fail("core_stale_answer")
}
async fn scope(c: &mut SqliteConnection, id: &str) -> Result<Scope, MigrationError> {
    let (record,question,source,current):(String,String,String,String)=sqlx::query_as("SELECT a.id,q.parent_revision,m.source_revision,h.current_revision_id FROM core_records a JOIN core_revisions r ON r.id=a.head JOIN core_inputs m ON m.revision=r.id AND m.role='moment' JOIN source_revisions s ON s.id=m.source_revision JOIN source_heads h ON h.id=s.source_id JOIN core_inputs q ON q.revision=r.id AND q.role='question' WHERE a.kind='answer' AND a.head=? AND r.state='reviewed'").bind(id).fetch_optional(&mut *c).await.map_err(sql_fail)?.ok_or_else(stale)?;
    let versions = sqlx::query_scalar("SELECT id FROM core_revisions WHERE record=? ORDER BY id")
        .bind(&record)
        .fetch_all(&mut *c)
        .await
        .map_err(sql_fail)?;
    let older=sqlx::query_as::<_,(String,String,String)>("SELECT r.id,r.reviewed_at,t.text FROM core_revisions r JOIN core_record_text t ON t.revision=r.id WHERE r.record=? AND r.id<>? AND r.state='reviewed' ORDER BY r.reviewed_at DESC,r.rowid DESC").bind(&record).bind(id).fetch_all(&mut *c).await.map_err(sql_fail)?.into_iter().map(|(id,at,text)|json!({"id":id,"at":at,"text":text})).collect();
    let derived:Vec<String>=sqlx::query_scalar("SELECT DISTINCT x.id FROM core_revisions x JOIN core_inputs i ON i.revision=x.id JOIN core_revisions parent ON parent.id=i.parent_revision WHERE parent.record=? AND x.state='reviewed' AND x.author='ai' ORDER BY x.id").bind(&record).fetch_all(&mut *c).await.map_err(sql_fail)?;
    let comparisons=sqlx::query_as("SELECT h.id,h.head FROM p4_hypothesis h JOIN p4_input i ON h.attempt=i.attempt WHERE h.state='current' AND i.kind='answer' AND i.revision=? ORDER BY h.id")
        .bind(id).fetch_all(&mut *c).await.map_err(sql_fail)?;
    let links=sqlx::query_as("SELECT revision,ordinal FROM core_view_links WHERE record_revision=? OR record_revision IN (SELECT id FROM core_revisions WHERE record=?) OR record_revision IN (SELECT revision FROM core_inputs WHERE parent_revision IN (SELECT id FROM core_revisions WHERE record=?)) ORDER BY revision,ordinal").bind(&question).bind(&record).bind(&record).fetch_all(c).await.map_err(sql_fail)?;
    Ok(Scope {
        record,
        head: id.into(),
        question,
        source,
        current,
        versions,
        older,
        derived,
        links,
        comparisons,
    })
}
pub(super) async fn impact(c: &mut SqliteConnection, id: &str) -> Result<Value, MigrationError> {
    let s = scope(c, id).await?;
    Ok(
        json!({"older":s.older,"proof":s.digest()?,"versions":s.versions.len(),"references":s.derived.len(),"links":s.links.len(),"comparisons":s.comparisons.len()}),
    )
}
impl Edit {
    pub(super) fn kind(&self) -> &'static str {
        match self {
            Self::Correct { .. } => "record_correct",
            Self::Delete {} => "record_delete",
            Self::Purge { .. } => "revision_purge",
        }
    }
    pub(super) async fn check(
        &self,
        c: &mut SqliteConnection,
        id: &str,
        proof: &str,
    ) -> Result<(), MigrationError> {
        let s = scope(c, id).await?;
        if s.digest()? != proof {
            return Err(stale());
        }
        if let Self::Purge { revision } = self {
            if !s.older.iter().any(|row| row["id"] == revision.as_str()) {
                return Err(stale());
            }
            let n:i64=sqlx::query_scalar("SELECT (SELECT count(*) FROM core_view_links WHERE record_revision=?)+(SELECT count(*) FROM core_inputs i JOIN core_revisions r ON r.id=i.revision WHERE i.parent_revision=? AND r.state='reviewed')").bind(revision).bind(revision).fetch_one(&mut *c).await.map_err(sql_fail)?;
            if n != 0 {
                return Err(stale());
            }
        }
        if let Self::Correct { body } = self {
            if s.source != s.current || !text_ok(body, 32768) {
                return Err(stale());
            }
            let original: String =
                sqlx::query_scalar("SELECT text FROM core_record_text WHERE revision=?")
                    .bind(id)
                    .fetch_one(c)
                    .await
                    .map_err(sql_fail)?;
            if body == &original {
                return Err(fail("core_unchanged_answer"));
            }
        }
        Ok(())
    }
    pub(super) async fn write(
        &self,
        c: &mut SqliteConnection,
        id: &str,
        proof: &str,
        at: &str,
    ) -> Result<(), MigrationError> {
        self.check(c, id, proof).await?;
        let s = scope(c, id).await?;
        let mut purge = s.derived;
        match self {
            Self::Purge { revision } => purge = vec![revision.clone()],
            Self::Delete {} => {
                purge.extend(s.versions);
                purge.push(s.question);
            }
            Self::Correct { body } => {
                let next = random_id("ar_")?;
                ledger::mark(c, id, "superseded").await?;
                ledger::confirm(c, &s.source, "answer", &next, body).await?;
                ledger::mark(c, &next, "corrected").await?;
                sqlx::query("INSERT INTO core_revisions VALUES(?,?,?,'user',NULL,?,'reviewed')")
                    .bind(&next)
                    .bind(&s.record)
                    .bind(id)
                    .bind(at)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("INSERT INTO core_record_text VALUES(?,?)")
                    .bind(&next)
                    .bind(body)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
                sqlx::query("INSERT INTO core_inputs SELECT ?,ordinal,role,source_revision,parent_revision,state FROM core_inputs WHERE revision=?").bind(&next).bind(id).execute(&mut *c).await.map_err(sql_fail)?;
                if sqlx::query("UPDATE core_records SET head=? WHERE id=? AND head=?")
                    .bind(&next)
                    .bind(&s.record)
                    .bind(id)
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
        for rev in purge {
            ledger::mark(
                c,
                &rev,
                if matches!(self, Self::Purge { .. }) {
                    "purged"
                } else if matches!(self, Self::Delete {}) {
                    "deleted"
                } else {
                    "invalidated"
                },
            )
            .await?;
            sqlx::query("UPDATE core_view_links SET state='removed',record_revision=NULL WHERE record_revision=?").bind(&rev).execute(&mut *c).await.map_err(sql_fail)?;
            sqlx::query("DELETE FROM core_record_text WHERE revision=?")
                .bind(&rev)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            sqlx::query("UPDATE core_revisions SET state='invalidated' WHERE id=?")
                .bind(&rev)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
        }
        Ok(())
    }
}
