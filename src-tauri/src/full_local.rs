//! 15004-only local projections. No caller SQL, root or profile identifiers.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Change {
    SetFilterTerms {
        id: String,
        expected: String,
        generation: i64,
        terms: Vec<filters::Term>,
    },
    ReviewAnswer {
        id: String,
        proof: String,
        edit: answers::Edit,
    },
    SetPreferences {
        generation: i64,
        tone: i64,
        font: i64,
        locale: String,
        frequency: String,
        days: i64,
        expand_references: bool,
        last_review_day: Option<String>,
    },
    SetMomentFlags {
        id: String,
        expected: String,
        generation: i64,
        skipped: bool,
    },
    SetViewFlags {
        id: String,
        expected: String,
        generation: i64,
        paused: bool,
        reminder: Option<String>,
    },
}

impl Change {
    pub(super) fn binding(&self) -> (String, String, String) {
        let (kind, id) = match self {
            Self::SetFilterTerms { id, .. } => ("set_filter_terms", id.as_str()),
            Self::ReviewAnswer { id, edit, .. } => (edit.kind(), id.as_str()),
            Self::SetPreferences { .. } => ("set_preferences", ""),
            Self::SetMomentFlags { id, .. } => ("set_moment_flags", id.as_str()),
            Self::SetViewFlags { id, .. } => ("set_view_flags", id.as_str()),
        };
        (
            kind.into(),
            id.into(),
            sha256_hex(&serde_json::to_vec(self).expect("serializable local fields")),
        )
    }
    pub(super) async fn check(&self, c: &mut SqliteConnection) -> Result<(), MigrationError> {
        let stale = || fail("core_stale_settings");
        let (generation, actual) = match self {
            Self::SetFilterTerms {
                id,
                expected,
                generation,
                terms,
            } => (
                *generation,
                filters::generation(c, id, expected, terms).await?,
            ),
            Self::ReviewAnswer { id, proof, edit } => return edit.check(c, id, proof).await,
            Self::SetPreferences {
                generation,
                tone,
                font,
                locale,
                frequency,
                days,
                expand_references: _,
                last_review_day,
            } => {
                if !(0..=5).contains(tone)
                    || !(0..=2).contains(font)
                    || !matches!(locale.as_str(), "zh-TW" | "ja" | "en")
                    || !matches!(frequency.as_str(), "week" | "twoWeeks" | "month" | "off")
                    || !(1..=365).contains(days)
                    || last_review_day
                        .as_ref()
                        .is_some_and(|s| s.len() != 10 || !time_ok(&format!("{s}T12:00:00.000Z")))
                {
                    return Err(fail("core_bad_settings"));
                }
                (
                    *generation,
                    count(
                        c,
                        "SELECT COALESCE(MAX(generation),0) FROM core_preferences",
                    )
                    .await?,
                )
            }
            Self::SetMomentFlags {
                id,
                expected,
                generation,
                ..
            } => {
                let n:Option<i64>=sqlx::query_scalar("SELECT coalesce(f.generation,0) FROM source_heads s LEFT JOIN core_moment_flags f ON s.id=f.source WHERE s.id=? AND s.current_revision_id=? AND s.lifecycle_state='active'").bind(id).bind(expected).fetch_optional(c).await.map_err(sql_fail)?;
                (*generation, n.ok_or_else(stale)?)
            }
            Self::SetViewFlags {
                id,
                expected,
                generation,
                reminder,
                ..
            } => {
                if reminder.as_ref().is_some_and(|s| {
                    s.trim() != s || s.is_empty() || s.chars().count() > 280 || s.contains('\0')
                }) {
                    return Err(fail("core_bad_reminder"));
                }
                let n:Option<i64>=sqlx::query_scalar("SELECT coalesce(f.generation,0) FROM a_understanding_heads h LEFT JOIN core_view_flags f ON f.view=h.id WHERE h.id=? AND h.current_revision_id=?").bind(id).bind(expected).fetch_optional(c).await.map_err(sql_fail)?;
                (*generation, n.ok_or_else(stale)?)
            }
        };
        if generation != actual || !(0..9007199254740991).contains(&generation) {
            return Err(stale());
        }
        Ok(())
    }
    pub(super) async fn write(
        &self,
        c: &mut SqliteConnection,
        at: &str,
    ) -> Result<(), MigrationError> {
        self.check(c).await?;
        let result=match self {
            Self::SetFilterTerms{expected,generation,terms,..}=>return filters::write(c,expected,*generation,terms).await,
            Self::ReviewAnswer{id,proof,edit}=>return edit.write(c,id,proof,at).await,
            Self::SetPreferences{generation,tone,font,locale,frequency,days,expand_references,last_review_day}=>sqlx::query("INSERT INTO core_preferences VALUES(1,?,?,?,?,?,?,?,?) ON CONFLICT(singleton) DO UPDATE SET generation=excluded.generation,tone=excluded.tone,font=excluded.font,locale=excluded.locale,frequency=excluded.frequency,days=excluded.days,expand_references=excluded.expand_references,last_review_day=excluded.last_review_day WHERE core_preferences.generation=?")
                .bind(generation+1).bind(tone).bind(font).bind(locale).bind(frequency).bind(days).bind(expand_references).bind(last_review_day).bind(generation).execute(c).await,
            Self::SetMomentFlags{id,generation,skipped,..}=>sqlx::query("INSERT INTO core_moment_flags VALUES(?,?,?) ON CONFLICT(source) DO UPDATE SET generation=excluded.generation,skipped=excluded.skipped WHERE core_moment_flags.generation=?")
                .bind(id).bind(generation+1).bind(skipped).bind(generation).execute(c).await,
            Self::SetViewFlags{id,generation,paused,reminder,..}=>sqlx::query("INSERT INTO core_view_flags VALUES(?,?,?,?) ON CONFLICT(view) DO UPDATE SET generation=excluded.generation,paused=excluded.paused,reminder=excluded.reminder WHERE core_view_flags.generation=?")
                .bind(id).bind(generation+1).bind(paused).bind(reminder).bind(generation).execute(c).await,
        }.map_err(sql_fail)?;
        if result.rows_affected() != 1 {
            return Err(fail("core_stale_settings"));
        }
        Ok(())
    }
}

