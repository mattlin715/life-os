//! Explicit, local, version-bound classification. Never infer from prose.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Term {
    facet: String,
    term: String,
    counterpart: String,
}
fn invalid() -> MigrationError {
    fail("core_filter_refused")
}
fn word(s: &str) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.chars().count() <= 40
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
fn validate(terms: &[Term]) -> Result<(), MigrationError> {
    let mut seen = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for t in terms {
        let pair = t.facet == "value_conflict";
        if !(pair || matches!(t.facet.as_str(), "theme" | "emotion" | "relationship"))
            || !word(&t.term)
            || (if pair {
                !word(&t.counterpart) || t.term == t.counterpart
            } else {
                !t.counterpart.is_empty()
            })
        {
            return Err(invalid());
        }
        let mut key = t.clone();
        if pair && key.term > key.counterpart {
            std::mem::swap(&mut key.term, &mut key.counterpart)
        }
        let n = counts.entry(&t.facet).or_insert(0);
        *n += 1;
        if *n > 8 || !seen.insert(key) {
            return Err(invalid());
        }
    }
    Ok(())
}
pub(super) async fn generation(
    c: &mut SqliteConnection,
    id: &str,
    rev: &str,
    terms: &[Term],
) -> Result<i64, MigrationError> {
    validate(terms)?;
    sqlx::query_scalar("SELECT coalesce(f.generation,0) FROM source_heads h LEFT JOIN core_filter_sets f ON f.source_revision=h.current_revision_id WHERE h.id=? AND h.current_revision_id=? AND h.lifecycle_state='active'")
    .bind(id).bind(rev).fetch_optional(c).await.map_err(sql_fail)?.ok_or_else(invalid)
}
pub(super) async fn write(
    c: &mut SqliteConnection,
    rev: &str,
    g: i64,
    terms: &[Term],
) -> Result<(), MigrationError> {
    if sqlx::query("INSERT INTO core_filter_sets VALUES(?,?) ON CONFLICT(source_revision) DO UPDATE SET generation=excluded.generation WHERE core_filter_sets.generation=?").bind(rev).bind(g+1).bind(g).execute(&mut *c).await.map_err(sql_fail)?.rows_affected()!=1 {return Err(invalid())}
    sqlx::query("DELETE FROM core_filter_terms WHERE source_revision=?")
        .bind(rev)
        .execute(&mut *c)
        .await
        .map_err(sql_fail)?;
    let mut ord = BTreeMap::new();
    for t in terms {
        let n = ord.entry(&t.facet).or_insert(0i64);
        *n += 1;
        sqlx::query("INSERT INTO core_filter_terms VALUES(?,?,?,?,?)")
            .bind(rev)
            .bind(&t.facet)
            .bind(*n)
            .bind(&t.term)
            .bind(&t.counterpart)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
    }
    Ok(())
}
pub(super) async fn read(owner: &Owner, id: &str, rev: &str) -> Result<Value, MigrationError> {
    let mut c = owner.read_connection().await?;
    let g = generation(&mut c, id, rev, &[]).await?;
    let rows=sqlx::query_as::<_,(String,String,String)>("SELECT facet,term,counterpart FROM core_filter_terms WHERE source_revision=? ORDER BY facet,ordinal").bind(rev).fetch_all(&mut *c).await.map_err(sql_fail)?;
    Ok(json!({"generation":g,"terms":terms(rows)}))
}
/// Only expose the vocabulary of live, current revisions to the picker.
pub(super) async fn tags(owner: &Owner) -> Result<Value, MigrationError> {
    let mut c = owner.read_connection().await?;
    let rows = sqlx::query_as::<_, (String, String, String)>(
        "SELECT DISTINCT f.facet, f.term, f.counterpart FROM core_filter_terms f
         JOIN source_heads h ON h.current_revision_id=f.source_revision
         WHERE h.lifecycle_state='active' ORDER BY f.facet, f.term, f.counterpart",
    )
    .fetch_all(&mut *c)
    .await
    .map_err(sql_fail)?;
    Ok(json!(terms(rows)))
}
fn terms(rows: Vec<(String, String, String)>) -> Vec<Term> {
    rows
        .into_iter()
        .map(|(facet, term, counterpart)| Term {
            facet,
            term,
            counterpart,
        })
        .collect()
}
pub(super) async fn matching(owner: &Owner, terms: &[Term]) -> Result<Value, MigrationError> {
    if terms.is_empty() {
        return Err(invalid());
    }
    validate(terms)?;
    let mut c = owner.read_connection().await?;
    let mut result: Option<BTreeSet<String>> = None;
    for t in terms {
        let ids=sqlx::query_scalar::<_,String>("SELECT f.source_revision FROM core_filter_terms f JOIN source_heads h ON h.current_revision_id=f.source_revision WHERE h.lifecycle_state='active' AND f.facet=? AND ((f.term=? AND f.counterpart=?) OR (f.facet='value_conflict' AND f.term=? AND f.counterpart=?))")
        .bind(&t.facet).bind(&t.term).bind(&t.counterpart).bind(&t.counterpart).bind(&t.term).fetch_all(&mut *c).await.map_err(sql_fail)?.into_iter().collect::<BTreeSet<_>>();
        if let Some(set) = &mut result {
            set.retain(|id| ids.contains(id))
        } else {
            result = Some(ids)
        }
    }
    Ok(json!(result))
}
pub(super) async fn verify(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    if count(c,"SELECT count(*) FROM core_filter_sets f LEFT JOIN source_heads h ON h.current_revision_id=f.source_revision WHERE h.lifecycle_state IS NOT 'active' OR f.generation>9007199254740991").await?!=0{return Err(invalid())}
    let mut batches = BTreeMap::new();
    for (rev,facet,n,term,counterpart) in sqlx::query_as::<_,(String,String,i64,String,String)>("SELECT source_revision,facet,ordinal,term,counterpart FROM core_filter_terms ORDER BY source_revision,facet,ordinal").fetch_all(&mut *c).await.map_err(sql_fail)? {
        let group=batches.entry((rev,facet.clone())).or_insert_with(Vec::new);
        if n!=group.len() as i64+1{return Err(invalid())}
        group.push(Term{facet,term,counterpart});
    }
    for terms in batches.values() {
        validate(terms)?
    }
    Ok(())
}
