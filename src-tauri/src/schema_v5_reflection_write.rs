use super::evidence_write::{verify_exact_evidence_v5, verify_exact_evidence_v5_direct};
use super::experience_write::operation_manifest;
use super::pattern_write::verify_exact_pattern_v5;
use super::*;
use sqlx::{raw_sql, Row};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PromptProvenanceInput {
    pub(super) origin: String,
    pub(super) provider: String,
    pub(super) model: Option<String>,
    pub(super) harness_version: String,
    pub(super) prompt_version: String,
    pub(super) generated_at: String,
    pub(super) source_artifact_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct EvidenceRevisionRef {
    pub(super) artifact_id: String,
    pub(super) revision_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct SuggestedPromptInput {
    pub(super) id: String,
    pub(super) source_id: String,
    pub(super) question: String,
    pub(super) created_at: String,
    pub(super) evidence: Vec<EvidenceRevisionRef>,
    pub(super) provenance: PromptProvenanceInput,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ReflectionWriteCommand {
    CreateSuggested {
        expected_source_revision_id: String,
        prompt: SuggestedPromptInput,
    },
    CreateSuggestedBatch {
        expected_source_revision_id: String,
        prompts: Vec<SuggestedPromptInput>,
    },
    #[cfg(feature = "android-pilot-online")]
    CreateAnsweredModelTrial {
        expected_source_revision_id: String,
        prompt: SuggestedPromptInput,
        response: String,
    },
    SaveResponse {
        source_id: String,
        artifact_id: String,
        expected_source_revision_id: String,
        expected_artifact_revision_id: String,
        expected_evidence: Vec<EvidenceRevisionRef>,
        response: String,
    },
    CorrectResponse {
        source_id: String,
        artifact_id: String,
        expected_source_revision_id: String,
        expected_artifact_revision_id: String,
        expected_evidence: Vec<EvidenceRevisionRef>,
        response: String,
    },
    DeleteAnswered {
        source_id: String,
        artifact_id: String,
        expected_source_revision_id: String,
        expected_artifact_revision_id: String,
        expected_evidence: Vec<EvidenceRevisionRef>,
    },
    SkipSuggested {
        source_id: String,
        artifact_id: String,
        expected_source_revision_id: String,
        expected_artifact_revision_id: String,
        expected_evidence: Vec<EvidenceRevisionRef>,
    },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ReflectionWriteFailurePoint {
    #[default]
    None,
    AfterGuard,
    AfterProvenance,
    AfterRevision,
    AfterContent,
    AfterHead,
    AfterDependency,
    AfterLifecycle,
    AfterReview,
    AfterOrdinaryInvalidation,
    AfterHistoricalCascade,
    AfterTombstone,
    AfterPurge,
    AfterProjection,
    AfterReconciliation,
    AfterGuardRemoval,
}

#[derive(Clone, Debug)]
pub(super) struct ReflectionWriteContext<'a> {
    pub(super) occurred_at: &'a str,
    pub(super) guard_token: &'a str,
    pub(super) failure_point: ReflectionWriteFailurePoint,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ReflectionWriteOutcome {
    pub(super) artifact_id: String,
    pub(super) revision_id: String,
    pub(super) invalidated_pattern_ids: Vec<String>,
    pub(super) deleted_historical_artifact_ids: Vec<String>,
    pub(super) operation_manifest: String,
}

#[derive(Clone, Debug)]
struct PatternDependentEdge {
    dependency_id: String,
    artifact_id: String,
    revision_id: String,
    current_revision_id: Option<String>,
    lifecycle_state: String,
    eligibility_state: String,
}

#[derive(Clone, Debug, Default)]
struct ReflectionDependentClosure {
    pattern_edges: BTreeMap<String, PatternDependentEdge>,
    historical_ids: BTreeSet<String>,
}

#[derive(Clone, Debug)]
struct CurrentReflection {
    artifact_id: String,
    source_id: String,
    revision_id: String,
    revision_number: i64,
    review_state: String,
    lifecycle_state: String,
    eligibility_state: String,
    serialization_version: String,
    authorship: String,
    payload: Value,
    prompt_provenance_id: String,
    prompt_provenance: Value,
    response_provenance: Option<Value>,
    created_at: String,
    projection_updated_at: String,
}

#[derive(Clone, Debug)]
struct LegacyReflectionContract {
    prompt_revision_id: String,
}

fn write_error(code: impl Into<String>) -> MigrationError {
    MigrationError::fail_closed(code)
}

fn recovery_error(code: impl Into<String>) -> MigrationError {
    MigrationError::recovery_required(code)
}

fn validate_identifier(value: &str, field: &str) -> Result<(), MigrationError> {
    if value.trim().is_empty() || value.len() > 512 || value.chars().any(char::is_control) {
        Err(write_error(format!("reflection_{field}_invalid")))
    } else {
        Ok(())
    }
}

fn validate_timestamp(value: &str, field: &str) -> Result<(), MigrationError> {
    validate_identifier(value, field)?;
    if !value.contains('T') || !value.ends_with('Z') {
        return Err(write_error(format!("reflection_{field}_invalid")));
    }
    Ok(())
}

fn validate_text(value: &str, field: &str) -> Result<(), MigrationError> {
    if value.trim().is_empty() || value.len() > 100_000 {
        Err(write_error(format!("reflection_{field}_invalid")))
    } else {
        Ok(())
    }
}

fn validate_legacy_provenance(
    raw: Option<&Value>,
    normalized: &Value,
    source_id: &str,
    expected_source_artifact_ids: &BTreeSet<String>,
    role: &str,
) -> Result<(), MigrationError> {
    let allowed = [
        "origin",
        "sourceEntryId",
        "sourceArtifactIds",
        "provider",
        "model",
        "harnessVersion",
        "promptVersion",
        "generatedAt",
    ];
    if let Some(raw) = raw {
        let object = raw.as_object().ok_or_else(|| {
            write_error(format!("reflection_legacy_{role}_provenance_not_object"))
        })?;
        if object.keys().any(|key| !allowed.contains(&key.as_str())) {
            return Err(write_error(format!(
                "reflection_legacy_{role}_provenance_unknown_field"
            )));
        }
        if object.get("sourceEntryId").and_then(Value::as_str) != Some(source_id) {
            return Err(recovery_error(format!(
                "reflection_legacy_{role}_provenance_source_mismatch"
            )));
        }
        let raw_ids = object
            .get("sourceArtifactIds")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                write_error(format!(
                    "reflection_legacy_{role}_provenance_sources_missing"
                ))
            })?;
        let raw_ids = raw_ids
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .ok_or_else(|| {
                        write_error(format!(
                            "reflection_legacy_{role}_provenance_source_malformed"
                        ))
                    })
                    .and_then(|value| {
                        validate_identifier(value, "legacy_provenance_source_id")?;
                        Ok(value.to_string())
                    })
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        if raw_ids.len()
            != object
                .get("sourceArtifactIds")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
            || &raw_ids != expected_source_artifact_ids
        {
            return Err(write_error(format!(
                "reflection_legacy_{role}_provenance_sources_mismatch"
            )));
        }
        let expected = normalized_provenance(Some(raw), source_id, "legacy_unknown");
        if &expected != normalized {
            return Err(recovery_error(format!(
                "reflection_legacy_{role}_provenance_normalization_mismatch"
            )));
        }
    } else {
        let expected = normalized_provenance(None, source_id, "legacy_unknown");
        if &expected != normalized {
            return Err(recovery_error(format!(
                "reflection_legacy_{role}_unknown_provenance_mismatch"
            )));
        }
    }
    Ok(())
}

fn legacy_terminal_projection(
    payload: &Value,
    status: &str,
    occurred_at: &str,
) -> Result<Value, MigrationError> {
    let mut projected = payload.clone();
    let object = projected
        .as_object_mut()
        .ok_or_else(|| write_error("reflection_legacy_payload_not_object"))?;
    object.insert("status".into(), Value::String(status.into()));
    object.insert("updatedAt".into(), Value::String(occurred_at.into()));
    Ok(projected)
}

fn normalize_evidence(
    evidence: &[EvidenceRevisionRef],
) -> Result<Vec<EvidenceRevisionRef>, MigrationError> {
    if evidence.is_empty() {
        return Err(write_error("reflection_evidence_required"));
    }
    let mut by_artifact = BTreeMap::new();
    for item in evidence {
        validate_identifier(&item.artifact_id, "evidence_artifact_id")?;
        validate_identifier(&item.revision_id, "evidence_revision_id")?;
        if by_artifact
            .insert(item.artifact_id.clone(), item.revision_id.clone())
            .is_some()
        {
            return Err(write_error("reflection_evidence_duplicate"));
        }
    }
    Ok(by_artifact
        .into_iter()
        .map(|(artifact_id, revision_id)| EvidenceRevisionRef {
            artifact_id,
            revision_id,
        })
        .collect())
}

fn is_source_only_model_prompt(provenance: &Value) -> bool {
    cfg!(feature = "android-pilot-online")
        && provenance["origin"] == "ai"
        && provenance["provider"] == "gemini"
        && provenance["model"] == "gemini-3.1-flash-lite"
        && provenance["harnessVersion"] == "harness-v1"
        && provenance["promptVersion"] == "android-gemini-reflection-v2"
}

fn validate_prompt(
    prompt: &SuggestedPromptInput,
    source_only: bool,
) -> Result<Vec<EvidenceRevisionRef>, MigrationError> {
    validate_identifier(&prompt.id, "artifact_id")?;
    validate_identifier(&prompt.source_id, "source_id")?;
    validate_text(&prompt.question, "question")?;
    validate_timestamp(&prompt.created_at, "created_at")?;
    let evidence = if source_only && prompt.evidence.is_empty() {
        Vec::new()
    } else {
        normalize_evidence(&prompt.evidence)?
    };
    if !matches!(prompt.provenance.origin.as_str(), "ai" | "local_mock") {
        return Err(write_error("reflection_prompt_origin_invalid"));
    }
    let provider_valid = match prompt.provenance.origin.as_str() {
        "ai" => matches!(prompt.provenance.provider.as_str(), "openai" | "gemini"),
        "local_mock" => prompt.provenance.provider == "mock",
        _ => false,
    };
    if !provider_valid {
        return Err(write_error("reflection_prompt_provider_invalid"));
    }
    if prompt.provenance.origin == "ai"
        && prompt
            .provenance
            .model
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        return Err(write_error("reflection_prompt_model_missing"));
    }
    validate_identifier(&prompt.provenance.harness_version, "harness_version")?;
    validate_identifier(&prompt.provenance.prompt_version, "prompt_version")?;
    validate_timestamp(&prompt.provenance.generated_at, "generated_at")?;
    let expected = evidence
        .iter()
        .map(|item| item.artifact_id.as_str())
        .collect::<BTreeSet<_>>();
    let mut actual = BTreeSet::new();
    for id in &prompt.provenance.source_artifact_ids {
        validate_identifier(id, "source_artifact_id")?;
        if !actual.insert(id.as_str()) {
            return Err(write_error("reflection_prompt_sources_duplicate"));
        }
    }
    if actual != expected {
        return Err(write_error("reflection_prompt_sources_mismatch"));
    }
    Ok(evidence)
}

fn inject(
    context: &ReflectionWriteContext<'_>,
    point: ReflectionWriteFailurePoint,
) -> Result<(), MigrationError> {
    if context.failure_point == point {
        Err(write_error(format!(
            "injected_reflection_write_failure:{point:?}"
        )))
    } else {
        Ok(())
    }
}

fn prompt_provenance_value(source_id: &str, provenance: &PromptProvenanceInput) -> Value {
    let mut source_artifact_ids = provenance.source_artifact_ids.clone();
    source_artifact_ids.sort();
    json!({
        "generatedAt": provenance.generated_at,
        "harnessVersion": provenance.harness_version,
        "model": provenance.model,
        "origin": provenance.origin,
        "promptVersion": provenance.prompt_version,
        "provider": provenance.provider,
        "sourceArtifactIds": source_artifact_ids,
        "sourceEntryId": source_id
    })
}

fn response_provenance_value(source_id: &str, artifact_id: &str, occurred_at: &str) -> Value {
    json!({
        "generatedAt": occurred_at,
        "harnessVersion": null,
        "model": null,
        "origin": "user",
        "promptVersion": null,
        "provider": null,
        "sourceArtifactIds": [artifact_id],
        "sourceEntryId": source_id
    })
}

fn content_value(
    id: &str,
    source_id: &str,
    evidence: &[EvidenceRevisionRef],
    question: &str,
    response: Option<&str>,
    created_at: &str,
) -> Value {
    json!({
        "createdAt": created_at,
        "id": id,
        "question": question,
        "response": response,
        "sourceEntryId": source_id,
        "sourceEvidenceIds": evidence.iter().map(|item| item.artifact_id.clone()).collect::<Vec<_>>()
    })
}

fn v4_projection_value(
    content: &Value,
    status: &str,
    updated_at: &str,
    prompt_provenance: &Value,
    response_provenance: Option<&Value>,
) -> Result<Value, MigrationError> {
    let object = content
        .as_object()
        .ok_or_else(|| write_error("reflection_content_not_object"))?;
    let mut projection = Map::new();
    for key in [
        "createdAt",
        "id",
        "question",
        "sourceEntryId",
        "sourceEvidenceIds",
    ] {
        projection.insert(
            key.into(),
            object
                .get(key)
                .cloned()
                .ok_or_else(|| write_error(format!("reflection_{key}_missing")))?,
        );
    }
    projection.insert("status".into(), Value::String(status.into()));
    projection.insert("updatedAt".into(), Value::String(updated_at.into()));
    projection.insert("promptProvenance".into(), prompt_provenance.clone());
    if let Some(response) = object.get("response").filter(|value| !value.is_null()) {
        projection.insert("response".into(), response.clone());
    }
    if let Some(provenance) = response_provenance {
        projection.insert("responseProvenance".into(), provenance.clone());
    }
    Ok(Value::Object(projection))
}

async fn exact_current_source(
    connection: &mut SqliteConnection,
    source_id: &str,
    expected_revision_id: &str,
) -> Result<(), MigrationError> {
    validate_identifier(source_id, "source_id")?;
    validate_identifier(expected_revision_id, "source_revision_id")?;
    let row: Option<(String, String, String, String)> = sqlx::query_as(
        "SELECT h.current_revision_id, h.lifecycle_state, c.content, e.content \
         FROM source_heads h \
         JOIN source_revision_content c ON c.revision_id = h.current_revision_id \
         JOIN experience_entries e ON e.id = h.id WHERE h.id = ?",
    )
    .bind(source_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_source_lookup_failed", error))?;
    let Some((revision, lifecycle, content, projection)) = row else {
        return Err(write_error("reflection_source_not_found"));
    };
    if revision != expected_revision_id || lifecycle != "active" || content != projection {
        return Err(write_error("reflection_source_revision_stale"));
    }
    Ok(())
}

async fn validate_current_evidence(
    connection: &mut SqliteConnection,
    source_id: &str,
    evidence: &[EvidenceRevisionRef],
) -> Result<Vec<EvidenceRevisionRef>, MigrationError> {
    let evidence = normalize_evidence(evidence)?;
    for item in &evidence {
        let row: Option<(String, String, String, String, String, String)> = sqlx::query_as(
            "SELECT h.source_id, h.current_revision_id, h.review_state, h.lifecycle_state, \
                    h.eligibility_state, pa.payload \
             FROM artifact_heads h \
             JOIN artifact_revisions r ON r.id = h.current_revision_id AND r.artifact_id = h.id \
             JOIN artifact_revision_content c ON c.revision_id = r.id \
             JOIN persisted_artifacts pa ON pa.id = h.id \
               AND pa.source_entry_id = h.source_id AND pa.artifact_kind = 'evidence' \
             WHERE h.id = ? AND h.artifact_kind = 'evidence'",
        )
        .bind(&item.artifact_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_evidence_lookup_failed", error))?;
        let Some((actual_source, revision, review, lifecycle, eligibility, projection)) = row
        else {
            return Err(write_error("reflection_evidence_not_found"));
        };
        let projected: Value = serde_json::from_str(&projection)
            .map_err(|error| migration_error("reflection_evidence_projection_malformed", error))?;
        if actual_source != source_id {
            return Err(write_error("reflection_evidence_cross_source"));
        }
        if revision != item.revision_id {
            return Err(write_error("reflection_evidence_revision_stale"));
        }
        if review != "confirmed"
            || lifecycle != "active"
            || eligibility != "eligible"
            || projected.get("status").and_then(Value::as_str) != Some("confirmed")
        {
            return Err(write_error("reflection_evidence_ineligible"));
        }
    }
    Ok(evidence)
}

async fn insert_guard(
    connection: &mut SqliteConnection,
    context: &ReflectionWriteContext<'_>,
) -> Result<(), MigrationError> {
    validate_identifier(context.guard_token, "guard_token")?;
    validate_timestamp(context.occurred_at, "occurred_at")?;
    if context.guard_token.len() < 32 {
        return Err(write_error("reflection_guard_token_invalid"));
    }
    sqlx::query("INSERT INTO v5_compatibility_write_guard (token, created_at) VALUES (?, ?)")
        .bind(context.guard_token)
        .bind(context.occurred_at)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_guard_insert_failed", error))?;
    inject(context, ReflectionWriteFailurePoint::AfterGuard)
}

async fn remove_guard(
    connection: &mut SqliteConnection,
    context: &ReflectionWriteContext<'_>,
) -> Result<(), MigrationError> {
    let result = sqlx::query("DELETE FROM v5_compatibility_write_guard WHERE token = ?")
        .bind(context.guard_token)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_guard_remove_failed", error))?;
    if result.rows_affected() != 1 {
        return Err(recovery_error("reflection_guard_identity_mismatch"));
    }
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM v5_compatibility_write_guard")
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_guard_count_failed", error))?;
    if remaining != 0 {
        return Err(recovery_error("reflection_guard_not_empty"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterGuardRemoval)
}

#[allow(clippy::too_many_arguments)]
async fn insert_revision(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    source_id: &str,
    revision_id: &str,
    revision_number: i64,
    predecessor: Option<&str>,
    authorship: &str,
    reason: &str,
    payload: &str,
    occurred_at: &str,
) -> Result<(), MigrationError> {
    sqlx::query(
        "INSERT INTO artifact_revisions (id, artifact_id, source_id, revision_number, \
           predecessor_revision_id, authorship, revision_reason, serialization_version, \
           content_digest, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, 'canonical-json-v1', ?, ?)",
    )
    .bind(revision_id)
    .bind(artifact_id)
    .bind(source_id)
    .bind(revision_number)
    .bind(predecessor)
    .bind(authorship)
    .bind(reason)
    .bind(sha256_hex(payload.as_bytes()))
    .bind(occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_revision_insert_failed", error))?;
    Ok(())
}

async fn insert_content(
    connection: &mut SqliteConnection,
    revision_id: &str,
    payload: &str,
) -> Result<(), MigrationError> {
    sqlx::query(
        "INSERT INTO artifact_revision_content (revision_id, payload, byte_length) VALUES (?, ?, ?)",
    )
    .bind(revision_id)
    .bind(payload)
    .bind(payload.len() as i64)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_content_insert_failed", error))?;
    Ok(())
}

async fn link_provenance(
    connection: &mut SqliteConnection,
    revision_id: &str,
    role: &str,
    provenance_id: &str,
) -> Result<(), MigrationError> {
    sqlx::query(
        "INSERT INTO artifact_revision_provenance (artifact_revision_id, role, provenance_id) \
         VALUES (?, ?, ?)",
    )
    .bind(revision_id)
    .bind(role)
    .bind(provenance_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_provenance_link_failed", error))?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_dependencies(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    revision_id: &str,
    source_id: &str,
    source_revision_id: &str,
    evidence: &[EvidenceRevisionRef],
    prompt_revision_id: Option<&str>,
    occurred_at: &str,
) -> Result<(), MigrationError> {
    let source_dependency = dependency_id(
        artifact_id,
        revision_id,
        "derived_from_experience",
        source_id,
        source_revision_id,
    );
    sqlx::query(
        "INSERT INTO artifact_dependencies (id, dependent_artifact_id, dependent_revision_id, \
           relationship_type, source_revision_id, source_artifact_id, \
           source_artifact_revision_id, created_at) \
         VALUES (?, ?, ?, 'derived_from_experience', ?, NULL, NULL, ?)",
    )
    .bind(source_dependency)
    .bind(artifact_id)
    .bind(revision_id)
    .bind(source_revision_id)
    .bind(occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_source_dependency_insert_failed", error))?;

    for item in evidence {
        let id = dependency_id(
            artifact_id,
            revision_id,
            "uses_evidence",
            &item.artifact_id,
            &item.revision_id,
        );
        sqlx::query(
            "INSERT INTO artifact_dependencies (id, dependent_artifact_id, dependent_revision_id, \
               relationship_type, source_revision_id, source_artifact_id, \
               source_artifact_revision_id, created_at) \
             VALUES (?, ?, ?, 'uses_evidence', NULL, ?, ?, ?)",
        )
        .bind(id)
        .bind(artifact_id)
        .bind(revision_id)
        .bind(&item.artifact_id)
        .bind(&item.revision_id)
        .bind(occurred_at)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_evidence_dependency_insert_failed", error))?;
    }
    if let Some(prompt_revision_id) = prompt_revision_id {
        let id = dependency_id(
            artifact_id,
            revision_id,
            "answers_prompt",
            artifact_id,
            prompt_revision_id,
        );
        sqlx::query(
            "INSERT INTO artifact_dependencies (id, dependent_artifact_id, dependent_revision_id, \
               relationship_type, source_revision_id, source_artifact_id, \
               source_artifact_revision_id, created_at) \
             VALUES (?, ?, ?, 'answers_prompt', NULL, ?, ?, ?)",
        )
        .bind(id)
        .bind(artifact_id)
        .bind(revision_id)
        .bind(artifact_id)
        .bind(prompt_revision_id)
        .bind(occurred_at)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_prompt_dependency_insert_failed", error))?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_lifecycle_event(
    connection: &mut SqliteConnection,
    domain: &str,
    event_type: &str,
    actor: &str,
    reason: &str,
    artifact_id: &str,
    subject_revision_id: &str,
    related_revision_id: Option<&str>,
    occurred_at: &str,
) -> Result<(), MigrationError> {
    let id = event_id("v5le_", domain, artifact_id, subject_revision_id);
    sqlx::query(
        "INSERT INTO artifact_lifecycle_events (id, artifact_id, subject_revision_id, \
           related_revision_id, dependency_id, event_type, actor, reason_code, occurred_at) \
         VALUES (?, ?, ?, ?, NULL, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(artifact_id)
    .bind(subject_revision_id)
    .bind(related_revision_id)
    .bind(event_type)
    .bind(actor)
    .bind(reason)
    .bind(occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_lifecycle_insert_failed", error))?;
    Ok(())
}

async fn insert_skip_event(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    revision_id: &str,
    occurred_at: &str,
) -> Result<(), MigrationError> {
    let id = event_id(
        "v5re_",
        "life-os/reflection-skipped-review-event-id-v1",
        artifact_id,
        revision_id,
    );
    sqlx::query(
        "INSERT INTO artifact_review_events (id, artifact_id, subject_revision_id, decision, \
           actor, event_origin, occurred_at, timestamp_quality) \
         VALUES (?, ?, ?, 'skipped', 'user', 'explicit_user_action', ?, 'exact_action_time')",
    )
    .bind(id)
    .bind(artifact_id)
    .bind(revision_id)
    .bind(occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_skip_event_insert_failed", error))?;
    Ok(())
}

async fn write_projection(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    source_id: &str,
    payload: &Value,
    created_at: &str,
    updated_at: &str,
    insert: bool,
) -> Result<(), MigrationError> {
    let payload = canonical_json(payload)?;
    if insert {
        sqlx::query(
            "INSERT INTO persisted_artifacts (id, source_entry_id, artifact_kind, payload, \
               created_at, updated_at) VALUES (?, ?, 'reflection', ?, ?, ?)",
        )
        .bind(artifact_id)
        .bind(source_id)
        .bind(payload)
        .bind(created_at)
        .bind(updated_at)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_projection_insert_failed", error))?;
    } else {
        let changed = sqlx::query(
            "UPDATE persisted_artifacts SET payload = ?, updated_at = ? \
             WHERE id = ? AND source_entry_id = ? AND artifact_kind = 'reflection'",
        )
        .bind(payload)
        .bind(updated_at)
        .bind(artifact_id)
        .bind(source_id)
        .execute(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_projection_update_failed", error))?;
        if changed.rows_affected() != 1 {
            return Err(recovery_error("reflection_projection_identity_mismatch"));
        }
    }
    Ok(())
}

async fn current_reflection(
    connection: &mut SqliteConnection,
    source_id: &str,
    artifact_id: &str,
    expected_revision_id: &str,
) -> Result<CurrentReflection, MigrationError> {
    validate_identifier(artifact_id, "artifact_id")?;
    validate_identifier(expected_revision_id, "artifact_revision_id")?;
    let row = sqlx::query(
        "SELECT h.source_id, h.current_revision_id, h.review_state, h.lifecycle_state, \
                h.eligibility_state, h.created_at, r.revision_number, r.serialization_version, \
                r.authorship, r.content_digest, c.payload, pa.payload, pa.updated_at, \
                pp.provenance_id, p.canonical_payload, rp.canonical_payload \
         FROM artifact_heads h \
         JOIN artifact_revisions r ON r.id = h.current_revision_id AND r.artifact_id = h.id \
         JOIN artifact_revision_content c ON c.revision_id = r.id \
         JOIN persisted_artifacts pa ON pa.id = h.id AND pa.source_entry_id = h.source_id \
           AND pa.artifact_kind = 'reflection' \
         JOIN artifact_revision_provenance pp ON pp.artifact_revision_id = r.id AND pp.role = 'prompt' \
         JOIN provenance_records p ON p.id = pp.provenance_id \
         LEFT JOIN artifact_revision_provenance rpl ON rpl.artifact_revision_id = r.id \
           AND rpl.role = 'response' \
         LEFT JOIN provenance_records rp ON rp.id = rpl.provenance_id \
         WHERE h.id = ? AND h.artifact_kind = 'reflection'",
    )
    .bind(artifact_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_current_lookup_failed", error))?
    .ok_or_else(|| write_error("reflection_artifact_not_found"))?;
    let actual_source: String = row.get(0);
    let revision_id: String = row.get(1);
    if actual_source != source_id || revision_id != expected_revision_id {
        return Err(write_error("reflection_artifact_revision_stale"));
    }
    let raw_payload: String = row.get(10);
    let digest: String = row.get(9);
    if digest != sha256_hex(raw_payload.as_bytes()) {
        return Err(recovery_error("reflection_current_digest_mismatch"));
    }
    Ok(CurrentReflection {
        artifact_id: artifact_id.to_string(),
        source_id: actual_source,
        revision_id,
        revision_number: row.get(6),
        review_state: row.get(2),
        lifecycle_state: row.get(3),
        eligibility_state: row.get(4),
        serialization_version: row.get(7),
        authorship: row.get(8),
        payload: serde_json::from_str(&raw_payload)
            .map_err(|error| migration_error("reflection_current_payload_malformed", error))?,
        prompt_provenance_id: row.get(13),
        prompt_provenance: serde_json::from_str(&row.get::<String, _>(14))
            .map_err(|error| migration_error("reflection_prompt_provenance_malformed", error))?,
        response_provenance: row
            .try_get::<Option<String>, _>(15)
            .map_err(|error| migration_error("reflection_response_provenance_unreadable", error))?
            .map(|raw| serde_json::from_str(&raw))
            .transpose()
            .map_err(|error| migration_error("reflection_response_provenance_malformed", error))?,
        created_at: row.get(5),
        projection_updated_at: row.get(12),
    })
}

async fn revision_evidence(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    revision_id: &str,
) -> Result<Vec<EvidenceRevisionRef>, MigrationError> {
    let rows = sqlx::query(
        "SELECT source_artifact_id, source_artifact_revision_id \
         FROM artifact_dependencies WHERE dependent_artifact_id = ? \
           AND dependent_revision_id = ? AND relationship_type = 'uses_evidence' \
         ORDER BY source_artifact_id",
    )
    .bind(artifact_id)
    .bind(revision_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_dependency_read_failed", error))?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    normalize_evidence(
        &rows
            .into_iter()
            .map(|row| EvidenceRevisionRef {
                artifact_id: row.get(0),
                revision_id: row.get(1),
            })
            .collect::<Vec<_>>(),
    )
}

async fn initial_prompt_revision(
    connection: &mut SqliteConnection,
    artifact_id: &str,
    current_revision_id: &str,
) -> Result<String, MigrationError> {
    let answer: Option<String> = sqlx::query_scalar(
        "SELECT source_artifact_revision_id FROM artifact_dependencies \
         WHERE dependent_artifact_id = ? AND dependent_revision_id = ? \
           AND relationship_type = 'answers_prompt' AND source_artifact_id = ?",
    )
    .bind(artifact_id)
    .bind(current_revision_id)
    .bind(artifact_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_prompt_link_lookup_failed", error))?;
    if let Some(revision) = answer {
        return Ok(revision);
    }
    let revision: Option<String> = sqlx::query_scalar(
        "SELECT id FROM artifact_revisions WHERE artifact_id = ? AND revision_number = 1",
    )
    .bind(artifact_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_initial_revision_lookup_failed", error))?;
    revision.ok_or_else(|| recovery_error("reflection_initial_prompt_missing"))
}

async fn validate_prompt_lineage(
    connection: &mut SqliteConnection,
    current: &CurrentReflection,
) -> Result<String, MigrationError> {
    let prompt_revision =
        initial_prompt_revision(connection, &current.artifact_id, &current.revision_id).await?;
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT c.payload, rp.provenance_id FROM artifact_revisions r \
         JOIN artifact_revision_content c ON c.revision_id = r.id \
         JOIN artifact_revision_provenance rp ON rp.artifact_revision_id = r.id \
           AND rp.role = 'prompt' \
         WHERE r.id = ? AND r.artifact_id = ? AND r.revision_number = 1 \
           AND r.predecessor_revision_id IS NULL",
    )
    .bind(&prompt_revision)
    .bind(&current.artifact_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_initial_prompt_lookup_failed", error))?;
    let (prompt_payload, prompt_provenance_id) =
        row.ok_or_else(|| recovery_error("reflection_initial_prompt_missing"))?;
    let prompt_payload: Value = serde_json::from_str(&prompt_payload)
        .map_err(|error| migration_error("reflection_initial_prompt_malformed", error))?;
    for key in [
        "createdAt",
        "id",
        "question",
        "sourceEntryId",
        "sourceEvidenceIds",
    ] {
        if prompt_payload.get(key) != current.payload.get(key) {
            return Err(recovery_error(format!(
                "reflection_prompt_lineage_mismatch:{key}"
            )));
        }
    }
    if prompt_payload
        .get("response")
        .is_some_and(|value| !value.is_null())
        || prompt_provenance_id != current.prompt_provenance_id
    {
        return Err(recovery_error("reflection_prompt_lineage_mismatch"));
    }
    Ok(prompt_revision)
}

async fn ensure_expected_evidence(
    connection: &mut SqliteConnection,
    current: &CurrentReflection,
    expected: &[EvidenceRevisionRef],
) -> Result<Vec<EvidenceRevisionRef>, MigrationError> {
    let expected = if expected.is_empty() && is_source_only_model_prompt(&current.prompt_provenance) {
        Vec::new()
    } else {
        validate_current_evidence(connection, &current.source_id, expected).await?
    };
    let recorded =
        revision_evidence(connection, &current.artifact_id, &current.revision_id).await?;
    if expected != recorded {
        return Err(write_error("reflection_evidence_dependency_mismatch"));
    }
    Ok(expected)
}

async fn validate_legacy_reflection(
    connection: &mut SqliteConnection,
    current: &CurrentReflection,
    expected_source_revision_id: &str,
    expected_evidence: &[EvidenceRevisionRef],
    expected_status: &str,
) -> Result<LegacyReflectionContract, MigrationError> {
    if current.serialization_version != "legacy-v4-raw" || current.revision_number != 1 {
        return Err(write_error("reflection_legacy_baseline_contract_mismatch"));
    }
    let metadata: Option<(String, Option<String>, String, String, String, String)> =
        sqlx::query_as(
            "SELECT r.revision_reason, r.predecessor_revision_id, r.content_digest, \
                    c.payload, pa.payload, h.eligibility_reason \
             FROM artifact_revisions r \
             JOIN artifact_revision_content c ON c.revision_id = r.id \
             JOIN artifact_heads h ON h.id = r.artifact_id AND h.current_revision_id = r.id \
             JOIN persisted_artifacts pa ON pa.id = h.id AND pa.source_entry_id = h.source_id \
               AND pa.artifact_kind = 'reflection' \
             WHERE r.id = ? AND r.artifact_id = ? AND r.source_id = ?",
        )
        .bind(&current.revision_id)
        .bind(&current.artifact_id)
        .bind(&current.source_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_legacy_metadata_unreadable", error))?;
    let (reason, predecessor, digest, raw, projection, eligibility_reason) =
        metadata.ok_or_else(|| recovery_error("reflection_legacy_metadata_missing"))?;
    if reason != "legacy_v4_baseline"
        || predecessor.is_some()
        || digest != sha256_hex(raw.as_bytes())
        || raw.as_bytes() != projection.as_bytes()
    {
        return Err(recovery_error("reflection_legacy_authority_mismatch"));
    }
    let object = current
        .payload
        .as_object()
        .ok_or_else(|| write_error("reflection_legacy_payload_not_object"))?;
    let allowed = [
        "id",
        "sourceEntryId",
        "sourceEvidenceIds",
        "question",
        "status",
        "response",
        "promptProvenance",
        "provenance",
        "responseProvenance",
        "createdAt",
        "updatedAt",
    ];
    let required = [
        "id",
        "sourceEntryId",
        "sourceEvidenceIds",
        "question",
        "status",
        "createdAt",
        "updatedAt",
    ];
    if object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err(write_error("reflection_legacy_payload_unknown_field"));
    }
    if required.iter().any(|key| !object.contains_key(*key)) {
        return Err(write_error("reflection_legacy_payload_field_missing"));
    }
    if object.get("id").and_then(Value::as_str) != Some(&current.artifact_id)
        || object.get("sourceEntryId").and_then(Value::as_str) != Some(&current.source_id)
        || object.get("status").and_then(Value::as_str) != Some(expected_status)
    {
        return Err(write_error("reflection_legacy_identity_or_state_mismatch"));
    }
    let question = object
        .get("question")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_legacy_question_missing"))?;
    validate_text(question, "legacy_question")?;
    let created_at = object
        .get("createdAt")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_legacy_created_at_missing"))?;
    let updated_at = object
        .get("updatedAt")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_legacy_updated_at_missing"))?;
    validate_timestamp(created_at, "legacy_created_at")?;
    validate_timestamp(updated_at, "legacy_updated_at")?;
    if created_at != current.created_at || updated_at != current.projection_updated_at {
        return Err(recovery_error("reflection_legacy_timestamp_mismatch"));
    }

    let raw_ids = object
        .get("sourceEvidenceIds")
        .and_then(Value::as_array)
        .ok_or_else(|| write_error("reflection_legacy_evidence_sources_missing"))?;
    let parsed_ids = raw_ids
        .iter()
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| write_error("reflection_legacy_evidence_source_malformed"))
                .and_then(|value| {
                    validate_identifier(value, "legacy_evidence_id")?;
                    Ok(value.to_string())
                })
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    let expected_ids = expected_evidence
        .iter()
        .map(|value| value.artifact_id.clone())
        .collect::<BTreeSet<_>>();
    if parsed_ids.len() != raw_ids.len() || parsed_ids != expected_ids {
        return Err(write_error("reflection_legacy_evidence_sources_mismatch"));
    }

    let source_edges: Vec<String> = sqlx::query_scalar(
        "SELECT source_revision_id FROM artifact_dependencies \
         WHERE dependent_artifact_id = ? AND dependent_revision_id = ? \
           AND relationship_type = 'derived_from_experience' \
           AND source_artifact_id IS NULL AND source_artifact_revision_id IS NULL",
    )
    .bind(&current.artifact_id)
    .bind(&current.revision_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_legacy_source_dependency_unreadable", error))?;
    if source_edges != [expected_source_revision_id.to_string()] {
        return Err(recovery_error(
            "reflection_legacy_source_dependency_mismatch",
        ));
    }

    let prompt_raw = object
        .get("promptProvenance")
        .or_else(|| object.get("provenance"));
    validate_legacy_provenance(
        prompt_raw,
        &current.prompt_provenance,
        &current.source_id,
        &expected_ids,
        "prompt",
    )?;
    let prompt_origin = current
        .prompt_provenance
        .get("origin")
        .and_then(Value::as_str)
        .ok_or_else(|| recovery_error("reflection_legacy_prompt_origin_missing"))?;
    if !matches!(prompt_origin, "ai" | "local_mock" | "legacy_unknown") {
        return Err(write_error("reflection_legacy_prompt_origin_unsupported"));
    }

    match expected_status {
        "suggested" => {
            if current.review_state != "pending"
                || current.eligibility_state != "ineligible"
                || eligibility_reason != "legacy_v4_pending"
                || object.get("response").is_some_and(|value| !value.is_null())
                || object.get("responseProvenance").is_some()
                || current.response_provenance.is_some()
                || !matches!(
                    current.authorship.as_str(),
                    "ai" | "local_mock" | "legacy_unknown"
                )
            {
                return Err(write_error("reflection_legacy_suggested_contract_mismatch"));
            }
        }
        "answered" => {
            validate_text(
                object
                    .get("response")
                    .and_then(Value::as_str)
                    .ok_or_else(|| write_error("reflection_legacy_response_missing"))?,
                "legacy_response",
            )?;
            if current.review_state != "not_applicable"
                || !matches!(
                    (
                        current.eligibility_state.as_str(),
                        eligibility_reason.as_str()
                    ),
                    ("eligible", "legacy_v4_user_response")
                        | ("ineligible", "legacy_v4_response_authorship_unknown")
                )
                || !matches!(current.authorship.as_str(), "mixed" | "legacy_unknown")
            {
                return Err(write_error("reflection_legacy_answered_contract_mismatch"));
            }
            if let Some(normalized) = current.response_provenance.as_ref() {
                let response_ids = BTreeSet::from([current.artifact_id.clone()]);
                validate_legacy_provenance(
                    object.get("responseProvenance"),
                    normalized,
                    &current.source_id,
                    &response_ids,
                    "response",
                )?;
                if normalized.get("origin").and_then(Value::as_str) != Some("user") {
                    return Err(write_error("reflection_legacy_response_origin_unsupported"));
                }
            } else if object.get("responseProvenance").is_some() {
                return Err(recovery_error(
                    "reflection_legacy_response_provenance_mismatch",
                ));
            }
        }
        _ => return Err(write_error("reflection_legacy_status_unsupported")),
    }

    let lifecycle_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM artifact_lifecycle_events WHERE artifact_id = ? \
           AND subject_revision_id = ? AND event_type = 'baseline_imported' \
           AND actor = 'legacy_import' AND reason_code = 'legacy_v4_baseline'",
    )
    .bind(&current.artifact_id)
    .bind(&current.revision_id)
    .fetch_one(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_legacy_lifecycle_unreadable", error))?;
    if lifecycle_count != 1 {
        return Err(recovery_error("reflection_legacy_lifecycle_mismatch"));
    }
    Ok(LegacyReflectionContract {
        prompt_revision_id: current.revision_id.clone(),
    })
}

async fn collect_dependent_closure(
    connection: &mut SqliteConnection,
    current: &CurrentReflection,
) -> Result<ReflectionDependentClosure, MigrationError> {
    let rows = sqlx::query(
        "SELECT d.id, d.relationship_type, d.dependent_artifact_id, \
                d.dependent_revision_id, d.source_artifact_revision_id, \
                h.artifact_kind, h.source_id, h.current_revision_id, \
                h.lifecycle_state, h.eligibility_state \
         FROM artifact_dependencies d \
         JOIN artifact_heads h ON h.id = d.dependent_artifact_id \
         WHERE d.source_artifact_id = ? ORDER BY d.id",
    )
    .bind(&current.artifact_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_lifecycle_dependencies_unreadable", error))?;

    let mut closure = ReflectionDependentClosure::default();
    let mut normalized_historical = BTreeSet::new();
    for row in rows {
        let dependency_id: String = row.get(0);
        let relationship: String = row.get(1);
        let dependent_artifact_id: String = row.get(2);
        let dependent_revision_id: String = row.get(3);
        let source_artifact_revision_id: String = row.get(4);
        let artifact_kind: String = row.get(5);
        let source_id: String = row.get(6);
        for (value, field) in [
            (&dependency_id, "dependency_id"),
            (&dependent_artifact_id, "dependent_artifact_id"),
            (&dependent_revision_id, "dependent_revision_id"),
            (&source_artifact_revision_id, "source_artifact_revision_id"),
        ] {
            validate_identifier(value, field)?;
        }

        if relationship == "answers_prompt" && dependent_artifact_id == current.artifact_id {
            let prompt_revision: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM artifact_revisions WHERE artifact_id = ? AND id = ? \
                   AND revision_number = 1 AND predecessor_revision_id IS NULL",
            )
            .bind(&current.artifact_id)
            .bind(&source_artifact_revision_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| {
                migration_error("reflection_lifecycle_prompt_dependency_unreadable", error)
            })?;
            if prompt_revision != 1 {
                return Err(write_error(
                    "reflection_lifecycle_prompt_dependency_unsupported",
                ));
            }
            continue;
        }

        if artifact_kind == "pattern" && relationship == "uses_reflection_response" {
            if source_id != current.source_id || dependent_artifact_id == current.artifact_id {
                return Err(write_error(
                    "reflection_lifecycle_pattern_dependency_unsupported",
                ));
            }
            let edge = PatternDependentEdge {
                dependency_id: dependency_id.clone(),
                artifact_id: dependent_artifact_id.clone(),
                revision_id: dependent_revision_id,
                current_revision_id: row.get(7),
                lifecycle_state: row.get(8),
                eligibility_state: row.get(9),
            };
            match (
                edge.lifecycle_state.as_str(),
                edge.eligibility_state.as_str(),
            ) {
                ("active", _) if source_artifact_revision_id == current.revision_id => {}
                ("invalidated", "ineligible") => {}
                _ => {
                    return Err(write_error(
                        "reflection_lifecycle_pattern_dependency_state_unsupported",
                    ))
                }
            }
            let unsupported_inbound: i64 = sqlx::query_scalar(
                "SELECT \
                   (SELECT COUNT(*) FROM artifact_dependencies WHERE source_artifact_id = ?) + \
                   (SELECT COUNT(*) FROM historical_artifact_dependencies \
                      WHERE source_artifact_id = ?)",
            )
            .bind(&dependent_artifact_id)
            .bind(&dependent_artifact_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| {
                migration_error("reflection_lifecycle_pattern_inbound_unreadable", error)
            })?;
            if unsupported_inbound != 0 {
                return Err(write_error(
                    "reflection_lifecycle_pattern_inbound_unsupported",
                ));
            }
            if closure.pattern_edges.insert(dependency_id, edge).is_some() {
                return Err(write_error("reflection_lifecycle_dependency_id_duplicate"));
            }
            continue;
        }

        if artifact_kind == "historical_question" && relationship == "historical_packet_item" {
            if source_artifact_revision_id != current.revision_id {
                return Err(write_error(
                    "reflection_lifecycle_historical_revision_not_current",
                ));
            }
            let historical_id: String = sqlx::query_scalar(
                "SELECT historical_artifact_id FROM historical_question_lifecycle_links \
                 WHERE artifact_id = ?",
            )
            .bind(&dependent_artifact_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|error| {
                migration_error("reflection_lifecycle_historical_link_unreadable", error)
            })?
            .ok_or_else(|| write_error("reflection_lifecycle_historical_link_missing"))?;
            if !normalized_historical.insert(historical_id) {
                return Err(write_error(
                    "reflection_lifecycle_historical_dependency_duplicate",
                ));
            }
            continue;
        }

        return Err(write_error(
            "reflection_lifecycle_inbound_dependency_unsupported",
        ));
    }

    let v4_rows: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
        "SELECT historical_artifact_id, source_entry_id, source_artifact_id, source_revision \
         FROM historical_artifact_dependencies WHERE source_artifact_id = ? \
         ORDER BY historical_artifact_id",
    )
    .bind(&current.artifact_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_lifecycle_v4_history_unreadable", error))?;
    let mut v4_historical = BTreeSet::new();
    for (historical_id, source_id, artifact_id, source_revision) in v4_rows {
        validate_identifier(&historical_id, "historical_artifact_id")?;
        if source_id != current.source_id
            || artifact_id.as_deref() != Some(current.artifact_id.as_str())
            || source_revision != current.projection_updated_at
            || !v4_historical.insert(historical_id)
        {
            return Err(write_error(
                "reflection_lifecycle_v4_historical_dependency_mismatch",
            ));
        }
    }
    if normalized_historical != v4_historical {
        return Err(write_error(
            "reflection_lifecycle_historical_representation_mismatch",
        ));
    }
    for historical_id in &normalized_historical {
        let represented: (i64, i64, i64) = sqlx::query_as(
            "SELECT \
               (SELECT COUNT(*) FROM historical_question_artifacts WHERE id = ?), \
               (SELECT COUNT(*) FROM historical_question_lifecycle_links \
                  WHERE historical_artifact_id = ?), \
               (SELECT COUNT(*) FROM historical_question_lifecycle_links l \
                  JOIN artifact_heads h ON h.id = l.artifact_id \
                  WHERE l.historical_artifact_id = ? \
                    AND h.artifact_kind = 'historical_question' \
                    AND h.lifecycle_state = 'active')",
        )
        .bind(historical_id)
        .bind(historical_id)
        .bind(historical_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| {
            migration_error(
                "reflection_lifecycle_historical_representation_unreadable",
                error,
            )
        })?;
        if represented != (1, 1, 1) {
            return Err(write_error(
                "reflection_lifecycle_historical_representation_incomplete",
            ));
        }
    }
    closure.historical_ids = normalized_historical;
    Ok(closure)
}

async fn append_pattern_invalidation_event(
    connection: &mut SqliteConnection,
    edge: &PatternDependentEdge,
    occurred_at: &str,
) -> Result<(), MigrationError> {
    let existing: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM artifact_lifecycle_events \
         WHERE artifact_id = ? AND subject_revision_id = ? \
           AND dependency_id = ? AND event_type = 'invalidated'",
    )
    .bind(&edge.artifact_id)
    .bind(&edge.revision_id)
    .bind(&edge.dependency_id)
    .fetch_one(&mut *connection)
    .await
    .map_err(|error| {
        migration_error(
            "reflection_lifecycle_pattern_invalidation_unreadable",
            error,
        )
    })?;
    if existing == 1 {
        return Ok(());
    }
    if existing != 0 {
        return Err(recovery_error(
            "reflection_lifecycle_pattern_invalidation_duplicate",
        ));
    }
    let domain = format!(
        "life-os/reflection-dependent-pattern-invalidated-event-id-v1:{}",
        edge.dependency_id
    );
    let id = event_id("v5le_", &domain, &edge.artifact_id, &edge.revision_id);
    sqlx::query(
        "INSERT INTO artifact_lifecycle_events (id, artifact_id, subject_revision_id, \
           related_revision_id, dependency_id, event_type, actor, reason_code, occurred_at) \
         VALUES (?, ?, ?, NULL, ?, 'invalidated', 'system', \
           'exact_reflection_revision_no_longer_current', ?)",
    )
    .bind(id)
    .bind(&edge.artifact_id)
    .bind(&edge.revision_id)
    .bind(&edge.dependency_id)
    .bind(occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_lifecycle_pattern_invalidation_failed", error))?;
    Ok(())
}

async fn invalidate_pattern_dependents(
    connection: &mut SqliteConnection,
    closure: &ReflectionDependentClosure,
    context: &ReflectionWriteContext<'_>,
) -> Result<Vec<String>, MigrationError> {
    let mut affected = BTreeSet::new();
    for edge in closure.pattern_edges.values() {
        append_pattern_invalidation_event(connection, edge, context.occurred_at).await?;
        match (
            edge.lifecycle_state.as_str(),
            edge.eligibility_state.as_str(),
        ) {
            ("active", _) => {
                if edge.current_revision_id.as_deref() != Some(edge.revision_id.as_str()) {
                    return Err(write_error("reflection_lifecycle_pattern_revision_stale"));
                }
                let updated = sqlx::query(
                    "UPDATE artifact_heads SET lifecycle_state = 'invalidated', \
                       eligibility_state = 'ineligible', \
                       eligibility_reason = 'exact_dependency_invalidated', updated_at = ? \
                     WHERE id = ? AND current_revision_id = ? AND artifact_kind = 'pattern' \
                       AND lifecycle_state = 'active'",
                )
                .bind(context.occurred_at)
                .bind(&edge.artifact_id)
                .bind(&edge.revision_id)
                .execute(&mut *connection)
                .await
                .map_err(|error| {
                    migration_error("reflection_lifecycle_pattern_head_update_failed", error)
                })?;
                if updated.rows_affected() != 1 {
                    return Err(write_error("reflection_lifecycle_pattern_revision_stale"));
                }
                let deleted = sqlx::query(
                    "DELETE FROM persisted_artifacts WHERE id = ? \
                       AND artifact_kind = 'pattern'",
                )
                .bind(&edge.artifact_id)
                .execute(&mut *connection)
                .await
                .map_err(|error| {
                    migration_error(
                        "reflection_lifecycle_pattern_projection_delete_failed",
                        error,
                    )
                })?;
                if deleted.rows_affected() != 1 {
                    return Err(recovery_error(
                        "reflection_lifecycle_pattern_projection_mismatch",
                    ));
                }
            }
            ("invalidated", "ineligible") => {
                let projection: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM persisted_artifacts WHERE id = ? \
                       AND artifact_kind = 'pattern'",
                )
                .bind(&edge.artifact_id)
                .fetch_one(&mut *connection)
                .await
                .map_err(|error| {
                    migration_error("reflection_lifecycle_pattern_projection_unreadable", error)
                })?;
                if projection != 0 {
                    return Err(recovery_error(
                        "reflection_lifecycle_invalidated_pattern_projection_present",
                    ));
                }
            }
            _ => {
                return Err(write_error(
                    "reflection_lifecycle_pattern_state_unsupported",
                ))
            }
        }
        affected.insert(edge.artifact_id.clone());
    }
    inject(
        context,
        ReflectionWriteFailurePoint::AfterOrdinaryInvalidation,
    )?;
    Ok(affected.into_iter().collect())
}

async fn cascade_historical_questions(
    connection: &mut SqliteConnection,
    closure: &ReflectionDependentClosure,
    context: &ReflectionWriteContext<'_>,
) -> Result<Vec<String>, MigrationError> {
    for historical_id in &closure.historical_ids {
        let identities: (String, String, String) = sqlx::query_as(
            "SELECT l.artifact_id, q.consent_id, q.transmission_id \
             FROM historical_question_lifecycle_links l \
             JOIN historical_question_artifacts q ON q.id = l.historical_artifact_id \
             WHERE l.historical_artifact_id = ?",
        )
        .bind(historical_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| {
            migration_error("reflection_lifecycle_historical_identity_unreadable", error)
        })?;
        if identities.0.as_str() != historical_id.as_str() {
            return Err(write_error(
                "reflection_lifecycle_historical_identity_mismatch",
            ));
        }
        let deleted = sqlx::query("DELETE FROM historical_question_artifacts WHERE id = ?")
            .bind(historical_id)
            .execute(&mut *connection)
            .await
            .map_err(|error| {
                migration_error("reflection_lifecycle_historical_delete_failed", error)
            })?;
        if deleted.rows_affected() != 1 {
            return Err(recovery_error(
                "reflection_lifecycle_historical_delete_identity_mismatch",
            ));
        }
        let remaining: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT \
               (SELECT COUNT(*) FROM historical_question_artifacts WHERE id = ?), \
               (SELECT COUNT(*) FROM historical_artifact_dependencies \
                  WHERE historical_artifact_id = ?), \
               (SELECT COUNT(*) FROM historical_question_lifecycle_links \
                  WHERE historical_artifact_id = ?), \
               (SELECT COUNT(*) FROM artifact_heads WHERE id = ?), \
               (SELECT COUNT(*) FROM historical_consent_events WHERE id = ?), \
               (SELECT COUNT(*) FROM historical_transmission_events WHERE id = ?)",
        )
        .bind(historical_id)
        .bind(historical_id)
        .bind(historical_id)
        .bind(&identities.0)
        .bind(&identities.1)
        .bind(&identities.2)
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| {
            migration_error(
                "reflection_lifecycle_historical_delete_reconcile_failed",
                error,
            )
        })?;
        if remaining != (0, 0, 0, 0, 0, 0) {
            return Err(recovery_error(
                "reflection_lifecycle_historical_delete_incomplete",
            ));
        }
    }
    inject(context, ReflectionWriteFailurePoint::AfterHistoricalCascade)?;
    Ok(closure.historical_ids.iter().cloned().collect())
}

async fn verify_historical_link_integrity(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    let counts: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT \
           (SELECT COUNT(*) FROM historical_question_artifacts), \
           (SELECT COUNT(*) FROM historical_question_lifecycle_links), \
           (SELECT COUNT(*) FROM artifact_heads WHERE artifact_kind = 'historical_question'), \
           (SELECT COUNT(*) FROM historical_question_lifecycle_links l \
              JOIN historical_question_artifacts q ON q.id = l.historical_artifact_id \
              JOIN artifact_heads h ON h.id = l.artifact_id \
              WHERE h.artifact_kind = 'historical_question')",
    )
    .fetch_one(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_lifecycle_historical_links_unreadable", error))?;
    if counts.0 != counts.1 || counts.1 != counts.2 || counts.2 != counts.3 {
        return Err(recovery_error(
            "reflection_lifecycle_historical_links_inconsistent",
        ));
    }
    Ok(())
}

async fn verify_lifecycle_database(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    verify_exact_pattern_v5(connection).await?;
    verify_historical_link_integrity(connection).await?;
    current_content_checks(connection).await?;
    integrity_checks(connection).await
}

async fn create_suggested(
    connection: &mut SqliteConnection,
    expected_source_revision_id: &str,
    prompt: SuggestedPromptInput,
    context: &ReflectionWriteContext<'_>,
    source_only: bool,
) -> Result<(String, String), MigrationError> {
    let evidence = validate_prompt(&prompt, source_only)?;
    exact_current_source(connection, &prompt.source_id, expected_source_revision_id).await?;
    if !source_only {
        validate_current_evidence(connection, &prompt.source_id, &evidence).await?;
    }
    let conflict: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM artifact_heads WHERE id = ?) + \
                (SELECT COUNT(*) FROM persisted_artifacts WHERE id = ?)",
    )
    .bind(&prompt.id)
    .bind(&prompt.id)
    .fetch_one(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_identity_check_failed", error))?;
    if conflict != 0 {
        return Err(write_error("reflection_identity_conflict"));
    }

    let content = content_value(
        &prompt.id,
        &prompt.source_id,
        &evidence,
        &prompt.question,
        None,
        &prompt.created_at,
    );
    let payload = canonical_json(&content)?;
    let digest = sha256_hex(payload.as_bytes());
    let revision_id = artifact_revision_id(&prompt.id, "reflection", &prompt.created_at, &digest);
    let provenance = prompt_provenance_value(&prompt.source_id, &prompt.provenance);
    let provenance_id = insert_provenance(connection, &provenance, &prompt.created_at).await?;
    inject(context, ReflectionWriteFailurePoint::AfterProvenance)?;
    insert_revision(
        connection,
        &prompt.id,
        &prompt.source_id,
        &revision_id,
        1,
        None,
        &prompt.provenance.origin,
        "created",
        &payload,
        &prompt.created_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterRevision)?;
    insert_content(connection, &revision_id, &payload).await?;
    inject(context, ReflectionWriteFailurePoint::AfterContent)?;
    sqlx::query(
        "INSERT INTO artifact_heads (id, source_id, artifact_kind, current_revision_id, \
           review_state, lifecycle_state, eligibility_state, eligibility_reason, created_at, updated_at) \
         VALUES (?, ?, 'reflection', ?, 'pending', 'active', 'ineligible', \
           'suggested_prompt_requires_user_response', ?, ?)",
    )
    .bind(&prompt.id)
    .bind(&prompt.source_id)
    .bind(&revision_id)
    .bind(&prompt.created_at)
    .bind(&prompt.created_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_head_insert_failed", error))?;
    link_provenance(connection, &revision_id, "prompt", &provenance_id).await?;
    inject(context, ReflectionWriteFailurePoint::AfterHead)?;
    insert_dependencies(
        connection,
        &prompt.id,
        &revision_id,
        &prompt.source_id,
        expected_source_revision_id,
        &evidence,
        None,
        &prompt.created_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterDependency)?;
    insert_lifecycle_event(
        connection,
        "life-os/reflection-suggested-event-id-v1",
        "created",
        "system",
        "reflection_prompt_suggested",
        &prompt.id,
        &revision_id,
        None,
        &prompt.created_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterLifecycle)?;
    let projection =
        v4_projection_value(&content, "suggested", &prompt.created_at, &provenance, None)?;
    write_projection(
        connection,
        &prompt.id,
        &prompt.source_id,
        &projection,
        &prompt.created_at,
        &prompt.created_at,
        true,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterProjection)?;
    Ok((prompt.id, revision_id))
}

#[allow(clippy::too_many_arguments)]
async fn save_response(
    connection: &mut SqliteConnection,
    source_id: &str,
    artifact_id: &str,
    expected_source_revision_id: &str,
    expected_artifact_revision_id: &str,
    expected_evidence: &[EvidenceRevisionRef],
    response: &str,
    context: &ReflectionWriteContext<'_>,
) -> Result<(String, String), MigrationError> {
    validate_text(response, "response")?;
    exact_current_source(connection, source_id, expected_source_revision_id).await?;
    let current = current_reflection(
        connection,
        source_id,
        artifact_id,
        expected_artifact_revision_id,
    )
    .await?;
    if current.review_state != "pending"
        || current.lifecycle_state != "active"
        || current.eligibility_state != "ineligible"
        || !matches!(
            current.serialization_version.as_str(),
            "canonical-json-v1" | "legacy-v4-raw"
        )
        || !matches!(
            current.authorship.as_str(),
            "ai" | "local_mock" | "legacy_unknown"
        )
        || current
            .payload
            .get("response")
            .is_some_and(|value| !value.is_null())
        || current.response_provenance.is_some()
    {
        return Err(write_error("reflection_first_response_not_allowed"));
    }
    let evidence = ensure_expected_evidence(connection, &current, expected_evidence).await?;
    let prompt_revision = if current.serialization_version == "legacy-v4-raw" {
        let closure = collect_dependent_closure(connection, &current).await?;
        if !closure.pattern_edges.is_empty() || !closure.historical_ids.is_empty() {
            return Err(write_error(
                "reflection_legacy_suggested_inbound_dependency_unsupported",
            ));
        }
        validate_legacy_reflection(
            connection,
            &current,
            expected_source_revision_id,
            &evidence,
            "suggested",
        )
        .await?
        .prompt_revision_id
    } else {
        validate_prompt_lineage(connection, &current).await?
    };
    let question = current
        .payload
        .get("question")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_question_missing"))?;
    let created_at = current
        .payload
        .get("createdAt")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_created_at_missing"))?;
    let content = content_value(
        artifact_id,
        source_id,
        &evidence,
        question,
        Some(response),
        created_at,
    );
    let payload = canonical_json(&content)?;
    let digest = sha256_hex(payload.as_bytes());
    let revision_id = artifact_revision_id(artifact_id, "reflection", context.occurred_at, &digest);
    let response_provenance =
        response_provenance_value(source_id, artifact_id, context.occurred_at);
    let response_provenance_id =
        insert_provenance(connection, &response_provenance, context.occurred_at).await?;
    inject(context, ReflectionWriteFailurePoint::AfterProvenance)?;
    insert_revision(
        connection,
        artifact_id,
        source_id,
        &revision_id,
        current.revision_number + 1,
        Some(&prompt_revision),
        "mixed",
        "answered",
        &payload,
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterRevision)?;
    insert_content(connection, &revision_id, &payload).await?;
    link_provenance(
        connection,
        &revision_id,
        "prompt",
        &current.prompt_provenance_id,
    )
    .await?;
    link_provenance(
        connection,
        &revision_id,
        "response",
        &response_provenance_id,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterContent)?;
    insert_dependencies(
        connection,
        artifact_id,
        &revision_id,
        source_id,
        expected_source_revision_id,
        &evidence,
        Some(&prompt_revision),
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterDependency)?;
    insert_lifecycle_event(
        connection,
        "life-os/reflection-answered-event-id-v1",
        "created",
        "user",
        "reflection_response_saved",
        artifact_id,
        &revision_id,
        Some(&current.revision_id),
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterLifecycle)?;
    let updated = sqlx::query(
        "UPDATE artifact_heads SET current_revision_id = ?, review_state = 'not_applicable', \
           lifecycle_state = 'active', eligibility_state = 'eligible', \
           eligibility_reason = 'answered_with_current_exact_dependencies', updated_at = ? \
         WHERE id = ? AND source_id = ? AND current_revision_id = ? \
           AND artifact_kind = 'reflection' AND review_state = 'pending' \
           AND lifecycle_state = 'active' AND eligibility_state = 'ineligible'",
    )
    .bind(&revision_id)
    .bind(context.occurred_at)
    .bind(artifact_id)
    .bind(source_id)
    .bind(&current.revision_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_answer_head_update_failed", error))?;
    if updated.rows_affected() != 1 {
        return Err(write_error("reflection_artifact_revision_stale"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterHead)?;
    let projection = v4_projection_value(
        &content,
        "answered",
        context.occurred_at,
        &current.prompt_provenance,
        Some(&response_provenance),
    )?;
    write_projection(
        connection,
        artifact_id,
        source_id,
        &projection,
        &current.created_at,
        context.occurred_at,
        false,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterProjection)?;
    Ok((artifact_id.into(), revision_id))
}

#[allow(clippy::too_many_arguments)]
async fn correct_response(
    connection: &mut SqliteConnection,
    source_id: &str,
    artifact_id: &str,
    expected_source_revision_id: &str,
    expected_artifact_revision_id: &str,
    expected_evidence: &[EvidenceRevisionRef],
    response: &str,
    context: &ReflectionWriteContext<'_>,
) -> Result<(String, String, Vec<String>, Vec<String>), MigrationError> {
    validate_text(response, "response")?;
    exact_current_source(connection, source_id, expected_source_revision_id).await?;
    let current = current_reflection(
        connection,
        source_id,
        artifact_id,
        expected_artifact_revision_id,
    )
    .await?;
    let canonical_allowed = current.serialization_version == "canonical-json-v1"
        && current.eligibility_state == "eligible"
        && current.authorship == "mixed"
        && current.response_provenance.is_some();
    let legacy_allowed = current.serialization_version == "legacy-v4-raw"
        && matches!(
            current.eligibility_state.as_str(),
            "eligible" | "ineligible"
        )
        && matches!(current.authorship.as_str(), "mixed" | "legacy_unknown");
    if current.review_state != "not_applicable"
        || current.lifecycle_state != "active"
        || !(canonical_allowed || legacy_allowed)
    {
        return Err(write_error("reflection_response_correction_not_allowed"));
    }
    let current_response = current
        .payload
        .get("response")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_response_missing"))?;
    if current_response == response {
        return Err(write_error("reflection_response_unchanged"));
    }
    let evidence = ensure_expected_evidence(connection, &current, expected_evidence).await?;
    let question = current
        .payload
        .get("question")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_question_missing"))?;
    let created_at = current
        .payload
        .get("createdAt")
        .and_then(Value::as_str)
        .ok_or_else(|| write_error("reflection_created_at_missing"))?;
    let prompt_revision = if current.serialization_version == "legacy-v4-raw" {
        validate_legacy_reflection(
            connection,
            &current,
            expected_source_revision_id,
            &evidence,
            "answered",
        )
        .await?
        .prompt_revision_id
    } else {
        validate_prompt_lineage(connection, &current).await?
    };
    let closure = collect_dependent_closure(connection, &current).await?;
    let content = content_value(
        artifact_id,
        source_id,
        &evidence,
        question,
        Some(response),
        created_at,
    );
    let payload = canonical_json(&content)?;
    let digest = sha256_hex(payload.as_bytes());
    let revision_id = artifact_revision_id(artifact_id, "reflection", context.occurred_at, &digest);
    let response_provenance =
        response_provenance_value(source_id, artifact_id, context.occurred_at);
    let response_provenance_id =
        insert_provenance(connection, &response_provenance, context.occurred_at).await?;
    inject(context, ReflectionWriteFailurePoint::AfterProvenance)?;
    insert_revision(
        connection,
        artifact_id,
        source_id,
        &revision_id,
        current.revision_number + 1,
        Some(&current.revision_id),
        "mixed",
        "corrected",
        &payload,
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterRevision)?;
    insert_content(connection, &revision_id, &payload).await?;
    link_provenance(
        connection,
        &revision_id,
        "prompt",
        &current.prompt_provenance_id,
    )
    .await?;
    link_provenance(
        connection,
        &revision_id,
        "response",
        &response_provenance_id,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterContent)?;
    insert_dependencies(
        connection,
        artifact_id,
        &revision_id,
        source_id,
        expected_source_revision_id,
        &evidence,
        Some(&prompt_revision),
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterDependency)?;
    insert_lifecycle_event(
        connection,
        "life-os/reflection-corrected-event-id-v1",
        "corrected",
        "user",
        "reflection_response_corrected",
        artifact_id,
        &revision_id,
        Some(&current.revision_id),
        context.occurred_at,
    )
    .await?;
    insert_lifecycle_event(
        connection,
        "life-os/reflection-superseded-event-id-v1",
        "superseded",
        "user",
        "reflection_response_superseded",
        artifact_id,
        &current.revision_id,
        Some(&revision_id),
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterLifecycle)?;
    let invalidated_patterns = invalidate_pattern_dependents(connection, &closure, context).await?;
    let deleted_historical = cascade_historical_questions(connection, &closure, context).await?;
    let updated = sqlx::query(
        "UPDATE artifact_heads SET current_revision_id = ?, review_state = 'not_applicable', \
           lifecycle_state = 'active', eligibility_state = 'eligible', \
           eligibility_reason = 'answered_with_current_exact_dependencies', updated_at = ? \
         WHERE id = ? AND source_id = ? AND current_revision_id = ? \
           AND artifact_kind = 'reflection' AND review_state = 'not_applicable' \
           AND lifecycle_state = 'active' AND eligibility_state = 'eligible'",
    )
    .bind(&revision_id)
    .bind(context.occurred_at)
    .bind(artifact_id)
    .bind(source_id)
    .bind(&current.revision_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_correction_head_update_failed", error))?;
    if updated.rows_affected() != 1 {
        return Err(write_error("reflection_artifact_revision_stale"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterHead)?;
    let projection = v4_projection_value(
        &content,
        "answered",
        context.occurred_at,
        &current.prompt_provenance,
        Some(&response_provenance),
    )?;
    write_projection(
        connection,
        artifact_id,
        source_id,
        &projection,
        &current.created_at,
        context.occurred_at,
        false,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterProjection)?;
    Ok((
        artifact_id.into(),
        revision_id,
        invalidated_patterns,
        deleted_historical,
    ))
}

#[allow(clippy::too_many_arguments)]
async fn delete_answered(
    connection: &mut SqliteConnection,
    source_id: &str,
    artifact_id: &str,
    expected_source_revision_id: &str,
    expected_artifact_revision_id: &str,
    expected_evidence: &[EvidenceRevisionRef],
    context: &ReflectionWriteContext<'_>,
) -> Result<(String, String, Vec<String>, Vec<String>), MigrationError> {
    exact_current_source(connection, source_id, expected_source_revision_id).await?;
    let current = current_reflection(
        connection,
        source_id,
        artifact_id,
        expected_artifact_revision_id,
    )
    .await?;
    if current.review_state != "not_applicable"
        || current.lifecycle_state != "active"
        || current.eligibility_state != "eligible"
        || current.serialization_version != "canonical-json-v1"
        || current.authorship != "mixed"
        || current.response_provenance.is_none()
        || current
            .payload
            .get("response")
            .and_then(Value::as_str)
            .is_none_or(|value| value.trim().is_empty())
    {
        return Err(write_error("reflection_answered_deletion_not_allowed"));
    }
    ensure_expected_evidence(connection, &current, expected_evidence).await?;
    validate_prompt_lineage(connection, &current).await?;
    let closure = collect_dependent_closure(connection, &current).await?;
    let content_revisions: Vec<String> = sqlx::query_scalar(
        "SELECT r.id FROM artifact_revisions r \
         JOIN artifact_revision_content c ON c.revision_id = r.id \
         WHERE r.artifact_id = ? ORDER BY r.revision_number",
    )
    .bind(artifact_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_deletion_content_scan_failed", error))?;
    let revision_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM artifact_revisions WHERE artifact_id = ?")
            .bind(artifact_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_deletion_revision_count_failed", error))?;
    if content_revisions.is_empty() || content_revisions.len() as i64 != revision_count {
        return Err(recovery_error("reflection_deletion_content_incomplete"));
    }

    insert_lifecycle_event(
        connection,
        "life-os/reflection-user-deleted-event-id-v1",
        "deleted",
        "user",
        "explicit_user_deletion",
        artifact_id,
        &current.revision_id,
        None,
        context.occurred_at,
    )
    .await?;
    for revision_id in &content_revisions {
        insert_lifecycle_event(
            connection,
            "life-os/reflection-user-deleted-content-purged-event-id-v1",
            "content_purged",
            "user",
            "user_deleted_artifact_content_purged",
            artifact_id,
            revision_id,
            None,
            context.occurred_at,
        )
        .await?;
    }
    inject(context, ReflectionWriteFailurePoint::AfterLifecycle)?;

    let invalidated_patterns = invalidate_pattern_dependents(connection, &closure, context).await?;
    let deleted_historical = cascade_historical_questions(connection, &closure, context).await?;

    let updated = sqlx::query(
        "UPDATE artifact_heads SET current_revision_id = NULL, \
           lifecycle_state = 'deleted', eligibility_state = 'ineligible', \
           eligibility_reason = 'explicit_user_deletion', updated_at = ? \
         WHERE id = ? AND source_id = ? AND current_revision_id = ? \
           AND artifact_kind = 'reflection' AND review_state = 'not_applicable' \
           AND lifecycle_state = 'active' AND eligibility_state = 'eligible'",
    )
    .bind(context.occurred_at)
    .bind(artifact_id)
    .bind(source_id)
    .bind(&current.revision_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_delete_head_failed", error))?;
    if updated.rows_affected() != 1 {
        return Err(write_error("reflection_artifact_revision_stale"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterHead)?;

    let tombstone_id = format!(
        "v5ts_{}",
        sha256_hex(
            format!("life-os/reflection-user-deleted-artifact-tombstone-id-v1\0{artifact_id}")
                .as_bytes()
        )
    );
    sqlx::query(
        "INSERT INTO content_tombstones (id, subject_type, source_id, \
           source_revision_id, artifact_id, artifact_revision_id, content_digest, \
           reason_code, purged_at) \
         VALUES (?, 'artifact', NULL, NULL, ?, NULL, NULL, \
           'user_deleted_artifact', ?)",
    )
    .bind(tombstone_id)
    .bind(artifact_id)
    .bind(context.occurred_at)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_tombstone_insert_failed", error))?;
    inject(context, ReflectionWriteFailurePoint::AfterTombstone)?;

    let purged = sqlx::query(
        "DELETE FROM artifact_revision_content WHERE revision_id IN ( \
           SELECT id FROM artifact_revisions WHERE artifact_id = ?)",
    )
    .bind(artifact_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_content_purge_failed", error))?;
    if purged.rows_affected() != content_revisions.len() as u64 {
        return Err(recovery_error("reflection_content_purge_identity_mismatch"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterPurge)?;

    let projected = sqlx::query(
        "DELETE FROM persisted_artifacts WHERE id = ? AND source_entry_id = ? \
           AND artifact_kind = 'reflection'",
    )
    .bind(artifact_id)
    .bind(source_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_projection_delete_failed", error))?;
    if projected.rows_affected() != 1 {
        return Err(recovery_error("reflection_projection_identity_mismatch"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterProjection)?;
    Ok((
        artifact_id.to_string(),
        current.revision_id,
        invalidated_patterns,
        deleted_historical,
    ))
}

#[allow(clippy::too_many_arguments)]
async fn skip_suggested(
    connection: &mut SqliteConnection,
    source_id: &str,
    artifact_id: &str,
    expected_source_revision_id: &str,
    expected_artifact_revision_id: &str,
    expected_evidence: &[EvidenceRevisionRef],
    context: &ReflectionWriteContext<'_>,
) -> Result<(String, String), MigrationError> {
    exact_current_source(connection, source_id, expected_source_revision_id).await?;
    let current = current_reflection(
        connection,
        source_id,
        artifact_id,
        expected_artifact_revision_id,
    )
    .await?;
    if current.review_state != "pending"
        || current.lifecycle_state != "active"
        || current.eligibility_state != "ineligible"
        || !matches!(
            current.serialization_version.as_str(),
            "canonical-json-v1" | "legacy-v4-raw"
        )
        || !matches!(
            current.authorship.as_str(),
            "ai" | "local_mock" | "legacy_unknown"
        )
        || current.response_provenance.is_some()
    {
        return Err(write_error("reflection_skip_not_allowed"));
    }
    let evidence = ensure_expected_evidence(connection, &current, expected_evidence).await?;
    if current.serialization_version == "legacy-v4-raw" {
        let closure = collect_dependent_closure(connection, &current).await?;
        if !closure.pattern_edges.is_empty() || !closure.historical_ids.is_empty() {
            return Err(write_error(
                "reflection_legacy_suggested_inbound_dependency_unsupported",
            ));
        }
        validate_legacy_reflection(
            connection,
            &current,
            expected_source_revision_id,
            &evidence,
            "suggested",
        )
        .await?;
    }
    insert_skip_event(
        connection,
        artifact_id,
        &current.revision_id,
        context.occurred_at,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterReview)?;
    let updated = sqlx::query(
        "UPDATE artifact_heads SET review_state = 'skipped', lifecycle_state = 'active', \
           eligibility_state = 'ineligible', eligibility_reason = 'explicitly_skipped', updated_at = ? \
         WHERE id = ? AND source_id = ? AND current_revision_id = ? \
           AND artifact_kind = 'reflection' AND review_state = 'pending' \
           AND lifecycle_state = 'active' AND eligibility_state = 'ineligible'",
    )
    .bind(context.occurred_at)
    .bind(artifact_id)
    .bind(source_id)
    .bind(&current.revision_id)
    .execute(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_skip_head_update_failed", error))?;
    if updated.rows_affected() != 1 {
        return Err(write_error("reflection_artifact_revision_stale"));
    }
    inject(context, ReflectionWriteFailurePoint::AfterHead)?;
    let projection = if current.serialization_version == "legacy-v4-raw" {
        legacy_terminal_projection(&current.payload, "skipped", context.occurred_at)?
    } else {
        v4_projection_value(
            &current.payload,
            "skipped",
            context.occurred_at,
            &current.prompt_provenance,
            None,
        )?
    };
    write_projection(
        connection,
        artifact_id,
        source_id,
        &projection,
        &current.created_at,
        context.occurred_at,
        false,
    )
    .await?;
    inject(context, ReflectionWriteFailurePoint::AfterProjection)?;
    Ok((artifact_id.into(), current.revision_id))
}

async fn apply_command(
    connection: &mut SqliteConnection,
    command: ReflectionWriteCommand,
    context: &ReflectionWriteContext<'_>,
) -> Result<(String, String, Vec<String>, Vec<String>), MigrationError> {
    match command {
        #[cfg(feature = "android-pilot-online")]
        ReflectionWriteCommand::CreateAnsweredModelTrial {
            expected_source_revision_id,
            prompt,
            response,
        } => {
            validate_text(&response, "response")?;
            // Only this atomic branch may create a source-only prompt.
            let source_only = is_source_only_model_prompt(&prompt_provenance_value(
                &prompt.source_id, &prompt.provenance,
            ));
            let expected_evidence_count = if source_only { 0 } else { 1 };
            if context.occurred_at <= prompt.created_at.as_str()
                || prompt.evidence.len() != expected_evidence_count
            {
                return Err(write_error("reflection_trial_binding_invalid"));
            }
            let source_id = prompt.source_id.clone();
            let evidence = prompt.evidence.clone();
            let (artifact_id, prompt_revision) =
                create_suggested(connection, &expected_source_revision_id, prompt, context, source_only).await?;
            let (artifact_id, revision_id) = save_response(connection, &source_id, &artifact_id,
                &expected_source_revision_id, &prompt_revision, &evidence, &response, context).await?;
            Ok((artifact_id, revision_id, Vec::new(), Vec::new()))
        }
        ReflectionWriteCommand::CreateSuggested {
            expected_source_revision_id,
            prompt,
        } => create_suggested(connection, &expected_source_revision_id, prompt, context, false)
            .await
            .map(|(artifact_id, revision_id)| (artifact_id, revision_id, Vec::new(), Vec::new())),
        ReflectionWriteCommand::CreateSuggestedBatch {
            expected_source_revision_id,
            prompts,
        } => {
            if prompts.is_empty() {
                return Err(write_error("reflection_batch_empty"));
            }
            let mut last = None;
            for prompt in prompts {
                last = Some(
                    create_suggested(connection, &expected_source_revision_id, prompt, context, false)
                        .await?,
                );
            }
            let (artifact_id, revision_id) = last.expect("non-empty prompt batch");
            Ok((artifact_id, revision_id, Vec::new(), Vec::new()))
        }
        ReflectionWriteCommand::SaveResponse {
            source_id,
            artifact_id,
            expected_source_revision_id,
            expected_artifact_revision_id,
            expected_evidence,
            response,
        } => save_response(
            connection,
            &source_id,
            &artifact_id,
            &expected_source_revision_id,
            &expected_artifact_revision_id,
            &expected_evidence,
            &response,
            context,
        )
        .await
        .map(|(artifact_id, revision_id)| (artifact_id, revision_id, Vec::new(), Vec::new())),
        ReflectionWriteCommand::CorrectResponse {
            source_id,
            artifact_id,
            expected_source_revision_id,
            expected_artifact_revision_id,
            expected_evidence,
            response,
        } => {
            correct_response(
                connection,
                &source_id,
                &artifact_id,
                &expected_source_revision_id,
                &expected_artifact_revision_id,
                &expected_evidence,
                &response,
                context,
            )
            .await
        }
        ReflectionWriteCommand::DeleteAnswered {
            source_id,
            artifact_id,
            expected_source_revision_id,
            expected_artifact_revision_id,
            expected_evidence,
        } => {
            delete_answered(
                connection,
                &source_id,
                &artifact_id,
                &expected_source_revision_id,
                &expected_artifact_revision_id,
                &expected_evidence,
                context,
            )
            .await
        }
        ReflectionWriteCommand::SkipSuggested {
            source_id,
            artifact_id,
            expected_source_revision_id,
            expected_artifact_revision_id,
            expected_evidence,
        } => skip_suggested(
            connection,
            &source_id,
            &artifact_id,
            &expected_source_revision_id,
            &expected_artifact_revision_id,
            &expected_evidence,
            context,
        )
        .await
        .map(|(artifact_id, revision_id)| (artifact_id, revision_id, Vec::new(), Vec::new())),
    }
}

pub(super) async fn verify_reflection_projection(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    let heads = sqlx::query(
        "SELECT h.id, h.source_id, h.current_revision_id, h.review_state, h.lifecycle_state, \
                h.eligibility_state, h.created_at, h.updated_at \
         FROM artifact_heads h WHERE h.artifact_kind = 'reflection' ORDER BY h.id",
    )
    .fetch_all(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_heads_unreadable", error))?;
    let mut projected = 0_i64;
    for head in heads {
        let artifact_id: String = head.get(0);
        let source_id: String = head.get(1);
        let revision_id: Option<String> = head.get(2);
        let review_state: String = head.get(3);
        let lifecycle_state: String = head.get(4);
        let eligibility_state: String = head.get(5);
        if lifecycle_state == "deleted" {
            if revision_id.is_some()
                || review_state != "not_applicable"
                || eligibility_state != "ineligible"
            {
                return Err(recovery_error("reflection_deleted_head_mismatch"));
            }
            let facts: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
                "SELECT \
                   (SELECT COUNT(*) FROM artifact_revisions WHERE artifact_id = ?), \
                   (SELECT COUNT(*) FROM artifact_revision_content c \
                      JOIN artifact_revisions r ON r.id = c.revision_id \
                      WHERE r.artifact_id = ?), \
                   (SELECT COUNT(*) FROM artifact_revision_provenance p \
                      JOIN artifact_revisions r ON r.id = p.artifact_revision_id \
                      WHERE r.artifact_id = ?), \
                   (SELECT COUNT(*) FROM artifact_lifecycle_events \
                      WHERE artifact_id = ? AND event_type = 'deleted' \
                        AND actor = 'user' AND reason_code = 'explicit_user_deletion'), \
                   (SELECT COUNT(*) FROM artifact_lifecycle_events \
                      WHERE artifact_id = ? AND event_type = 'content_purged' \
                        AND reason_code = 'user_deleted_artifact_content_purged'), \
                   (SELECT COUNT(*) FROM content_tombstones \
                      WHERE artifact_id = ? AND subject_type = 'artifact' \
                        AND artifact_revision_id IS NULL AND content_digest IS NULL \
                        AND reason_code = 'user_deleted_artifact')",
            )
            .bind(&artifact_id)
            .bind(&artifact_id)
            .bind(&artifact_id)
            .bind(&artifact_id)
            .bind(&artifact_id)
            .bind(&artifact_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_deleted_facts_unreadable", error))?;
            let projection: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM persisted_artifacts WHERE id = ? \
                   AND source_entry_id = ? AND artifact_kind = 'reflection'",
            )
            .bind(&artifact_id)
            .bind(&source_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_deleted_projection_unreadable", error))?;
            if facts.0 == 0
                || facts.1 != 0
                || facts.2 == 0
                || facts.3 != 1
                || facts.4 != facts.0
                || facts.5 != 1
                || projection != 0
            {
                return Err(recovery_error("reflection_deleted_facts_mismatch"));
            }
            continue;
        }
        if lifecycle_state == "invalidated" {
            let revision_id = revision_id
                .ok_or_else(|| recovery_error("reflection_invalidated_revision_missing"))?;
            if eligibility_state != "ineligible" {
                return Err(recovery_error(
                    "reflection_invalidated_eligibility_mismatch",
                ));
            }
            let retained: Option<(String, String, i64)> = sqlx::query_as(
                "SELECT r.content_digest, c.payload, c.byte_length \
                 FROM artifact_revisions r \
                 JOIN artifact_revision_content c ON c.revision_id = r.id \
                 WHERE r.id = ? AND r.artifact_id = ?",
            )
            .bind(&revision_id)
            .bind(&artifact_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_invalidated_content_unreadable", error))?;
            let (digest, content, byte_length) =
                retained.ok_or_else(|| recovery_error("reflection_invalidated_content_missing"))?;
            if digest != sha256_hex(content.as_bytes()) || byte_length != content.len() as i64 {
                return Err(recovery_error(
                    "reflection_invalidated_content_digest_mismatch",
                ));
            }
            let facts: (i64, i64, i64) = sqlx::query_as(
                "SELECT \
                   (SELECT COUNT(*) FROM persisted_artifacts \
                     WHERE id = ? AND source_entry_id = ? AND artifact_kind = 'reflection'), \
                   (SELECT COUNT(*) FROM artifact_revision_provenance \
                     WHERE artifact_revision_id = ?), \
                   (SELECT COUNT(*) FROM artifact_lifecycle_events e \
                     JOIN artifact_dependencies d ON d.id = e.dependency_id \
                     JOIN artifact_heads s ON s.id = d.source_artifact_id \
                     WHERE e.artifact_id = ? AND e.subject_revision_id = ? \
                       AND e.event_type = 'invalidated' \
                       AND d.dependent_artifact_id = ? AND d.dependent_revision_id = ? \
                       AND d.relationship_type = 'uses_evidence' \
                       AND (s.current_revision_id <> d.source_artifact_revision_id \
                         OR s.current_revision_id IS NULL OR s.lifecycle_state <> 'active' \
                         OR s.eligibility_state <> 'eligible'))",
            )
            .bind(&artifact_id)
            .bind(&source_id)
            .bind(&revision_id)
            .bind(&artifact_id)
            .bind(&revision_id)
            .bind(&artifact_id)
            .bind(&revision_id)
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_invalidated_facts_unreadable", error))?;
            let eligibility_reason: String =
                sqlx::query_scalar("SELECT eligibility_reason FROM artifact_heads WHERE id = ?")
                    .bind(&artifact_id)
                    .fetch_one(&mut *connection)
                    .await
                    .map_err(|error| {
                        migration_error("reflection_invalidated_reason_unreadable", error)
                    })?;
            let source_invalidated =
                if eligibility_reason == "source_experience_revision_superseded" {
                    super::experience_write::verify_source_caused_invalidation(
                        connection,
                        &artifact_id,
                        &revision_id,
                        &source_id,
                        &head.get::<String, _>(7),
                    )
                    .await?
                } else {
                    false
                };
            let evidence_invalidated =
                eligibility_reason == "exact_dependency_invalidated" && facts.2 > 0;
            if facts.0 != 0 || facts.1 == 0 || source_invalidated == evidence_invalidated {
                return Err(recovery_error("reflection_invalidated_facts_mismatch"));
            }
            continue;
        }
        if lifecycle_state != "active" {
            return Err(recovery_error("reflection_lifecycle_unsupported"));
        }
        let revision_id =
            revision_id.ok_or_else(|| recovery_error("reflection_active_revision_missing"))?;
        let revision: Option<(String, String, String, String, i64)> = sqlx::query_as(
            "SELECT r.serialization_version, r.authorship, r.content_digest, c.payload, c.byte_length \
             FROM artifact_revisions r JOIN artifact_revision_content c ON c.revision_id = r.id \
             WHERE r.id = ? AND r.artifact_id = ?",
        )
        .bind(&revision_id)
        .bind(&artifact_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_revision_unreadable", error))?;
        let (serialization, authorship, digest, content, byte_length) =
            revision.ok_or_else(|| recovery_error("reflection_active_content_missing"))?;
        if digest != sha256_hex(content.as_bytes()) || byte_length != content.len() as i64 {
            return Err(recovery_error("reflection_content_digest_mismatch"));
        }
        let projection: Option<(String, String, String)> = sqlx::query_as(
            "SELECT payload, created_at, updated_at FROM persisted_artifacts \
             WHERE id = ? AND source_entry_id = ? AND artifact_kind = 'reflection'",
        )
        .bind(&artifact_id)
        .bind(&source_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_projection_unreadable", error))?;
        let (projection, created_at, updated_at) =
            projection.ok_or_else(|| recovery_error("reflection_projection_missing"))?;
        projected += 1;
        if created_at != head.get::<String, _>(6) || updated_at != head.get::<String, _>(7) {
            return Err(recovery_error("reflection_projection_timestamp_mismatch"));
        }
        if serialization == "legacy-v4-raw" {
            if content.as_bytes() == projection.as_bytes() {
                continue;
            }
            if review_state != "skipped" || eligibility_state != "ineligible" {
                return Err(recovery_error("reflection_legacy_projection_mismatch"));
            }
            let content_value: Value = serde_json::from_str(&content)
                .map_err(|error| migration_error("reflection_legacy_content_malformed", error))?;
            let projected_value: Value = serde_json::from_str(&projection).map_err(|error| {
                migration_error("reflection_legacy_projection_malformed", error)
            })?;
            let expected =
                legacy_terminal_projection(&content_value, "skipped", &head.get::<String, _>(7))?;
            if projected_value != expected {
                return Err(recovery_error("reflection_legacy_skip_projection_mismatch"));
            }
            let exact_skip: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM artifact_review_events WHERE artifact_id = ? \
                   AND subject_revision_id = ? AND decision = 'skipped' AND actor = 'user' \
                   AND event_origin = 'explicit_user_action' AND occurred_at = ? \
                   AND timestamp_quality = 'exact_action_time'",
            )
            .bind(&artifact_id)
            .bind(&revision_id)
            .bind(head.get::<String, _>(7))
            .fetch_one(&mut *connection)
            .await
            .map_err(|error| migration_error("reflection_legacy_skip_unreadable", error))?;
            if exact_skip != 1 {
                return Err(recovery_error("reflection_legacy_skip_event_mismatch"));
            }
            continue;
        }
        if serialization != "canonical-json-v1" {
            return Err(recovery_error(
                "reflection_serialization_version_unsupported",
            ));
        }
        let content_value: Value = serde_json::from_str(&content)
            .map_err(|error| migration_error("reflection_content_malformed", error))?;
        let projection_value: Value = serde_json::from_str(&projection)
            .map_err(|error| migration_error("reflection_projection_malformed", error))?;
        for key in [
            "createdAt",
            "id",
            "question",
            "sourceEntryId",
            "sourceEvidenceIds",
        ] {
            if content_value.get(key) != projection_value.get(key) {
                return Err(recovery_error(format!(
                    "reflection_projection_field_mismatch:{key}"
                )));
            }
        }
        let prompt_rows = sqlx::query(
            "SELECT p.canonical_payload FROM artifact_revision_provenance rp \
             JOIN provenance_records p ON p.id = rp.provenance_id \
             WHERE rp.artifact_revision_id = ? AND rp.role = 'prompt'",
        )
        .bind(&revision_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_prompt_provenance_unreadable", error))?;
        if prompt_rows.len() != 1 {
            return Err(recovery_error(
                "reflection_prompt_provenance_count_mismatch",
            ));
        }
        let prompt_provenance: Value = serde_json::from_str(&prompt_rows[0].get::<String, _>(0))
            .map_err(|error| migration_error("reflection_prompt_provenance_malformed", error))?;
        if projection_value.get("promptProvenance") != Some(&prompt_provenance) {
            return Err(recovery_error(
                "reflection_prompt_provenance_projection_mismatch",
            ));
        }
        let response_rows = sqlx::query(
            "SELECT p.canonical_payload FROM artifact_revision_provenance rp \
             JOIN provenance_records p ON p.id = rp.provenance_id \
             WHERE rp.artifact_revision_id = ? AND rp.role = 'response'",
        )
        .bind(&revision_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_response_provenance_unreadable", error))?;
        let expected_status = match (review_state.as_str(), eligibility_state.as_str()) {
            ("pending", "ineligible") => {
                if !matches!(authorship.as_str(), "ai" | "local_mock")
                    || content_value
                        .get("response")
                        .is_some_and(|value| !value.is_null())
                    || !response_rows.is_empty()
                {
                    return Err(recovery_error("reflection_suggested_state_mismatch"));
                }
                "suggested"
            }
            ("skipped", "ineligible") => {
                if !matches!(authorship.as_str(), "ai" | "local_mock")
                    || content_value
                        .get("response")
                        .is_some_and(|value| !value.is_null())
                    || !response_rows.is_empty()
                {
                    return Err(recovery_error("reflection_skipped_state_mismatch"));
                }
                let reviews: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM artifact_review_events WHERE artifact_id = ? \
                     AND subject_revision_id = ? AND decision = 'skipped'",
                )
                .bind(&artifact_id)
                .bind(&revision_id)
                .fetch_one(&mut *connection)
                .await
                .map_err(|error| migration_error("reflection_skip_review_unreadable", error))?;
                if reviews != 1 {
                    return Err(recovery_error("reflection_skip_review_missing"));
                }
                "skipped"
            }
            ("not_applicable", "eligible") => {
                let response = content_value
                    .get("response")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .ok_or_else(|| recovery_error("reflection_answer_response_missing"))?;
                if response.is_empty() || authorship != "mixed" || response_rows.len() != 1 {
                    return Err(recovery_error("reflection_answer_state_mismatch"));
                }
                let response_provenance: Value =
                    serde_json::from_str(&response_rows[0].get::<String, _>(0)).map_err(
                        |error| migration_error("reflection_response_provenance_malformed", error),
                    )?;
                if response_provenance.get("origin").and_then(Value::as_str) != Some("user")
                    || projection_value.get("responseProvenance") != Some(&response_provenance)
                    || projection_value.get("response") != content_value.get("response")
                {
                    return Err(recovery_error(
                        "reflection_response_provenance_projection_mismatch",
                    ));
                }
                let prompt_targets: Vec<String> = sqlx::query_scalar(
                    "SELECT source_artifact_revision_id FROM artifact_dependencies \
                     WHERE dependent_artifact_id = ? \
                     AND dependent_revision_id = ? AND relationship_type = 'answers_prompt' \
                     AND source_artifact_id = ?",
                )
                .bind(&artifact_id)
                .bind(&revision_id)
                .bind(&artifact_id)
                .fetch_all(&mut *connection)
                .await
                .map_err(|error| migration_error("reflection_answers_prompt_unreadable", error))?;
                if prompt_targets.len() != 1 {
                    return Err(recovery_error("reflection_answers_prompt_mismatch"));
                }
                let initial: Option<(String, String, String)> = sqlx::query_as(
                    "SELECT c.payload, rp.provenance_id, r.serialization_version FROM artifact_revisions r \
                     JOIN artifact_revision_content c ON c.revision_id = r.id \
                     JOIN artifact_revision_provenance rp ON rp.artifact_revision_id = r.id \
                       AND rp.role = 'prompt' \
                     WHERE r.id = ? AND r.artifact_id = ? AND r.revision_number = 1",
                )
                .bind(&prompt_targets[0])
                .bind(&artifact_id)
                .fetch_optional(&mut *connection)
                .await
                .map_err(|error| {
                    migration_error("reflection_initial_prompt_verification_failed", error)
                })?;
                let (initial_payload, initial_provenance_id, initial_serialization) =
                    initial.ok_or_else(|| recovery_error("reflection_initial_prompt_missing"))?;
                let initial_payload: Value =
                    serde_json::from_str(&initial_payload).map_err(|error| {
                        migration_error("reflection_initial_prompt_malformed", error)
                    })?;
                let current_prompt_provenance_id: String = sqlx::query_scalar(
                    "SELECT provenance_id FROM artifact_revision_provenance \
                     WHERE artifact_revision_id = ? AND role = 'prompt'",
                )
                .bind(&revision_id)
                .fetch_one(&mut *connection)
                .await
                .map_err(|error| {
                    migration_error("reflection_prompt_provenance_id_unreadable", error)
                })?;
                for key in [
                    "createdAt",
                    "id",
                    "question",
                    "sourceEntryId",
                    "sourceEvidenceIds",
                ] {
                    if initial_payload.get(key) != content_value.get(key) {
                        return Err(recovery_error(format!(
                            "reflection_prompt_lineage_mismatch:{key}"
                        )));
                    }
                }
                if (initial_serialization != "legacy-v4-raw"
                    && initial_payload
                        .get("response")
                        .is_some_and(|value| !value.is_null()))
                    || initial_provenance_id != current_prompt_provenance_id
                {
                    return Err(recovery_error("reflection_prompt_lineage_mismatch"));
                }
                "answered"
            }
            _ => return Err(recovery_error("reflection_review_eligibility_mismatch")),
        };
        if projection_value.get("status").and_then(Value::as_str) != Some(expected_status) {
            return Err(recovery_error("reflection_projection_status_mismatch"));
        }
        let source_dependencies: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM artifact_dependencies d JOIN source_heads h \
             ON h.current_revision_id = d.source_revision_id AND h.id = ? \
             WHERE d.dependent_artifact_id = ? AND d.dependent_revision_id = ? \
               AND d.relationship_type = 'derived_from_experience'",
        )
        .bind(&source_id)
        .bind(&artifact_id)
        .bind(&revision_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_source_dependency_unreadable", error))?;
        if source_dependencies != 1 {
            return Err(recovery_error("reflection_source_dependency_mismatch"));
        }
        let evidence_dependencies: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM artifact_dependencies d JOIN artifact_heads h \
               ON h.id = d.source_artifact_id AND h.current_revision_id = d.source_artifact_revision_id \
             WHERE d.dependent_artifact_id = ? AND d.dependent_revision_id = ? \
               AND d.relationship_type = 'uses_evidence' AND h.source_id = ? \
               AND h.artifact_kind = 'evidence' AND h.review_state = 'confirmed' \
               AND h.lifecycle_state = 'active' AND h.eligibility_state = 'eligible'",
        )
        .bind(&artifact_id)
        .bind(&revision_id)
        .bind(&source_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(|error| migration_error("reflection_evidence_dependencies_unreadable", error))?;
        let represented = content_value
            .get("sourceEvidenceIds")
            .and_then(Value::as_array)
            .map(|items| items.len() as i64)
            .ok_or_else(|| recovery_error("reflection_evidence_ids_missing"))?;
        let source_only = is_source_only_model_prompt(&prompt_provenance);
        if evidence_dependencies != represented || ((represented == 0) != source_only)
            || (source_only && expected_status != "answered") {
            return Err(recovery_error("reflection_evidence_dependencies_mismatch"));
        }
        if source_only {
            let stray: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM artifact_dependencies WHERE dependent_artifact_id = ? AND relationship_type = 'uses_evidence'")
                .bind(&artifact_id).fetch_one(&mut *connection).await
                .map_err(|error| migration_error("reflection_evidence_dependencies_unreadable", error))?;
            if stray != 0 {
                return Err(recovery_error("reflection_evidence_dependencies_mismatch"));
            }
        }
    }
    let projection_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM persisted_artifacts WHERE artifact_kind = 'reflection'",
    )
    .fetch_one(&mut *connection)
    .await
    .map_err(|error| migration_error("reflection_projection_count_failed", error))?;
    if projection_count != projected {
        return Err(recovery_error("reflection_projection_count_mismatch"));
    }
    Ok(())
}

pub(super) async fn verify_exact_reflection_v5(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    verify_exact_evidence_v5(connection).await?;
    verify_reflection_projection(connection).await
}

pub(super) async fn verify_exact_reflection_v5_direct(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    verify_exact_evidence_v5_direct(connection).await?;
    verify_reflection_projection(connection).await
}

async fn prepare_write(
    connection: &mut SqliteConnection,
    command: ReflectionWriteCommand,
    context: &ReflectionWriteContext<'_>,
    direct: bool,
) -> Result<ReflectionWriteOutcome, MigrationError> {
    insert_guard(connection, context).await?;
    let (artifact_id, revision_id, invalidated_pattern_ids, deleted_historical_artifact_ids) =
        apply_command(connection, command, context).await?;
    verify_reflection_projection(connection).await?;
    current_content_checks(connection).await?;
    integrity_checks(connection).await?;
    inject(context, ReflectionWriteFailurePoint::AfterReconciliation)?;
    remove_guard(connection, context).await?;
    verify_origin(connection, direct).await?;
    let post_manifest = operation_manifest(connection).await?;
    Ok(ReflectionWriteOutcome {
        artifact_id,
        revision_id,
        invalidated_pattern_ids,
        deleted_historical_artifact_ids,
        operation_manifest: post_manifest,
    })
}

async fn verify_read_only_origin(
    path: &Path,
    expected_manifest: &str,
    direct: bool,
) -> Result<(), MigrationError> {
    let mut connection = connect(path, true).await?;
    verify_origin(&mut connection, direct).await?;
    let actual = operation_manifest(&mut connection).await?;
    if actual != expected_manifest {
        return Err(recovery_error("reflection_operation_manifest_mismatch"));
    }
    Ok(())
}

async fn execute_with_adapter_origin<A: CommitOutcomeAdapter>(
    path: &Path,
    command: ReflectionWriteCommand,
    context: ReflectionWriteContext<'_>,
    adapter: &A,
    direct: bool,
) -> Result<ReflectionWriteOutcome, MigrationError> {
    let mut connection = connect(path, false).await?;
    verify_origin(&mut connection, direct).await?;
    let pre_manifest = operation_manifest(&mut connection).await?;
    raw_sql("BEGIN IMMEDIATE")
        .execute(&mut connection)
        .await
        .map_err(|error| migration_error("reflection_begin_failed", error))?;
    let prepared = match prepare_write(&mut connection, command, &context, direct).await {
        Ok(prepared) => prepared,
        Err(error) => {
            let rollback = adapter.rollback(&mut connection).await;
            connection.close().await.map_err(|close_error| {
                recovery_error(format!("reflection_close_failed:{close_error}"))
            })?;
            verify_read_only_origin(path, &pre_manifest, direct)
                .await
                .map_err(|verify| {
                    recovery_error(format!(
                        "reflection_precommit_state_unverified:{}:{rollback:?}",
                        verify.code
                    ))
                })?;
            return Err(error);
        }
    };
    match adapter.commit(&mut connection).await {
        CommitAttemptOutcome::Committed => {
            connection
                .close()
                .await
                .map_err(|error| recovery_error(format!("reflection_close_failed:{error}")))?;
            verify_read_only_origin(path, &prepared.operation_manifest, direct).await?;
            Ok(prepared)
        }
        CommitAttemptOutcome::DefinitelyNotCommitted { error_class } => {
            let rollback = adapter.rollback(&mut connection).await;
            connection
                .close()
                .await
                .map_err(|error| recovery_error(format!("reflection_close_failed:{error}")))?;
            verify_read_only_origin(path, &pre_manifest, direct)
                .await
                .map_err(|verify| {
                    recovery_error(format!(
                        "reflection_definite_noncommit_unverified:{error_class}:{}:{rollback:?}",
                        verify.code
                    ))
                })?;
            Err(write_error(format!(
                "reflection_commit_definitely_not_committed:{error_class}"
            )))
        }
        CommitAttemptOutcome::OutcomeUnknown { error_class } => {
            connection
                .close()
                .await
                .map_err(|error| recovery_error(format!("reflection_close_failed:{error}")))?;
            if verify_read_only_origin(path, &prepared.operation_manifest, direct)
                .await
                .is_ok()
            {
                return Ok(prepared);
            }
            if verify_read_only_origin(path, &pre_manifest, direct)
                .await
                .is_ok()
            {
                return Err(write_error(format!(
                    "reflection_commit_outcome_unknown_unchanged:{error_class}"
                )));
            }
            Err(recovery_error(format!(
                "reflection_commit_outcome_unknown:{error_class}"
            )))
        }
    }
}

pub(super) async fn execute_disposable(
    path: &Path,
    command: ReflectionWriteCommand,
    context: ReflectionWriteContext<'_>,
) -> Result<ReflectionWriteOutcome, MigrationError> {
    execute_with_adapter(path, command, context, &SqlCommitOutcomeAdapter).await
}

async fn verify_origin(
    connection: &mut SqliteConnection,
    direct: bool,
) -> Result<(), MigrationError> {
    if direct {
        verify_lifecycle_database_direct(connection).await
    } else {
        verify_lifecycle_database(connection).await
    }
}

async fn execute_with_adapter<A: CommitOutcomeAdapter>(
    path: &Path,
    command: ReflectionWriteCommand,
    context: ReflectionWriteContext<'_>,
    adapter: &A,
) -> Result<ReflectionWriteOutcome, MigrationError> {
    execute_with_adapter_origin(path, command, context, adapter, false).await
}

pub(super) async fn execute_direct_fresh(
    path: &Path,
    command: ReflectionWriteCommand,
    context: ReflectionWriteContext<'_>,
) -> Result<ReflectionWriteOutcome, MigrationError> {
    execute_with_adapter_origin(path, command, context, &SqlCommitOutcomeAdapter, true).await
}

async fn verify_lifecycle_database_direct(
    connection: &mut SqliteConnection,
) -> Result<(), MigrationError> {
    super::pattern_write::verify_exact_pattern_v5_direct(connection).await?;
    verify_historical_link_integrity(connection).await?;
    current_content_checks(connection).await?;
    integrity_checks(connection).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use tempfile::TempDir;

    const V4_FIXTURE: &str = include_str!("../tests/fixtures/schema_v5/v4.sql");
    const SOURCE_ID: &str = "fixture-v4-history";
    const EVIDENCE_ID: &str = "fixture-v4-evidence";
    const STARTED_AT: &str = "2026-07-31T01:00:00.000Z";
    const COMMITTED_AT: &str = "2026-07-31T01:00:01.000Z";
    type TestDependencyRow = (String, Option<String>, Option<String>, Option<String>);

    async fn exact_v5_fixture() -> (TempDir, std::path::PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("life-os.db");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true);
        let mut connection = SqliteConnection::connect_with(&options).await.unwrap();
        raw_sql(V4_FIXTURE).execute(&mut connection).await.unwrap();
        let expected_source_manifest_digest = manifest(&mut connection, &SOURCE_TABLE_MANIFESTS)
            .await
            .unwrap();
        drop(connection);
        migrate_disposable_v4(MigrationRequest {
            path: &path,
            expected_source_manifest_digest,
            started_at: STARTED_AT,
            committed_at: COMMITTED_AT,
            backup_id: Some("slice4b2-fixture-backup"),
            failure_point: FailurePoint::None,
        })
        .await
        .unwrap();
        (directory, path)
    }

    fn legacy_reflection_payload(id: &str, status: &str, extra_field: bool) -> String {
        let answered = status == "answered";
        let mut payload = json!({
            "createdAt": "2026-01-01T00:00:03.000Z",
            "id": id,
            "promptProvenance": {
                "generatedAt": "2026-01-01T00:00:03.000Z",
                "harnessVersion": "harness-v1",
                "model": null,
                "origin": "local_mock",
                "promptVersion": "reflection-v1",
                "provider": "mock",
                "sourceArtifactIds": [EVIDENCE_ID],
                "sourceEntryId": SOURCE_ID
            },
            "question": "What stayed with you?",
            "sourceEntryId": SOURCE_ID,
            "sourceEvidenceIds": [EVIDENCE_ID],
            "status": status,
            "updatedAt": if answered {
                "2026-01-01T00:00:04.000Z"
            } else {
                "2026-01-01T00:00:03.000Z"
            }
        });
        if answered {
            payload["response"] = Value::String("Legacy user response.".into());
            payload["responseProvenance"] = json!({
                "generatedAt": "2026-01-01T00:00:04.000Z",
                "origin": "user",
                "sourceArtifactIds": [id],
                "sourceEntryId": SOURCE_ID
            });
        }
        if extra_field {
            payload
                .as_object_mut()
                .unwrap()
                .insert("futureField".into(), Value::String("unsupported".into()));
        }
        serde_json::to_string_pretty(&payload).unwrap()
    }

    async fn exact_v5_legacy_reflection_fixture(
        id: &str,
        status: &str,
        extra_field: bool,
    ) -> (TempDir, std::path::PathBuf, String) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("life-os.db");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true);
        let mut connection = SqliteConnection::connect_with(&options).await.unwrap();
        raw_sql(V4_FIXTURE).execute(&mut connection).await.unwrap();
        let raw = legacy_reflection_payload(id, status, extra_field);
        sqlx::query(
            "INSERT INTO persisted_artifacts \
             (id, source_entry_id, artifact_kind, payload, created_at, updated_at) \
             VALUES (?, ?, 'reflection', ?, '2026-01-01T00:00:03.000Z', ?)",
        )
        .bind(id)
        .bind(SOURCE_ID)
        .bind(&raw)
        .bind(if status == "answered" {
            "2026-01-01T00:00:04.000Z"
        } else {
            "2026-01-01T00:00:03.000Z"
        })
        .execute(&mut connection)
        .await
        .unwrap();
        let expected_source_manifest_digest = manifest(&mut connection, &SOURCE_TABLE_MANIFESTS)
            .await
            .unwrap();
        drop(connection);
        migrate_disposable_v4(MigrationRequest {
            path: &path,
            expected_source_manifest_digest,
            started_at: STARTED_AT,
            committed_at: COMMITTED_AT,
            backup_id: Some("slice4c6b-reflection-fixture-backup"),
            failure_point: FailurePoint::None,
        })
        .await
        .unwrap();
        let mut read_only = connect(&path, true).await.unwrap();
        verify_exact_reflection_v5(&mut read_only).await.unwrap();
        (directory, path, raw)
    }

    async fn artifact_revision(path: &Path, id: &str) -> String {
        let mut connection = connect(path, true).await.unwrap();
        sqlx::query_scalar("SELECT current_revision_id FROM artifact_heads WHERE id=?")
            .bind(id)
            .fetch_one(&mut connection)
            .await
            .unwrap()
    }

    async fn source_revision(path: &Path) -> String {
        let mut connection = connect(path, true).await.unwrap();
        sqlx::query_scalar("SELECT current_revision_id FROM source_heads WHERE id = ?")
            .bind(SOURCE_ID)
            .fetch_one(&mut connection)
            .await
            .unwrap()
    }

    async fn evidence_ref(path: &Path) -> EvidenceRevisionRef {
        let mut connection = connect(path, true).await.unwrap();
        EvidenceRevisionRef {
            artifact_id: EVIDENCE_ID.into(),
            revision_id: sqlx::query_scalar(
                "SELECT current_revision_id FROM artifact_heads WHERE id = ? \
                 AND artifact_kind = 'evidence' AND review_state = 'confirmed' \
                 AND lifecycle_state = 'active' AND eligibility_state = 'eligible'",
            )
            .bind(EVIDENCE_ID)
            .fetch_one(&mut connection)
            .await
            .unwrap(),
        }
    }

    fn provenance(origin: &str) -> PromptProvenanceInput {
        PromptProvenanceInput {
            origin: origin.into(),
            provider: if origin == "ai" { "gemini" } else { "mock" }.into(),
            model: if origin == "ai" {
                Some("fixture-model".into())
            } else {
                None
            },
            harness_version: "harness-v1".into(),
            prompt_version: "reflection-v1".into(),
            generated_at: "2026-07-31T02:00:00.000Z".into(),
            source_artifact_ids: vec![EVIDENCE_ID.into()],
        }
    }

    fn prompt(id: &str, origin: &str, evidence: EvidenceRevisionRef) -> SuggestedPromptInput {
        SuggestedPromptInput {
            id: id.into(),
            source_id: SOURCE_ID.into(),
            question: "What feels important to notice?".into(),
            created_at: "2026-07-31T02:00:00.000Z".into(),
            evidence: vec![evidence],
            provenance: provenance(origin),
        }
    }

    fn context(
        occurred_at: &'static str,
        guard_token: &'static str,
        failure_point: ReflectionWriteFailurePoint,
    ) -> ReflectionWriteContext<'static> {
        ReflectionWriteContext {
            occurred_at,
            guard_token,
            failure_point,
        }
    }

    async fn create(
        path: &Path,
        id: &str,
        origin: &str,
    ) -> (ReflectionWriteOutcome, EvidenceRevisionRef, String) {
        let source = source_revision(path).await;
        let evidence = evidence_ref(path).await;
        let outcome = execute_disposable(
            path,
            ReflectionWriteCommand::CreateSuggested {
                expected_source_revision_id: source.clone(),
                prompt: prompt(id, origin, evidence.clone()),
            },
            context(
                "2026-07-31T02:00:00.000Z",
                "guard-reflection-create-00000000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        (outcome, evidence, source)
    }

    async fn answer(
        path: &Path,
        id: &str,
        prompt_revision: &str,
        evidence: &EvidenceRevisionRef,
        source: &str,
    ) -> ReflectionWriteOutcome {
        execute_disposable(
            path,
            ReflectionWriteCommand::SaveResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source.into(),
                expected_artifact_revision_id: prompt_revision.into(),
                expected_evidence: vec![evidence.clone()],
                response: "I want to respond in my own words.".into(),
            },
            context(
                "2026-07-31T02:01:00.000Z",
                "guard-reflection-answer-00000000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap()
    }

    async fn insert_pattern_dependent(
        path: &Path,
        pattern_id: &str,
        reflection_id: &str,
        reflection_revision_id: &str,
        evidence: &EvidenceRevisionRef,
        source_revision_id: &str,
        created_at: &str,
    ) -> String {
        let content = json!({
            "createdAt": created_at,
            "id": pattern_id,
            "sourceEntryId": SOURCE_ID,
            "sourceEvidenceIds": [evidence.artifact_id.clone()],
            "sourceReflectionPromptIds": [reflection_id],
            "text": "A bounded disposable Pattern hypothesis."
        });
        let provenance = json!({
            "generatedAt": created_at,
            "harnessVersion": "harness-v1",
            "model": null,
            "origin": "local_mock",
            "promptVersion": "pattern-v1",
            "provider": "mock",
            "sourceArtifactIds": [evidence.artifact_id.clone(), reflection_id],
            "sourceEntryId": SOURCE_ID
        });
        let payload = canonical_json(&content).unwrap();
        let revision_id = artifact_revision_id(
            pattern_id,
            "pattern",
            created_at,
            &sha256_hex(payload.as_bytes()),
        );
        let projection = json!({
            "createdAt": created_at,
            "id": pattern_id,
            "provenance": provenance.clone(),
            "sourceEntryId": SOURCE_ID,
            "sourceEvidenceIds": [evidence.artifact_id.clone()],
            "sourceReflectionPromptIds": [reflection_id],
            "status": "candidate",
            "text": "A bounded disposable Pattern hypothesis.",
            "updatedAt": created_at
        });
        let mut connection = connect(path, false).await.unwrap();
        raw_sql("BEGIN IMMEDIATE")
            .execute(&mut connection)
            .await
            .unwrap();
        sqlx::query("INSERT INTO v5_compatibility_write_guard (token, created_at) VALUES (?, ?)")
            .bind(format!(
                "guard-pattern-fixture-{pattern_id}-0000000000000001"
            ))
            .bind(created_at)
            .execute(&mut connection)
            .await
            .unwrap();
        let provenance_id = insert_provenance(&mut connection, &provenance, created_at)
            .await
            .unwrap();
        insert_revision(
            &mut connection,
            pattern_id,
            SOURCE_ID,
            &revision_id,
            1,
            None,
            "local_mock",
            "created",
            &payload,
            created_at,
        )
        .await
        .unwrap();
        insert_content(&mut connection, &revision_id, &payload)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO artifact_heads (id, source_id, artifact_kind, current_revision_id, \
               review_state, lifecycle_state, eligibility_state, eligibility_reason, \
               created_at, updated_at) \
             VALUES (?, ?, 'pattern', ?, 'pending', 'active', 'ineligible', \
               'pending_explicit_review', ?, ?)",
        )
        .bind(pattern_id)
        .bind(SOURCE_ID)
        .bind(&revision_id)
        .bind(created_at)
        .bind(created_at)
        .execute(&mut connection)
        .await
        .unwrap();
        link_provenance(&mut connection, &revision_id, "content", &provenance_id)
            .await
            .unwrap();
        for (relationship, source_artifact_id, source_artifact_revision_id) in [
            (
                "uses_evidence",
                evidence.artifact_id.as_str(),
                evidence.revision_id.as_str(),
            ),
            (
                "uses_reflection_response",
                reflection_id,
                reflection_revision_id,
            ),
        ] {
            let id = dependency_id(
                pattern_id,
                &revision_id,
                relationship,
                source_artifact_id,
                source_artifact_revision_id,
            );
            sqlx::query(
                "INSERT INTO artifact_dependencies (id, dependent_artifact_id, \
                   dependent_revision_id, relationship_type, source_revision_id, \
                   source_artifact_id, source_artifact_revision_id, created_at) \
                 VALUES (?, ?, ?, ?, NULL, ?, ?, ?)",
            )
            .bind(id)
            .bind(pattern_id)
            .bind(&revision_id)
            .bind(relationship)
            .bind(source_artifact_id)
            .bind(source_artifact_revision_id)
            .bind(created_at)
            .execute(&mut connection)
            .await
            .unwrap();
        }
        let source_dependency = dependency_id(
            pattern_id,
            &revision_id,
            "derived_from_experience",
            SOURCE_ID,
            source_revision_id,
        );
        sqlx::query(
            "INSERT INTO artifact_dependencies (id, dependent_artifact_id, \
               dependent_revision_id, relationship_type, source_revision_id, \
               source_artifact_id, source_artifact_revision_id, created_at) \
             VALUES (?, ?, ?, 'derived_from_experience', ?, NULL, NULL, ?)",
        )
        .bind(source_dependency)
        .bind(pattern_id)
        .bind(&revision_id)
        .bind(source_revision_id)
        .bind(created_at)
        .execute(&mut connection)
        .await
        .unwrap();
        insert_lifecycle_event(
            &mut connection,
            "life-os/pattern-created-event-id-v1",
            "created",
            "system",
            "pattern_candidate_created",
            pattern_id,
            &revision_id,
            None,
            created_at,
        )
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO persisted_artifacts (id, source_entry_id, artifact_kind, payload, \
               created_at, updated_at) VALUES (?, ?, 'pattern', ?, ?, ?)",
        )
        .bind(pattern_id)
        .bind(SOURCE_ID)
        .bind(canonical_json(&projection).unwrap())
        .bind(created_at)
        .bind(created_at)
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query("DELETE FROM v5_compatibility_write_guard")
            .execute(&mut connection)
            .await
            .unwrap();
        raw_sql("COMMIT").execute(&mut connection).await.unwrap();
        verify_exact_pattern_v5(&mut connection).await.unwrap();
        revision_id
    }

    async fn retarget_fixture_historical_question(
        path: &Path,
        reflection_id: &str,
        reflection_revision_id: &str,
    ) {
        let mut connection = connect(path, false).await.unwrap();
        raw_sql("BEGIN IMMEDIATE")
            .execute(&mut connection)
            .await
            .unwrap();
        let reflection_updated_at: String = sqlx::query_scalar(
            "SELECT updated_at FROM persisted_artifacts WHERE id = ? \
               AND artifact_kind = 'reflection'",
        )
        .bind(reflection_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        let historical_revision: String = sqlx::query_scalar(
            "SELECT current_revision_id FROM artifact_heads \
             WHERE id = 'fixture-v4-question' AND artifact_kind = 'historical_question'",
        )
        .fetch_one(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO v5_compatibility_write_guard (token, created_at) \
             VALUES ('guard-reflection-historical-fixture-0001', ?)",
        )
        .bind("2026-08-04T02:02:00.000Z")
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "DELETE FROM historical_artifact_dependencies \
             WHERE historical_artifact_id = 'fixture-v4-question'",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "DELETE FROM artifact_dependencies WHERE dependent_artifact_id = \
               'fixture-v4-question' AND relationship_type = 'historical_packet_item'",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO historical_artifact_dependencies \
               (historical_artifact_id, source_entry_id, source_artifact_id, source_revision) \
             VALUES ('fixture-v4-question', ?, ?, ?)",
        )
        .bind(SOURCE_ID)
        .bind(reflection_id)
        .bind(&reflection_updated_at)
        .execute(&mut connection)
        .await
        .unwrap();
        let dependency = dependency_id(
            "fixture-v4-question",
            &historical_revision,
            "historical_packet_item",
            reflection_id,
            reflection_revision_id,
        );
        sqlx::query(
            "INSERT INTO artifact_dependencies (id, dependent_artifact_id, \
               dependent_revision_id, relationship_type, source_revision_id, \
               source_artifact_id, source_artifact_revision_id, created_at) \
             VALUES (?, 'fixture-v4-question', ?, 'historical_packet_item', \
               NULL, ?, ?, '2026-08-04T02:02:00.000Z')",
        )
        .bind(dependency)
        .bind(historical_revision)
        .bind(reflection_id)
        .bind(reflection_revision_id)
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO historical_consent_events VALUES ( \
               'fixture-unrelated-failed-consent', \
               'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', \
               '{}', 'consumed', '2026-08-04T02:00:00.000Z', \
               '2026-09-03T02:00:00.000Z')",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO historical_transmission_events VALUES ( \
               'fixture-unrelated-failed-transmission', \
               'fixture-unrelated-failed-consent', \
               'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', \
               'gemini', 'fixture-model', 'failed', '2026-08-04T02:00:01.000Z', \
               '2026-09-03T02:00:01.000Z')",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query("DELETE FROM v5_compatibility_write_guard")
            .execute(&mut connection)
            .await
            .unwrap();
        raw_sql("COMMIT").execute(&mut connection).await.unwrap();
        verify_historical_link_integrity(&mut connection)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ai_and_local_mock_suggestions_preserve_exact_authorship_and_dependencies() {
        for origin in ["ai", "local_mock"] {
            let (_directory, path) = exact_v5_fixture().await;
            let id = format!("reflection-{origin}");
            let (outcome, evidence, source) = create(&path, &id, origin).await;
            let mut connection = connect(&path, true).await.unwrap();
            let row: (String, String, String, String) = sqlx::query_as(
                "SELECT r.authorship, h.review_state, h.eligibility_state, pa.payload \
                 FROM artifact_heads h JOIN artifact_revisions r ON r.id = h.current_revision_id \
                 JOIN persisted_artifacts pa ON pa.id = h.id WHERE h.id = ?",
            )
            .bind(&id)
            .fetch_one(&mut connection)
            .await
            .unwrap();
            assert_eq!(row.0, origin);
            assert_eq!((row.1.as_str(), row.2.as_str()), ("pending", "ineligible"));
            let projected: Value = serde_json::from_str(&row.3).unwrap();
            assert_eq!(projected["status"], "suggested");
            assert!(projected.get("response").is_none());
            let dependencies: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
                "SELECT relationship_type, source_revision_id, source_artifact_revision_id \
                 FROM artifact_dependencies WHERE dependent_revision_id = ? \
                 ORDER BY relationship_type",
            )
            .bind(&outcome.revision_id)
            .fetch_all(&mut connection)
            .await
            .unwrap();
            assert!(dependencies.contains(&("derived_from_experience".into(), Some(source), None)));
            assert!(dependencies.contains(&(
                "uses_evidence".into(),
                None,
                Some(evidence.revision_id)
            )));
            verify_exact_reflection_v5(&mut connection).await.unwrap();
        }
    }

    #[tokio::test]
    async fn answer_and_correction_append_mixed_revisions_with_split_provenance() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-answer-correct";
        let (created, evidence, source) = create(&path, id, "ai").await;
        let answered = answer(&path, id, &created.revision_id, &evidence, &source).await;
        let corrected = execute_disposable(
            &path,
            ReflectionWriteCommand::CorrectResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: answered.revision_id.clone(),
                expected_evidence: vec![evidence],
                response: "I revised only my response.".into(),
            },
            context(
                "2026-07-31T02:02:00.000Z",
                "guard-reflection-correct-0000000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        let mut connection = connect(&path, true).await.unwrap();
        let revisions: Vec<(i64, String, String, Option<String>)> = sqlx::query_as(
            "SELECT revision_number, authorship, revision_reason, predecessor_revision_id \
             FROM artifact_revisions WHERE artifact_id = ? ORDER BY revision_number",
        )
        .bind(id)
        .fetch_all(&mut connection)
        .await
        .unwrap();
        assert_eq!(revisions.len(), 3);
        assert_eq!(
            (revisions[1].1.as_str(), revisions[1].2.as_str()),
            ("mixed", "answered")
        );
        assert_eq!(
            (revisions[2].1.as_str(), revisions[2].2.as_str()),
            ("mixed", "corrected")
        );
        let roles: Vec<String> = sqlx::query_scalar(
            "SELECT role FROM artifact_revision_provenance WHERE artifact_revision_id = ? ORDER BY role",
        )
        .bind(&corrected.revision_id)
        .fetch_all(&mut connection)
        .await
        .unwrap();
        assert_eq!(roles, vec!["prompt", "response"]);
        let prompt_target: String = sqlx::query_scalar(
            "SELECT source_artifact_revision_id FROM artifact_dependencies \
             WHERE dependent_revision_id = ? AND relationship_type = 'answers_prompt'",
        )
        .bind(&corrected.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(prompt_target, created.revision_id);
        let lifecycle: Vec<String> = sqlx::query_scalar(
            "SELECT event_type FROM artifact_lifecycle_events WHERE artifact_id = ? \
             AND event_type IN ('corrected','superseded') ORDER BY event_type",
        )
        .bind(id)
        .fetch_all(&mut connection)
        .await
        .unwrap();
        assert_eq!(lifecycle, vec!["corrected", "superseded"]);
        let previous_content: String = sqlx::query_scalar(
            "SELECT payload FROM artifact_revision_content WHERE revision_id = ?",
        )
        .bind(answered.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert!(previous_content.contains("I want to respond in my own words."));
        verify_exact_reflection_v5(&mut connection).await.unwrap();
    }

    #[tokio::test]
    async fn explicit_skip_keeps_prompt_revision_and_creates_no_response_provenance() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-skip";
        let (created, evidence, source) = create(&path, id, "local_mock").await;
        let skipped = execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: created.revision_id.clone(),
                expected_evidence: vec![evidence.clone()],
            },
            context(
                "2026-07-31T02:01:00.000Z",
                "guard-reflection-skip-000000000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        assert_eq!(skipped.revision_id, created.revision_id);
        let mut connection = connect(&path, true).await.unwrap();
        let row: (String, String, i64, i64) = sqlx::query_as(
            "SELECT h.review_state, h.eligibility_state, \
               (SELECT COUNT(*) FROM artifact_revisions r WHERE r.artifact_id = h.id), \
               (SELECT COUNT(*) FROM artifact_revision_provenance rp \
                  WHERE rp.artifact_revision_id = h.current_revision_id AND rp.role = 'response') \
             FROM artifact_heads h WHERE h.id = ?",
        )
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(row, ("skipped".into(), "ineligible".into(), 1, 0));
        let duplicate = execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: created.revision_id,
                expected_evidence: vec![evidence],
            },
            context(
                "2026-07-31T02:02:00.000Z",
                "guard-reflection-skip-duplicate-0000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(duplicate.code, "reflection_skip_not_allowed");
    }

    #[tokio::test]
    async fn stale_cross_source_ineligible_duplicate_and_blank_inputs_fail_closed() {
        let (_directory, path) = exact_v5_fixture().await;
        let evidence = evidence_ref(&path).await;
        let source = source_revision(&path).await;
        let before = {
            let mut connection = connect(&path, true).await.unwrap();
            operation_manifest(&mut connection).await.unwrap()
        };
        let cases = vec![
            SuggestedPromptInput {
                evidence: Vec::new(),
                ..prompt("reflection-invalid-empty", "ai", evidence.clone())
            },
            SuggestedPromptInput {
                question: "  ".into(),
                ..prompt("reflection-invalid-blank", "ai", evidence.clone())
            },
            SuggestedPromptInput {
                evidence: vec![evidence.clone(), evidence.clone()],
                ..prompt("reflection-invalid-duplicate", "ai", evidence.clone())
            },
            SuggestedPromptInput {
                source_id: "different-source".into(),
                ..prompt("reflection-invalid-cross", "ai", evidence.clone())
            },
        ];
        for (index, candidate) in cases.into_iter().enumerate() {
            let result = execute_disposable(
                &path,
                ReflectionWriteCommand::CreateSuggested {
                    expected_source_revision_id: source.clone(),
                    prompt: candidate,
                },
                context(
                    "2026-07-31T02:03:00.000Z",
                    match index {
                        0 => "guard-reflection-invalid-0000000000001",
                        1 => "guard-reflection-invalid-0000000000002",
                        2 => "guard-reflection-invalid-0000000000003",
                        _ => "guard-reflection-invalid-0000000000004",
                    },
                    ReflectionWriteFailurePoint::None,
                ),
            )
            .await;
            assert!(result.is_err());
            let mut connection = connect(&path, true).await.unwrap();
            assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
        }
    }

    #[tokio::test]
    async fn stale_rejected_deleted_and_cross_source_evidence_fail_closed() {
        for condition in ["stale", "rejected", "deleted", "cross_source"] {
            let (_directory, path) = exact_v5_fixture().await;
            let evidence = evidence_ref(&path).await;
            let mut source_id = SOURCE_ID.to_string();
            let mut source_revision_id = source_revision(&path).await;
            let mut expected_evidence = evidence.clone();
            match condition {
                "stale" => expected_evidence.revision_id = "stale-evidence-revision".into(),
                "rejected" => {
                    let mut connection = connect(&path, false).await.unwrap();
                    sqlx::query(
                        "UPDATE artifact_heads SET review_state = 'rejected', \
                         eligibility_state = 'ineligible', eligibility_reason = 'test_rejected' \
                         WHERE id = ?",
                    )
                    .bind(EVIDENCE_ID)
                    .execute(&mut connection)
                    .await
                    .unwrap();
                }
                "deleted" => {
                    let mut connection = connect(&path, false).await.unwrap();
                    raw_sql("BEGIN IMMEDIATE")
                        .execute(&mut connection)
                        .await
                        .unwrap();
                    sqlx::query(
                        "INSERT INTO v5_compatibility_write_guard (token, created_at) VALUES (?, ?)",
                    )
                    .bind("guard-reflection-delete-fixture-000001")
                    .bind("2026-07-31T02:03:00.000Z")
                    .execute(&mut connection)
                    .await
                    .unwrap();
                    sqlx::query("DELETE FROM persisted_artifacts WHERE id = ?")
                        .bind(EVIDENCE_ID)
                        .execute(&mut connection)
                        .await
                        .unwrap();
                    sqlx::query("DELETE FROM v5_compatibility_write_guard WHERE token = ?")
                        .bind("guard-reflection-delete-fixture-000001")
                        .execute(&mut connection)
                        .await
                        .unwrap();
                    raw_sql("COMMIT").execute(&mut connection).await.unwrap();
                }
                "cross_source" => {
                    source_id = "fixture-v4-current".into();
                    let mut connection = connect(&path, true).await.unwrap();
                    source_revision_id = sqlx::query_scalar(
                        "SELECT current_revision_id FROM source_heads WHERE id = ?",
                    )
                    .bind(&source_id)
                    .fetch_one(&mut connection)
                    .await
                    .unwrap();
                }
                _ => unreachable!(),
            }
            let before = {
                let mut connection = connect(&path, true).await.unwrap();
                operation_manifest(&mut connection).await.unwrap()
            };
            let mut candidate = prompt(
                &format!("reflection-evidence-{condition}"),
                "ai",
                expected_evidence,
            );
            candidate.source_id = source_id;
            let error = execute_disposable(
                &path,
                ReflectionWriteCommand::CreateSuggested {
                    expected_source_revision_id: source_revision_id,
                    prompt: candidate,
                },
                context(
                    "2026-07-31T02:04:00.000Z",
                    match condition {
                        "stale" => "guard-reflection-state-stale-000000001",
                        "rejected" => "guard-reflection-state-rejected-00001",
                        "deleted" => "guard-reflection-state-deleted-000001",
                        _ => "guard-reflection-state-cross-00000001",
                    },
                    ReflectionWriteFailurePoint::None,
                ),
            )
            .await
            .unwrap_err();
            assert!(
                error.code.contains("evidence"),
                "{condition}: {}",
                error.code
            );
            let mut connection = connect(&path, true).await.unwrap();
            assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
        }
    }

    #[tokio::test]
    async fn answer_and_skip_are_mutually_exclusive_and_stale_heads_do_not_advance() {
        let (_directory, path) = exact_v5_fixture().await;
        let (created, evidence, source) = create(&path, "reflection-terminal-skip", "ai").await;
        execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-terminal-skip".into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: created.revision_id.clone(),
                expected_evidence: vec![evidence.clone()],
            },
            context(
                "2026-07-31T02:01:00.000Z",
                "guard-reflection-terminal-skip-000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        let answer_after_skip = execute_disposable(
            &path,
            ReflectionWriteCommand::SaveResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-terminal-skip".into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: created.revision_id,
                expected_evidence: vec![evidence.clone()],
                response: "Must not save after skip.".into(),
            },
            context(
                "2026-07-31T02:02:00.000Z",
                "guard-reflection-after-skip-000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(
            answer_after_skip.code,
            "reflection_first_response_not_allowed"
        );

        let (created, evidence, source) =
            create(&path, "reflection-terminal-answer", "local_mock").await;
        let answered = answer(
            &path,
            "reflection-terminal-answer",
            &created.revision_id,
            &evidence,
            &source,
        )
        .await;
        let skip_after_answer = execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-terminal-answer".into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: answered.revision_id,
                expected_evidence: vec![evidence],
            },
            context(
                "2026-07-31T02:03:00.000Z",
                "guard-reflection-after-answer-0000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(skip_after_answer.code, "reflection_skip_not_allowed");
    }

    #[tokio::test]
    async fn dependent_aware_correction_invalidates_patterns_and_cascades_history() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-lifecycle-correct";
        let (created, evidence, source) = create(&path, id, "ai").await;
        let answered = answer(&path, id, &created.revision_id, &evidence, &source).await;
        for (index, pattern_id) in ["pattern-reflection-one", "pattern-reflection-two"]
            .into_iter()
            .enumerate()
        {
            insert_pattern_dependent(
                &path,
                pattern_id,
                id,
                &answered.revision_id,
                &evidence,
                &source,
                if index == 0 {
                    "2026-08-04T02:02:10.000Z"
                } else {
                    "2026-08-04T02:02:11.000Z"
                },
            )
            .await;
        }
        retarget_fixture_historical_question(&path, id, &answered.revision_id).await;
        let corrected = execute_disposable(
            &path,
            ReflectionWriteCommand::CorrectResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: answered.revision_id.clone(),
                expected_evidence: vec![evidence],
                response: "My corrected response remains mine.".into(),
            },
            context(
                "2026-08-04T02:03:00.000Z",
                "guard-reflection-lifecycle-correct-0001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        assert_eq!(
            corrected.invalidated_pattern_ids,
            vec!["pattern-reflection-one", "pattern-reflection-two"]
        );
        assert_eq!(
            corrected.deleted_historical_artifact_ids,
            vec!["fixture-v4-question"]
        );
        let mut connection = connect(&path, true).await.unwrap();
        let reflection: (String, String, String, String) = sqlx::query_as(
            "SELECT h.current_revision_id, h.lifecycle_state, h.eligibility_state, pa.payload \
             FROM artifact_heads h JOIN persisted_artifacts pa ON pa.id = h.id \
             WHERE h.id = ?",
        )
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(reflection.0, corrected.revision_id);
        assert_eq!(
            (reflection.1.as_str(), reflection.2.as_str()),
            ("active", "eligible")
        );
        assert!(reflection.3.contains("My corrected response remains mine."));
        let old_content: String = sqlx::query_scalar(
            "SELECT payload FROM artifact_revision_content WHERE revision_id = ?",
        )
        .bind(&answered.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert!(old_content.contains("I want to respond in my own words."));
        let pattern_facts: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT \
               (SELECT COUNT(*) FROM artifact_heads WHERE id IN \
                  ('pattern-reflection-one','pattern-reflection-two') \
                  AND lifecycle_state='invalidated' AND eligibility_state='ineligible'), \
               (SELECT COUNT(*) FROM persisted_artifacts WHERE id IN \
                  ('pattern-reflection-one','pattern-reflection-two')), \
               (SELECT COUNT(*) FROM artifact_revision_content c JOIN artifact_revisions r \
                  ON r.id=c.revision_id WHERE r.artifact_id IN \
                  ('pattern-reflection-one','pattern-reflection-two')), \
               (SELECT COUNT(*) FROM artifact_dependencies WHERE source_artifact_id = ? \
                  AND source_artifact_revision_id = ?)",
        )
        .bind(id)
        .bind(&corrected.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(pattern_facts, (2, 0, 2, 0));
        let historical: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT \
               (SELECT COUNT(*) FROM historical_question_artifacts \
                  WHERE id='fixture-v4-question'), \
               (SELECT COUNT(*) FROM historical_question_lifecycle_links \
                  WHERE historical_artifact_id='fixture-v4-question'), \
               (SELECT COUNT(*) FROM artifact_heads WHERE id='fixture-v4-question'), \
               (SELECT COUNT(*) FROM historical_transmission_events \
                  WHERE id='fixture-v4-transmission'), \
               (SELECT COUNT(*) FROM historical_transmission_events \
                  WHERE id='fixture-unrelated-failed-transmission'), \
               (SELECT COUNT(*) FROM historical_consent_events \
                  WHERE id='fixture-unrelated-failed-consent')",
        )
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(historical, (0, 0, 0, 0, 1, 1));
        verify_lifecycle_database(&mut connection).await.unwrap();
    }

    #[tokio::test]
    async fn explicit_answered_deletion_purges_all_reflection_content_and_exact_dependents() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-lifecycle-delete";
        let (created, evidence, source) = create(&path, id, "local_mock").await;
        let answered = answer(&path, id, &created.revision_id, &evidence, &source).await;
        let corrected = execute_disposable(
            &path,
            ReflectionWriteCommand::CorrectResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: answered.revision_id,
                expected_evidence: vec![evidence.clone()],
                response: "A retained correction before explicit deletion.".into(),
            },
            context(
                "2026-08-04T03:01:00.000Z",
                "guard-reflection-pre-delete-correct-001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        insert_pattern_dependent(
            &path,
            "pattern-reflection-delete",
            id,
            &corrected.revision_id,
            &evidence,
            &source,
            "2026-08-04T03:02:00.000Z",
        )
        .await;
        retarget_fixture_historical_question(&path, id, &corrected.revision_id).await;
        let deleted = execute_disposable(
            &path,
            ReflectionWriteCommand::DeleteAnswered {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: corrected.revision_id.clone(),
                expected_evidence: vec![evidence],
            },
            context(
                "2026-08-04T03:03:00.000Z",
                "guard-reflection-lifecycle-delete-0001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        assert_eq!(
            deleted.invalidated_pattern_ids,
            vec!["pattern-reflection-delete"]
        );
        assert_eq!(
            deleted.deleted_historical_artifact_ids,
            vec!["fixture-v4-question"]
        );
        let mut connection = connect(&path, true).await.unwrap();
        let facts: (Option<String>, String, String, i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT h.current_revision_id, h.lifecycle_state, h.eligibility_state, \
                   (SELECT COUNT(*) FROM artifact_revisions WHERE artifact_id = h.id), \
                   (SELECT COUNT(*) FROM artifact_revision_content c JOIN artifact_revisions r \
                      ON r.id=c.revision_id WHERE r.artifact_id=h.id), \
                   (SELECT COUNT(*) FROM artifact_revision_provenance p \
                      JOIN artifact_revisions r ON r.id=p.artifact_revision_id \
                      WHERE r.artifact_id=h.id), \
                   (SELECT COUNT(*) FROM content_tombstones WHERE artifact_id=h.id \
                      AND content_digest IS NULL AND reason_code='user_deleted_artifact'), \
                   (SELECT COUNT(*) FROM persisted_artifacts WHERE id=h.id) \
                 FROM artifact_heads h WHERE h.id = ?",
        )
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(facts.0, None);
        assert_eq!(
            (facts.1.as_str(), facts.2.as_str()),
            ("deleted", "ineligible")
        );
        assert_eq!((facts.3, facts.4, facts.6, facts.7), (3, 0, 1, 0));
        assert!(facts.5 >= 5);
        let reusable_text: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM content_tombstones WHERE artifact_id = ? \
               AND (content_digest IS NOT NULL OR reason_code LIKE '%response%')",
        )
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(reusable_text, 0);
        verify_lifecycle_database(&mut connection).await.unwrap();
    }

    #[tokio::test]
    async fn answered_deletion_refuses_suggested_skipped_stale_and_duplicate_states() {
        let (_directory, path) = exact_v5_fixture().await;
        let (created, evidence, source) = create(&path, "reflection-delete-refuse", "ai").await;
        let suggested_error = execute_disposable(
            &path,
            ReflectionWriteCommand::DeleteAnswered {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-delete-refuse".into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: created.revision_id.clone(),
                expected_evidence: vec![evidence.clone()],
            },
            context(
                "2026-08-04T04:00:00.000Z",
                "guard-reflection-delete-suggested-0001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(
            suggested_error.code,
            "reflection_answered_deletion_not_allowed"
        );
        let answered = answer(
            &path,
            "reflection-delete-refuse",
            &created.revision_id,
            &evidence,
            &source,
        )
        .await;
        let stale = execute_disposable(
            &path,
            ReflectionWriteCommand::DeleteAnswered {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-delete-refuse".into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: created.revision_id,
                expected_evidence: vec![evidence.clone()],
            },
            context(
                "2026-08-04T04:01:00.000Z",
                "guard-reflection-delete-stale-0000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(stale.code, "reflection_artifact_revision_stale");
        execute_disposable(
            &path,
            ReflectionWriteCommand::DeleteAnswered {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-delete-refuse".into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: answered.revision_id.clone(),
                expected_evidence: vec![evidence.clone()],
            },
            context(
                "2026-08-04T04:02:00.000Z",
                "guard-reflection-delete-success-0001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        let duplicate = execute_disposable(
            &path,
            ReflectionWriteCommand::DeleteAnswered {
                source_id: SOURCE_ID.into(),
                artifact_id: "reflection-delete-refuse".into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: answered.revision_id,
                expected_evidence: vec![evidence],
            },
            context(
                "2026-08-04T04:03:00.000Z",
                "guard-reflection-delete-duplicate-0001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(duplicate.code, "reflection_artifact_not_found");
    }

    #[tokio::test]
    async fn unsupported_historical_relationship_fails_closed_without_rebinding() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-dependent";
        let (created, evidence, source) = create(&path, id, "ai").await;
        let answered = answer(&path, id, &created.revision_id, &evidence, &source).await;
        let mut connection = connect(&path, false).await.unwrap();
        let dependent_revision: String = sqlx::query_scalar(
            "SELECT current_revision_id FROM artifact_heads WHERE id = 'fixture-v4-question'",
        )
        .fetch_one(&mut connection)
        .await
        .unwrap();
        let dependency = dependency_id(
            "fixture-v4-question",
            &dependent_revision,
            "uses_reflection_response",
            id,
            &answered.revision_id,
        );
        sqlx::query(
            "INSERT INTO artifact_dependencies (id, dependent_artifact_id, dependent_revision_id, \
               relationship_type, source_revision_id, source_artifact_id, \
               source_artifact_revision_id, created_at) \
             VALUES (?, 'fixture-v4-question', ?, 'uses_reflection_response', NULL, ?, ?, ?)",
        )
        .bind(dependency)
        .bind(dependent_revision)
        .bind(id)
        .bind(&answered.revision_id)
        .bind("2026-07-31T02:02:00.000Z")
        .execute(&mut connection)
        .await
        .unwrap();
        drop(connection);
        let before = {
            let mut connection = connect(&path, true).await.unwrap();
            operation_manifest(&mut connection).await.unwrap()
        };
        let error = execute_disposable(
            &path,
            ReflectionWriteCommand::CorrectResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: answered.revision_id,
                expected_evidence: vec![evidence],
                response: "This must not silently rebind.".into(),
            },
            context(
                "2026-07-31T02:03:00.000Z",
                "guard-reflection-dependent-0000000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert_eq!(
            error.code,
            "reflection_lifecycle_inbound_dependency_unsupported"
        );
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
    }

    #[tokio::test]
    async fn every_dependent_correction_boundary_rolls_back_to_exact_logical_prestate() {
        let points = [
            ReflectionWriteFailurePoint::AfterRevision,
            ReflectionWriteFailurePoint::AfterContent,
            ReflectionWriteFailurePoint::AfterHead,
            ReflectionWriteFailurePoint::AfterDependency,
            ReflectionWriteFailurePoint::AfterLifecycle,
            ReflectionWriteFailurePoint::AfterOrdinaryInvalidation,
            ReflectionWriteFailurePoint::AfterHistoricalCascade,
            ReflectionWriteFailurePoint::AfterProjection,
            ReflectionWriteFailurePoint::AfterReconciliation,
            ReflectionWriteFailurePoint::AfterGuardRemoval,
        ];
        for (index, point) in points.into_iter().enumerate() {
            let (_directory, path) = exact_v5_fixture().await;
            let id = format!("reflection-correction-rollback-{index}");
            let (created, evidence, source) = create(&path, &id, "ai").await;
            let answered = answer(&path, &id, &created.revision_id, &evidence, &source).await;
            insert_pattern_dependent(
                &path,
                &format!("pattern-correction-rollback-{index}"),
                &id,
                &answered.revision_id,
                &evidence,
                &source,
                "2026-08-04T05:01:00.000Z",
            )
            .await;
            retarget_fixture_historical_question(&path, &id, &answered.revision_id).await;
            let before = {
                let mut connection = connect(&path, true).await.unwrap();
                operation_manifest(&mut connection).await.unwrap()
            };
            let error = execute_disposable(
                &path,
                ReflectionWriteCommand::CorrectResponse {
                    source_id: SOURCE_ID.into(),
                    artifact_id: id,
                    expected_source_revision_id: source,
                    expected_artifact_revision_id: answered.revision_id,
                    expected_evidence: vec![evidence],
                    response: "This correction must roll back completely.".into(),
                },
                context(
                    "2026-08-04T05:02:00.000Z",
                    "guard-reflection-correction-rollback-0001",
                    point,
                ),
            )
            .await
            .unwrap_err();
            assert!(!error.recovery_required, "{point:?}: {error}");
            let mut connection = connect(&path, true).await.unwrap();
            assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
            verify_lifecycle_database(&mut connection).await.unwrap();
        }
    }

    #[tokio::test]
    async fn every_answered_deletion_boundary_rolls_back_to_exact_logical_prestate() {
        let points = [
            ReflectionWriteFailurePoint::AfterLifecycle,
            ReflectionWriteFailurePoint::AfterOrdinaryInvalidation,
            ReflectionWriteFailurePoint::AfterHistoricalCascade,
            ReflectionWriteFailurePoint::AfterHead,
            ReflectionWriteFailurePoint::AfterTombstone,
            ReflectionWriteFailurePoint::AfterPurge,
            ReflectionWriteFailurePoint::AfterProjection,
            ReflectionWriteFailurePoint::AfterReconciliation,
            ReflectionWriteFailurePoint::AfterGuardRemoval,
        ];
        for (index, point) in points.into_iter().enumerate() {
            let (_directory, path) = exact_v5_fixture().await;
            let id = format!("reflection-deletion-rollback-{index}");
            let (created, evidence, source) = create(&path, &id, "local_mock").await;
            let answered = answer(&path, &id, &created.revision_id, &evidence, &source).await;
            insert_pattern_dependent(
                &path,
                &format!("pattern-deletion-rollback-{index}"),
                &id,
                &answered.revision_id,
                &evidence,
                &source,
                "2026-08-04T06:01:00.000Z",
            )
            .await;
            retarget_fixture_historical_question(&path, &id, &answered.revision_id).await;
            let before = {
                let mut connection = connect(&path, true).await.unwrap();
                operation_manifest(&mut connection).await.unwrap()
            };
            let error = execute_disposable(
                &path,
                ReflectionWriteCommand::DeleteAnswered {
                    source_id: SOURCE_ID.into(),
                    artifact_id: id,
                    expected_source_revision_id: source,
                    expected_artifact_revision_id: answered.revision_id,
                    expected_evidence: vec![evidence],
                },
                context(
                    "2026-08-04T06:02:00.000Z",
                    "guard-reflection-deletion-rollback-0001",
                    point,
                ),
            )
            .await
            .unwrap_err();
            assert!(!error.recovery_required, "{point:?}: {error}");
            let mut connection = connect(&path, true).await.unwrap();
            assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
            verify_lifecycle_database(&mut connection).await.unwrap();
        }
    }

    #[tokio::test]
    async fn every_create_write_boundary_rolls_back_to_exact_logical_prestate() {
        let points = [
            ReflectionWriteFailurePoint::AfterGuard,
            ReflectionWriteFailurePoint::AfterProvenance,
            ReflectionWriteFailurePoint::AfterRevision,
            ReflectionWriteFailurePoint::AfterContent,
            ReflectionWriteFailurePoint::AfterHead,
            ReflectionWriteFailurePoint::AfterDependency,
            ReflectionWriteFailurePoint::AfterLifecycle,
            ReflectionWriteFailurePoint::AfterProjection,
            ReflectionWriteFailurePoint::AfterReconciliation,
            ReflectionWriteFailurePoint::AfterGuardRemoval,
        ];
        for (index, point) in points.into_iter().enumerate() {
            let (_directory, path) = exact_v5_fixture().await;
            let source = source_revision(&path).await;
            let evidence = evidence_ref(&path).await;
            let before = {
                let mut connection = connect(&path, true).await.unwrap();
                operation_manifest(&mut connection).await.unwrap()
            };
            let id = format!("reflection-injected-{index}");
            let error = execute_disposable(
                &path,
                ReflectionWriteCommand::CreateSuggested {
                    expected_source_revision_id: source,
                    prompt: prompt(&id, "ai", evidence),
                },
                ReflectionWriteContext {
                    occurred_at: "2026-07-31T02:04:00.000Z",
                    guard_token: "guard-reflection-injected-00000000001",
                    failure_point: point,
                },
            )
            .await
            .unwrap_err();
            assert!(!error.recovery_required, "{point:?}: {error}");
            let mut connection = connect(&path, true).await.unwrap();
            assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
            let guards: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM v5_compatibility_write_guard")
                    .fetch_one(&mut connection)
                    .await
                    .unwrap();
            assert_eq!(guards, 0);
        }
    }

    #[tokio::test]
    async fn injected_skip_review_failure_rolls_back_review_head_and_projection() {
        let (_directory, path) = exact_v5_fixture().await;
        let id = "reflection-skip-rollback";
        let (created, evidence, source) = create(&path, id, "local_mock").await;
        let before = {
            let mut connection = connect(&path, true).await.unwrap();
            operation_manifest(&mut connection).await.unwrap()
        };
        let error = execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: created.revision_id.clone(),
                expected_evidence: vec![evidence],
            },
            context(
                "2026-07-31T02:06:00.000Z",
                "guard-reflection-skip-rollback-000001",
                ReflectionWriteFailurePoint::AfterReview,
            ),
        )
        .await
        .unwrap_err();
        assert!(error.code.contains("AfterReview"));
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
        let state: (String, String, i64) = sqlx::query_as(
            "SELECT review_state, current_revision_id, \
               (SELECT COUNT(*) FROM artifact_review_events WHERE artifact_id = ?) \
             FROM artifact_heads WHERE id = ?",
        )
        .bind(id)
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(state, ("pending".into(), created.revision_id, 0));
    }

    #[tokio::test]
    async fn migrated_legacy_suggested_reflection_answer_appends_canonical_mixed_successor() {
        let id = "legacy-reflection-answer";
        let (_directory, path, raw) =
            exact_v5_legacy_reflection_fixture(id, "suggested", false).await;
        let predecessor = artifact_revision(&path, id).await;
        let predecessor_digest: String = {
            let mut connection = connect(&path, true).await.unwrap();
            sqlx::query_scalar("SELECT content_digest FROM artifact_revisions WHERE id=?")
                .bind(&predecessor)
                .fetch_one(&mut connection)
                .await
                .unwrap()
        };
        let source = source_revision(&path).await;
        let evidence = evidence_ref(&path).await;
        let outcome = execute_disposable(
            &path,
            ReflectionWriteCommand::SaveResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source.clone(),
                expected_artifact_revision_id: predecessor.clone(),
                expected_evidence: vec![evidence.clone()],
                response: "A newly saved user response.".into(),
            },
            context(
                "2026-08-09T02:00:00.000Z",
                "guard-legacy-reflection-answer-000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        let mut connection = connect(&path, true).await.unwrap();
        let predecessor_after: (String, String, String) = sqlx::query_as(
            "SELECT c.payload, r.content_digest, r.serialization_version \
             FROM artifact_revisions r JOIN artifact_revision_content c ON c.revision_id=r.id \
             WHERE r.id=?",
        )
        .bind(&predecessor)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(
            predecessor_after,
            (raw, predecessor_digest, "legacy-v4-raw".into())
        );
        let successor: (i64, Option<String>, String, String, String, String) = sqlx::query_as(
            "SELECT r.revision_number, r.predecessor_revision_id, r.authorship, \
                    r.serialization_version, h.review_state, h.eligibility_state \
             FROM artifact_revisions r JOIN artifact_heads h ON h.current_revision_id=r.id \
             WHERE r.id=? AND h.id=?",
        )
        .bind(&outcome.revision_id)
        .bind(id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(
            successor,
            (
                2,
                Some(predecessor.clone()),
                "mixed".into(),
                "canonical-json-v1".into(),
                "not_applicable".into(),
                "eligible".into(),
            )
        );
        let dependencies: Vec<TestDependencyRow> = sqlx::query_as(
            "SELECT relationship_type, source_revision_id, source_artifact_id, \
                        source_artifact_revision_id FROM artifact_dependencies \
                 WHERE dependent_artifact_id=? AND dependent_revision_id=? \
                 ORDER BY relationship_type",
        )
        .bind(id)
        .bind(&outcome.revision_id)
        .fetch_all(&mut connection)
        .await
        .unwrap();
        assert!(dependencies.iter().any(|edge| {
            edge.0 == "derived_from_experience" && edge.1.as_deref() == Some(source.as_str())
        }));
        assert!(dependencies.iter().any(|edge| {
            edge.0 == "uses_evidence"
                && edge.2.as_deref() == Some(EVIDENCE_ID)
                && edge.3.as_deref() == Some(evidence.revision_id.as_str())
        }));
        assert!(dependencies.iter().any(|edge| {
            edge.0 == "answers_prompt"
                && edge.2.as_deref() == Some(id)
                && edge.3.as_deref() == Some(predecessor.as_str())
        }));
        let content: Value = serde_json::from_str(
            &sqlx::query_scalar::<_, String>(
                "SELECT payload FROM artifact_revision_content WHERE revision_id=?",
            )
            .bind(&outcome.revision_id)
            .fetch_one(&mut connection)
            .await
            .unwrap(),
        )
        .unwrap();
        assert_eq!(content["response"], "A newly saved user response.");
        let origins: Vec<String> = sqlx::query_scalar(
            "SELECT json_extract(p.canonical_payload, '$.origin') \
             FROM artifact_revision_provenance rp JOIN provenance_records p ON p.id=rp.provenance_id \
             WHERE rp.artifact_revision_id=? ORDER BY rp.role",
        )
        .bind(&outcome.revision_id)
        .fetch_all(&mut connection)
        .await
        .unwrap();
        assert_eq!(origins, vec!["local_mock".to_string(), "user".to_string()]);
    }

    #[tokio::test]
    async fn migrated_legacy_suggested_reflection_skip_preserves_prompt_revision_and_adds_no_response(
    ) {
        let id = "legacy-reflection-skip";
        let (_directory, path, raw) =
            exact_v5_legacy_reflection_fixture(id, "suggested", false).await;
        let predecessor = artifact_revision(&path, id).await;
        let source = source_revision(&path).await;
        let evidence = evidence_ref(&path).await;
        let outcome = execute_disposable(
            &path,
            ReflectionWriteCommand::SkipSuggested {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: predecessor.clone(),
                expected_evidence: vec![evidence],
            },
            context(
                "2026-08-09T02:01:00.000Z",
                "guard-legacy-reflection-skip-0000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        assert_eq!(outcome.revision_id, predecessor);
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(
            sqlx::query_scalar::<_, String>(
                "SELECT payload FROM artifact_revision_content WHERE revision_id=?",
            )
            .bind(&outcome.revision_id)
            .fetch_one(&mut connection)
            .await
            .unwrap(),
            raw
        );
        assert_eq!(
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM artifact_revisions WHERE artifact_id=?",
            )
            .bind(id)
            .fetch_one(&mut connection)
            .await
            .unwrap(),
            1
        );
        let projection: Value = serde_json::from_str(
            &sqlx::query_scalar::<_, String>("SELECT payload FROM persisted_artifacts WHERE id=?")
                .bind(id)
                .fetch_one(&mut connection)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(projection["status"], "skipped");
        assert!(projection.get("response").is_none());
    }

    #[tokio::test]
    async fn migrated_legacy_answered_reflection_correction_preserves_prompt_and_appends_user_response(
    ) {
        let id = "legacy-reflection-correct";
        let (_directory, path, raw) =
            exact_v5_legacy_reflection_fixture(id, "answered", false).await;
        let predecessor = artifact_revision(&path, id).await;
        let source = source_revision(&path).await;
        let evidence = evidence_ref(&path).await;
        let outcome = execute_disposable(
            &path,
            ReflectionWriteCommand::CorrectResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source,
                expected_artifact_revision_id: predecessor.clone(),
                expected_evidence: vec![evidence],
                response: "A corrected explicit user response.".into(),
            },
            context(
                "2026-08-09T02:02:00.000Z",
                "guard-legacy-reflection-correct-00001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap();
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(
            sqlx::query_scalar::<_, String>(
                "SELECT payload FROM artifact_revision_content WHERE revision_id=?",
            )
            .bind(&predecessor)
            .fetch_one(&mut connection)
            .await
            .unwrap(),
            raw
        );
        let successor: (String, String, String, String) = sqlx::query_as(
            "SELECT r.authorship, r.revision_reason, r.serialization_version, h.eligibility_state \
             FROM artifact_revisions r JOIN artifact_heads h ON h.current_revision_id=r.id \
             WHERE r.id=?",
        )
        .bind(&outcome.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(
            successor,
            (
                "mixed".into(),
                "corrected".into(),
                "canonical-json-v1".into(),
                "eligible".into(),
            )
        );
        let prompt_target: String = sqlx::query_scalar(
            "SELECT source_artifact_revision_id FROM artifact_dependencies \
             WHERE dependent_artifact_id=? AND dependent_revision_id=? \
               AND relationship_type='answers_prompt'",
        )
        .bind(id)
        .bind(&outcome.revision_id)
        .fetch_one(&mut connection)
        .await
        .unwrap();
        assert_eq!(prompt_target, predecessor);
    }

    #[tokio::test]
    async fn migrated_legacy_reflection_unknown_shape_and_stale_source_fail_closed_without_mutation(
    ) {
        let id = "legacy-reflection-malformed";
        let (_directory, path, _) = exact_v5_legacy_reflection_fixture(id, "suggested", true).await;
        let revision = artifact_revision(&path, id).await;
        let evidence = evidence_ref(&path).await;
        let before = {
            let mut connection = connect(&path, true).await.unwrap();
            operation_manifest(&mut connection).await.unwrap()
        };
        let error = execute_disposable(
            &path,
            ReflectionWriteCommand::SaveResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: source_revision(&path).await,
                expected_artifact_revision_id: revision,
                expected_evidence: vec![evidence],
                response: "Must not persist.".into(),
            },
            context(
                "2026-08-09T02:03:00.000Z",
                "guard-legacy-reflection-malformed-001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .unwrap_err();
        assert!(error
            .code
            .contains("reflection_legacy_payload_unknown_field"));
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
        drop(connection);

        let id = "legacy-reflection-stale";
        let (_directory, path, _) =
            exact_v5_legacy_reflection_fixture(id, "suggested", false).await;
        let revision = artifact_revision(&path, id).await;
        let evidence = evidence_ref(&path).await;
        let before = {
            let mut connection = connect(&path, true).await.unwrap();
            operation_manifest(&mut connection).await.unwrap()
        };
        assert!(execute_disposable(
            &path,
            ReflectionWriteCommand::SaveResponse {
                source_id: SOURCE_ID.into(),
                artifact_id: id.into(),
                expected_source_revision_id: "stale-source-revision".into(),
                expected_artifact_revision_id: revision,
                expected_evidence: vec![evidence],
                response: "Must not persist.".into(),
            },
            context(
                "2026-08-09T02:04:00.000Z",
                "guard-legacy-reflection-stale-000001",
                ReflectionWriteFailurePoint::None,
            ),
        )
        .await
        .is_err());
        let mut connection = connect(&path, true).await.unwrap();
        assert_eq!(operation_manifest(&mut connection).await.unwrap(), before);
    }

    #[derive(Clone, Copy)]
    enum InjectedCommit {
        DefinitelyNotCommitted,
        UnknownWithoutCommit,
        UnknownAfterCommit,
        UnknownAfterCommitWithThirdState,
    }

    struct InjectedCommitAdapter {
        mode: InjectedCommit,
        commits: Cell<usize>,
        rollbacks: Cell<usize>,
    }

    impl CommitOutcomeAdapter for InjectedCommitAdapter {
        async fn commit(&self, connection: &mut SqliteConnection) -> CommitAttemptOutcome {
            self.commits.set(self.commits.get() + 1);
            match self.mode {
                InjectedCommit::DefinitelyNotCommitted => {
                    CommitAttemptOutcome::DefinitelyNotCommitted {
                        error_class: "injected_definite_noncommit".into(),
                    }
                }
                InjectedCommit::UnknownWithoutCommit => CommitAttemptOutcome::OutcomeUnknown {
                    error_class: "injected_unknown_without_commit".into(),
                },
                InjectedCommit::UnknownAfterCommit => {
                    raw_sql("COMMIT").execute(connection).await.unwrap();
                    CommitAttemptOutcome::OutcomeUnknown {
                        error_class: "injected_unknown_after_commit".into(),
                    }
                }
                InjectedCommit::UnknownAfterCommitWithThirdState => {
                    raw_sql("COMMIT").execute(&mut *connection).await.unwrap();
                    raw_sql("PRAGMA user_version = 6")
                        .execute(&mut *connection)
                        .await
                        .unwrap();
                    CommitAttemptOutcome::OutcomeUnknown {
                        error_class: "injected_unknown_third_state".into(),
                    }
                }
            }
        }

        async fn rollback(&self, connection: &mut SqliteConnection) -> RollbackAttemptOutcome {
            self.rollbacks.set(self.rollbacks.get() + 1);
            raw_sql("ROLLBACK").execute(connection).await.unwrap();
            RollbackAttemptOutcome::RolledBack
        }
    }

    #[tokio::test]
    async fn commit_outcomes_are_classified_from_read_only_exact_manifests_without_retry() {
        for (mode, succeeds, rollback_count) in [
            (InjectedCommit::DefinitelyNotCommitted, false, 1),
            (InjectedCommit::UnknownWithoutCommit, false, 0),
            (InjectedCommit::UnknownAfterCommit, true, 0),
            (InjectedCommit::UnknownAfterCommitWithThirdState, false, 0),
        ] {
            let (_directory, path) = exact_v5_fixture().await;
            let source = source_revision(&path).await;
            let evidence = evidence_ref(&path).await;
            let adapter = InjectedCommitAdapter {
                mode,
                commits: Cell::new(0),
                rollbacks: Cell::new(0),
            };
            let result = execute_with_adapter(
                &path,
                ReflectionWriteCommand::CreateSuggested {
                    expected_source_revision_id: source,
                    prompt: prompt("reflection-commit", "ai", evidence),
                },
                context(
                    "2026-07-31T02:05:00.000Z",
                    "guard-reflection-commit-0000000000001",
                    ReflectionWriteFailurePoint::None,
                ),
                &adapter,
            )
            .await;
            assert_eq!(result.is_ok(), succeeds);
            if matches!(mode, InjectedCommit::UnknownAfterCommitWithThirdState) {
                let error = result.unwrap_err();
                assert!(error.recovery_required);
                assert!(error.code.contains("reflection_commit_outcome_unknown"));
            }
            assert_eq!(adapter.commits.get(), 1);
            assert_eq!(adapter.rollbacks.get(), rollback_count);
            let mut connection = connect(&path, true).await.unwrap();
            if matches!(mode, InjectedCommit::UnknownAfterCommitWithThirdState) {
                let version: i64 = sqlx::query_scalar("PRAGMA user_version")
                    .fetch_one(&mut connection)
                    .await
                    .unwrap();
                assert_eq!(version, 6);
            } else {
                verify_exact_reflection_v5(&mut connection).await.unwrap();
            }
        }
    }

    #[tokio::test]
    async fn migrated_legacy_reflection_answer_commit_classifies_pre_post_and_third_state() {
        for (mode, expected) in [
            (InjectedCommit::UnknownWithoutCommit, "pre"),
            (InjectedCommit::UnknownAfterCommit, "post"),
            (InjectedCommit::UnknownAfterCommitWithThirdState, "third"),
        ] {
            let id = format!("legacy-reflection-commit-{expected}");
            let (_directory, path, _) =
                exact_v5_legacy_reflection_fixture(&id, "suggested", false).await;
            let adapter = InjectedCommitAdapter {
                mode,
                commits: Cell::new(0),
                rollbacks: Cell::new(0),
            };
            let result = execute_with_adapter(
                &path,
                ReflectionWriteCommand::SaveResponse {
                    source_id: SOURCE_ID.into(),
                    artifact_id: id.clone(),
                    expected_source_revision_id: source_revision(&path).await,
                    expected_artifact_revision_id: artifact_revision(&path, &id).await,
                    expected_evidence: vec![evidence_ref(&path).await],
                    response: "Explicit user response under commit ambiguity.".into(),
                },
                context(
                    "2026-08-09T02:05:00.000Z",
                    "guard-legacy-reflection-commit-ambiguous-01",
                    ReflectionWriteFailurePoint::None,
                ),
                &adapter,
            )
            .await;
            match expected {
                "pre" => assert!(result
                    .unwrap_err()
                    .code
                    .contains("reflection_commit_outcome_unknown_unchanged")),
                "post" => {
                    result.unwrap();
                }
                "third" => {
                    let error = result.unwrap_err();
                    assert!(error.recovery_required);
                    assert!(error.code.contains("reflection_commit_outcome_unknown"));
                }
                _ => unreachable!(),
            }
            assert_eq!(adapter.commits.get(), 1);
        }
    }

    #[tokio::test]
    async fn deterministic_identifiers_and_manifests_repeat_across_disposable_fixtures() {
        let (_first_directory, first) = exact_v5_fixture().await;
        let (_second_directory, second) = exact_v5_fixture().await;
        let first_created = create(&first, "reflection-deterministic", "ai").await.0;
        let second_created = create(&second, "reflection-deterministic", "ai").await.0;
        assert_eq!(first_created.revision_id, second_created.revision_id);
        assert_eq!(
            first_created.operation_manifest,
            second_created.operation_manifest
        );
    }
}
