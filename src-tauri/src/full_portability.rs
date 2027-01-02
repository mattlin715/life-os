//! Local Phase 3 portability. Call from a verified, single native read
//! transaction. No renderer queries, profile paths, raw DB copy or import.
use super::*;

const SECTIONS: &[(&str, &str)] = &[
    ("sources", "SELECT id,current_revision_id,lifecycle_state,created_at,updated_at FROM source_heads"),
    ("sourceRevisions", "SELECT r.id,r.source_id,r.revision_number,r.predecessor_revision_id,r.authorship,r.revision_reason,r.content_digest,r.created_at,r.serialization_version,c.content,COALESCE(t.reason_code,CASE WHEN h.lifecycle_state='deleted' THEN 'source_deleted' END) AS purge_reason,
      COALESCE(t.purged_at,CASE WHEN h.lifecycle_state='deleted' THEN h.updated_at END) AS purged_at,h.current_revision_id=r.id AS is_current
      FROM source_revisions r JOIN source_heads h ON h.id=r.source_id LEFT JOIN source_revision_content c ON c.revision_id=r.id LEFT JOIN content_tombstones t ON t.source_revision_id=r.id"),
    ("sourceProvenance", "SELECT source_revision_id,role,provenance_id FROM source_revision_provenance"),
    ("artifacts", "SELECT id,source_id,artifact_kind,current_revision_id,review_state,lifecycle_state,eligibility_state,eligibility_reason,created_at,updated_at FROM artifact_heads"),
    ("artifactRevisions", "SELECT r.id,r.artifact_id,r.source_id,r.revision_number,r.predecessor_revision_id,r.authorship,r.revision_reason,r.content_digest,r.created_at,r.serialization_version,c.payload,t.reason_code AS purge_reason,t.purged_at,h.current_revision_id=r.id AS is_current
      FROM artifact_revisions r JOIN artifact_heads h ON h.id=r.artifact_id LEFT JOIN artifact_revision_content c ON c.revision_id=r.id LEFT JOIN content_tombstones t ON t.artifact_id=r.artifact_id AND (t.artifact_revision_id=r.id OR (t.subject_type='artifact' AND NOT EXISTS (SELECT 1 FROM content_tombstones x WHERE x.artifact_revision_id=r.id)))"),
    ("artifactProvenance", "SELECT artifact_revision_id,role,provenance_id FROM artifact_revision_provenance"),
    ("reviewEvents", "SELECT id,artifact_id,subject_revision_id,decision,actor,event_origin,occurred_at,timestamp_quality FROM artifact_review_events"),
    ("lifecycleEvents", "SELECT id,artifact_id,subject_revision_id,related_revision_id,dependency_id,event_type,actor,reason_code,occurred_at FROM artifact_lifecycle_events"),
    ("dependencies", "SELECT id,dependent_artifact_id,dependent_revision_id,relationship_type,source_revision_id,source_artifact_id,source_artifact_revision_id,created_at FROM artifact_dependencies"),
    ("provenance", "SELECT id,fingerprint,origin,provider,model,harness_version,prompt_version,generated_at,canonical_payload,created_at FROM provenance_records WHERE id IN (SELECT provenance_id FROM source_revision_provenance UNION SELECT provenance_id FROM artifact_revision_provenance)"),
    ("historicalPackets", "SELECT h.id,h.current_experience_id,h.packet_digest,h.payload,h.packet_snapshot,h.consent_id,h.transmission_id,h.created_at,l.artifact_id FROM historical_question_artifacts h JOIN historical_question_lifecycle_links l ON l.historical_artifact_id=h.id JOIN historical_transmission_events t ON t.id=h.transmission_id AND t.consent_id=h.consent_id AND t.outcome='sent' AND t.packet_digest=h.packet_digest"),
    ("historicalDependencies", "SELECT historical_artifact_id,source_entry_id,source_artifact_id,source_revision FROM historical_artifact_dependencies"),
    ("consentReferences", "SELECT id,packet_digest,state,created_at,expires_at FROM historical_consent_events WHERE id IN (SELECT consent_id FROM historical_question_artifacts)"),
    ("transmissionReferences", "SELECT id,consent_id,packet_digest,provider,model,outcome,created_at,expires_at FROM historical_transmission_events WHERE id IN (SELECT transmission_id FROM historical_question_artifacts)"),
    ("tombstones", "SELECT id,subject_type,source_id,source_revision_id,artifact_id,artifact_revision_id,content_digest,reason_code,purged_at FROM content_tombstones"),
    ("understandings", "SELECT id,current_revision_id,created_at,last_saved_at FROM a_understanding_heads"),
    ("understandingRevisions", "SELECT r.id,r.understanding_id,r.seq,r.predecessor_id,r.author,r.created_at,c.title,c.body,h.current_revision_id=r.id AS is_current FROM a_understanding_revisions r JOIN a_understanding_heads h ON h.id=r.understanding_id JOIN a_understanding_revision_content c ON c.revision_id=r.id"),
    ("understandingSources", "SELECT understanding_revision_id,ordinal,role,state,source_id,source_revision_id FROM a_understanding_revision_sources"),
    ("followups", "SELECT id,moment_id,understanding_id,target_revision_id,created_at FROM a_understanding_followup_links"),
    #[cfg(feature="android-v15-full")]
    ("preferences","SELECT singleton,generation,tone,font,locale,frequency,days,expand_references,last_review_day FROM core_preferences"),
    #[cfg(feature="android-v15-full")]
    ("momentTitles","SELECT revision,title FROM core_titles"),
    #[cfg(feature="android-v15-full")]
    ("momentFlags","SELECT source,generation,skipped FROM core_moment_flags"),
    #[cfg(feature="android-v15-full")]
    ("viewFlags","SELECT view,generation,paused FROM core_view_flags"),
    #[cfg(feature="android-v15-full")]
    ("attempts","SELECT id,purpose,provider,model,prompt_version,packet_version,packet_digest,consumed_at,outcome,expiry FROM core_attempts"),
    #[cfg(feature="android-v15-full")]
    ("records","SELECT id,kind,head FROM core_records"),
    #[cfg(feature="android-v15-full")]
    ("recordRevisions","SELECT r.id,r.record,r.previous,r.author,r.attempt,r.reviewed_at,r.state,c.text,h.head=r.id AS is_current FROM core_revisions r JOIN core_records h ON h.id=r.record LEFT JOIN core_record_text c ON c.revision=r.id"),
    #[cfg(feature="android-v15-full")]
    ("recordInputs","SELECT revision,ordinal,role,source_revision,parent_revision,state FROM core_inputs"),
    #[cfg(feature="android-v15-full")]
    ("viewLinks","SELECT revision,ordinal,kind,peer_revision,record_revision,state FROM core_view_links"),
    #[cfg(feature="android-v15-full")]
    ("coreDecisions","SELECT event_id AS id,seq,source_revision,subject,revision_id,digest,action,actor,occurred_at FROM core_review_events"),
    #[cfg(feature="android-v15-full")]
    ("filterSets","SELECT source_revision AS id,generation FROM core_filter_sets"),
    #[cfg(feature="android-v15-full")]
    ("filterTerms","SELECT source_revision,facet,ordinal,term,counterpart FROM core_filter_terms"),
    #[cfg(feature="android-v15-full")]
    ("comparisonAttempts","SELECT id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,evaluator,safety,output_version,prepared,consumed,outcome,generated,closed,expiry,retries,cleanup_error FROM p4_attempt"),
    #[cfg(feature="android-v15-full")]
    ("hypotheses","SELECT id,attempt,head,state,invalidated,reason FROM p4_hypothesis"),
    #[cfg(feature="android-v15-full")]
    ("hypothesisRevisions","SELECT r.id,r.hypothesis,r.seq,r.previous,r.author,r.reviewed,r.digest,CASE WHEN t.revision IS NULL THEN 'purged' ELSE 'present' END AS contentState FROM p4_revision r LEFT JOIN p4_text t ON r.id=t.revision"),
    #[cfg(feature="android-v15-full")]
    ("hypothesisTexts","SELECT revision,body FROM p4_text"),
    #[cfg(feature="android-v15-full")]
    ("comparisonArchives","SELECT hypothesis,CAST(wire AS TEXT) AS wire,CAST(manifest AS TEXT) AS manifest,CAST(original AS TEXT) AS original FROM p4_archive"),
    #[cfg(feature="android-v15-full")]
    ("comparisonAdoptions","SELECT revision,attempt,adopted FROM p4_adoption"),
    #[cfg(feature="android-v15-full")]
    ("comparisonInputs","SELECT attempt,ordinal,kind,target,revision,digest,author,supports,counters FROM p4_input"),
    #[cfg(feature="android-v15-full")]
    ("hypothesisEvents","SELECT hypothesis,seq,revision,action,actor,happened FROM p4_event"),
    #[cfg(feature="android-v15-full")]
    ("assistance","SELECT revision,attempt,adopted_at FROM core_assistance"),
];

fn canonical(value: &Value) -> Result<Vec<u8>, MigrationError> {
    let mut ordered = value.clone();
    ordered.sort_all_objects();
    serde_json::to_vec(&ordered).map_err(|_| fail("full_encoding"))
}

fn digest(value: &Value) -> Result<String, MigrationError> {
    Ok(format!("{:x}", Sha256::digest(canonical(value)?)))
}

async fn section(
    c: &mut SqliteConnection,
    name: &str,
    sql: &str,
) -> Result<Vec<Value>, MigrationError> {
    use sqlx::{Column, TypeInfo, ValueRef};
    let mut items = Vec::new();
    for row in sqlx::query(sql)
        .fetch_all(&mut *c)
        .await
        .map_err(sql_fail)?
    {
        let mut item = Value::Object(Map::new());
        for col in row.columns() {
            let key = col.name();
            let raw = row.try_get_raw(key).map_err(sql_fail)?;
            item[key] = if raw.is_null() {
                Value::Null
            } else {
                match raw.type_info().name() {
                    "INTEGER" => json!(row.try_get::<i64, _>(key).map_err(sql_fail)?),
                    "TEXT" => json!(row.try_get::<String, _>(key).map_err(sql_fail)?),
                    _ => return Err(fail("full_unsupported_column")),
                }
            };
        }
        let body = match name {
            "recordRevisions" => Some("text"),
            "sourceRevisions" => Some("content"),
            "artifactRevisions" => Some("payload"),
            "understandingRevisions" => Some("body"),
            _ => None,
        };
        if let Some(field) = body {
            item["is_current"] = json!(item["is_current"] == 1);
            if item["revision_reason"] == "legacy_v4_baseline" {
                item["historyState"] = json!("unavailable_before_v5");
            }
            if item[field].is_null() {
                item.as_object_mut().unwrap().remove(field);
                item["contentState"] = json!("purged");
            } else {
                item["contentState"] = json!("present");
            }
        }
        if item["id"].is_null() {
            // These are immutable edge identities, never new database IDs.
            let key = match name {
                "comparisonArchives" => json!([name,item["hypothesis"]]),
                "hypothesisTexts" | "comparisonAdoptions" => json!([name,item["revision"]]),
                "comparisonInputs" => json!([name,item["attempt"],item["ordinal"]]),
                "hypothesisEvents" => json!([name,item["hypothesis"],item["seq"]]),
                "filterTerms" => json!([name,item["source_revision"],item["facet"],item["ordinal"]]),
                "preferences" => json!([name, item["singleton"]]),
                "momentTitles" | "assistance" => json!([name, item["revision"]]),
                "momentFlags" => json!([name, item["source"]]),
                "viewFlags" => json!([name, item["view"]]),
                "recordInputs" | "viewLinks" => json!([name, item["revision"], item["ordinal"]]),
                "understandingSources" => {
                    json!([name, item["understanding_revision_id"], item["ordinal"]])
                }
                "sourceProvenance" => json!([name, item["source_revision_id"], item["role"]]),
                "artifactProvenance" => json!([name, item["artifact_revision_id"], item["role"]]),
                _ => json!([
                    name,
                    item["historical_artifact_id"],
                    item["source_entry_id"],
                    item["source_artifact_id"],
                    item["source_revision"]
                ]),
            };
            item["id"] = json!(digest(&key)?);
        }
        item["recordDigest"] = json!(digest(&item)?);
        items.push(item);
    }
    items.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    if items.windows(2).any(|pair| pair[0]["id"] == pair[1]["id"]) {
        return Err(fail("full_duplicate_record"));
    }
    Ok(items)
}

// Exercise the same Phase 3 projections on the existing disposable v5
// lifecycle fixtures, without introducing an A profile or a migration.
#[cfg(test)]
pub(in super::super) async fn fixture_graph(
    c: &mut SqliteConnection,
) -> Result<Value, MigrationError> {
    let mut graph = json!({});
    for &(name, sql) in SECTIONS {
        if name == "understandings" {
            break;
        }
        graph[name] = Value::Array(section(c, name, sql).await?);
    }
    Ok(graph)
}

pub(super) async fn bundle(owner: &Owner, at: &str) -> Result<Value, MigrationError> {
    let mut c = owner.read_connection().await?;
    let mut doc = json!({"format":"life-os-export","formatVersion":2,"exportedAt":at,
        "application":{"version":env!("CARGO_PKG_VERSION"),"schemaVersion":VERSION,"identity":APP},
        "manifest":{"counts":{},"omittedByPolicy":{},"contentDigestAlgorithm":"sha256"}});
    #[cfg(feature = "android-v15-full")]
    {
        doc["formatVersion"] = json!(4);
        #[cfg(feature = "android-v15-lab")]
        {
            doc["application"]["version"] = json!(option_env!("LIFE_OS_LAB_VERSION").unwrap_or("0.5.0"));
        }
        #[cfg(not(feature = "android-v15-lab"))]
        {
            doc["application"]["version"] = json!("0.4.8");
        }
        doc["manifest"]["omittedByPolicy"]["privateReminders"] =
            json!(sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM core_view_flags WHERE reminder IS NOT NULL"
            )
            .fetch_one(&mut *c)
            .await
            .map_err(sql_fail)?);
    }
    for &(name, sql) in SECTIONS {
        let rows = section(&mut c, name, sql).await?;
        doc["manifest"]["counts"][name] = json!(rows.len());
        doc[name] = Value::Array(rows);
    }
    for (name, sql) in [
        ("receipt", "SELECT count(*) FROM a_operation_receipts"),
        ("unattachedConsent", "SELECT count(*) FROM historical_consent_events WHERE id NOT IN (SELECT consent_id FROM historical_question_artifacts)"),
        ("unattachedTransmission", "SELECT count(*) FROM historical_transmission_events WHERE id NOT IN (SELECT transmission_id FROM historical_question_artifacts)"),
        ("purgedSource", "SELECT count(*) FROM source_revisions WHERE id NOT IN (SELECT revision_id FROM source_revision_content)"),
        ("purgedArtifact", "SELECT count(*) FROM artifact_revisions WHERE id NOT IN (SELECT revision_id FROM artifact_revision_content)"),
    ] {
        doc["manifest"]["omittedByPolicy"][name] = json!(sqlx::query_scalar::<_,i64>(sql).fetch_one(&mut *c).await.map_err(sql_fail)?);
    }
    let historical =
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM historical_question_artifacts")
            .fetch_one(&mut *c)
            .await
            .map_err(sql_fail)?;
    c.close().await.map_err(sql_fail)?;
    if doc["manifest"]["counts"]["historicalPackets"] != historical {
        return Err(fail("full_provenance_mismatch"));
    }
    doc["manifest"]["bundleDigest"] = json!(digest(&doc)?);
    Ok(doc)
}

// The caller owns the private destination directory. No caller-provided name.
// This is an explicit export and cannot be used to restore or mutate records.
#[cfg(test)]
pub(super) fn publish(dir: &Path, doc: &Value) -> Result<PathBuf, MigrationError> {
    let mut body = doc.clone();
    let hash = body["manifest"]["bundleDigest"].take();
    body["manifest"]
        .as_object_mut()
        .ok_or_else(|| fail("full_manifest"))?
        .remove("bundleDigest");
    if hash != digest(&body)? {
        return Err(fail("full_mismatch"));
    }
    let name = random_id("export_")?;
    let tmp = dir.join(format!(".{name}.partial"));
    let dst = dir.join(format!("{name}.json"));
    let bytes = canonical(doc)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|_| fail("full_create"))?;
    let write = || -> std::io::Result<()> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        if fs::read(&tmp)? != bytes {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        if dst.try_exists()? {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        fs::rename(&tmp, &dst)
    };
    let mut write = write;
    if write().is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(fail("full_publish"));
    }
    Ok(dst)
}