pub(super) async fn read(c: &mut SqliteConnection) -> Result<Value, MigrationError> {
    let pref = sqlx::query(
        "SELECT generation,tone,font,locale,frequency,days,last_review_day,expand_references FROM core_preferences",
    )
    .fetch_optional(&mut *c)
    .await
    .map_err(sql_fail)?;
    let mut result = json!({"preferences":null,"moments":{},"views":{}});
    result["dialogueEnabled"]=json!(compare::dialogue_enabled());
    result["comparisonEnabled"]=json!(compare::ENABLED);
    result["comparisonCount"]=json!(count(c,"SELECT count(*) FROM p4_hypothesis").await?);
    result["comparisonImpact"]=json!({});
    for row in sqlx::query("SELECT i.target,count(*) FROM p4_input i JOIN p4_hypothesis h ON i.attempt=h.attempt WHERE h.state='current' AND i.kind='moment' GROUP BY i.target")
        .fetch_all(&mut *c).await.map_err(sql_fail)? {
        result["comparisonImpact"][row.get::<&str,_>(0)] = json!(row.get::<i64,_>(1));
    }
    if let Some(p) = pref {
        result["preferences"] = json!({"expand_references":p.get::<bool,_>(7),"generation":p.get::<i64,_>(0),"tone":p.get::<i64,_>(1),"font":p.get::<i64,_>(2),"locale":p.get::<String,_>(3),"frequency":p.get::<String,_>(4),"days":p.get::<i64,_>(5),"last_review_day":p.get::<Option<String>,_>(6)});
    }
    for row in sqlx::query("SELECT source,generation,skipped FROM core_moment_flags")
        .fetch_all(&mut *c)
        .await
        .map_err(sql_fail)?
    {
        result["moments"][row.get::<String, _>(0)] =
            json!({"generation":row.get::<i64,_>(1),"skipped":row.get::<bool,_>(2)});
    }
    for row in sqlx::query("SELECT view,generation,paused,reminder FROM core_view_flags")
        .fetch_all(c)
        .await
        .map_err(sql_fail)?
    {
        result["views"][row.get::<String, _>(0)] = json!({"generation":row.get::<i64,_>(1),"paused":row.get::<bool,_>(2),"reminder":row.get::<Option<String>,_>(3)});
    }
    Ok(result)
}

pub(super) async fn verify(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    compare::verify(c).await?;
    ledger::verify(c).await?;
    filters::verify(c).await?;
    reflection::verify(c).await?;
    for q in [
        "SELECT count(*) FROM core_titles t LEFT JOIN source_revision_content c ON t.revision=c.revision_id WHERE c.revision_id IS NULL OR trim(t.title)='' OR trim(t.title)<>t.title",
        "SELECT count(*) FROM core_moment_flags f JOIN source_heads h ON h.id=f.source WHERE h.lifecycle_state<>'active'",
        "SELECT count(*) FROM core_view_flags WHERE reminder IS NOT NULL AND (trim(reminder)='' OR trim(reminder)<>reminder)",
        "SELECT count(*) FROM core_preferences WHERE last_review_day IS NOT NULL AND (length(last_review_day)<>10 OR date(last_review_day) IS NOT last_review_day)",
    ] {if count(c,q).await?!=0{return Err(fail("core_projection_mismatch"))}}
    Ok(())
}

pub(super) async fn title(
    c: &mut SqliteConnection,
    revision: &str,
) -> Result<Option<String>, MigrationError> {
    sqlx::query_scalar("SELECT title FROM core_titles WHERE revision=?")
        .bind(revision)
        .fetch_optional(c)
        .await
        .map_err(sql_fail)
}

pub(super) async fn manifest(c: &mut SqliteConnection) -> Result<String, MigrationError> {
    // Fixed schema names, including nullable values, in rowid order. Never persisted.
    let mut parts = String::new();
    for table in EXTRA_TABLES {
        let cols: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info(?) ORDER BY cid")
                .bind(table)
                .fetch_all(&mut *c)
                .await
                .map_err(sql_fail)?;
        if cols.is_empty() {
            return Err(fail("core_manifest_columns"));
        }
        let q = format!(
            "SELECT json_group_array(json_array({})) FROM (SELECT * FROM {table} ORDER BY rowid)",
            if *table=="p4_archive" { "hypothesis,hex(wire),hex(manifest),hex(original)".to_string() } else { cols.join(",") }
        );
        let data: String = sqlx::query_scalar(&q)
            .fetch_one(&mut *c)
            .await
            .map_err(sql_fail)?;
        parts.push_str(&sha256_hex(data.as_bytes()));
    }
    Ok(sha256_hex(parts.as_bytes()))
}
