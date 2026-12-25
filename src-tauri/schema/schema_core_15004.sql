-- Independent A-F1 synthetic Linux host contract; no app registration.
-- Canonical compatibility projections required by the final schema-v5 contract.
-- Direct initialization executes this inside the same transaction as
-- schema_v5.sql. It is not a schema-v4 stage and does not set user_version.
CREATE TABLE experience_entries (
  id TEXT PRIMARY KEY NOT NULL,
  content TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE TABLE persisted_artifacts (
  id TEXT PRIMARY KEY NOT NULL,
  source_entry_id TEXT NOT NULL,
  artifact_kind TEXT NOT NULL,
  payload TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY(source_entry_id) REFERENCES experience_entries(id) ON DELETE CASCADE
);
CREATE INDEX idx_persisted_artifacts_source
  ON persisted_artifacts(source_entry_id, artifact_kind, created_at);
CREATE TABLE historical_consent_events (
  id TEXT PRIMARY KEY NOT NULL,
  packet_digest TEXT NOT NULL,
  payload TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('granted','consumed','invalidated')),
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);
CREATE TABLE historical_transmission_events (
  id TEXT PRIMARY KEY NOT NULL,
  consent_id TEXT NOT NULL,
  packet_digest TEXT NOT NULL,
  provider TEXT NOT NULL,
  model TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK(outcome IN (
    'sent','failed','refused','cancelled_before_send','cancelled_after_send'
  )),
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  FOREIGN KEY(consent_id) REFERENCES historical_consent_events(id) ON DELETE CASCADE
);
CREATE TABLE historical_question_artifacts (
  id TEXT PRIMARY KEY NOT NULL,
  current_experience_id TEXT NOT NULL,
  packet_digest TEXT NOT NULL,
  payload TEXT NOT NULL,
  packet_snapshot TEXT NOT NULL,
  consent_id TEXT NOT NULL,
  transmission_id TEXT NOT NULL,
  created_at TEXT NOT NULL,
  FOREIGN KEY(current_experience_id) REFERENCES experience_entries(id) ON DELETE CASCADE,
  FOREIGN KEY(consent_id) REFERENCES historical_consent_events(id) ON DELETE CASCADE,
  FOREIGN KEY(transmission_id) REFERENCES historical_transmission_events(id) ON DELETE CASCADE
);
CREATE TABLE historical_artifact_dependencies (
  historical_artifact_id TEXT NOT NULL,
  source_entry_id TEXT NOT NULL,
  source_artifact_id TEXT,
  source_revision TEXT NOT NULL,
  PRIMARY KEY(historical_artifact_id, source_entry_id, source_artifact_id),
  FOREIGN KEY(historical_artifact_id) REFERENCES historical_question_artifacts(id) ON DELETE CASCADE,
  FOREIGN KEY(source_entry_id) REFERENCES experience_entries(id) ON DELETE CASCADE
);
CREATE INDEX idx_historical_dependencies_source
  ON historical_artifact_dependencies(source_entry_id, source_artifact_id);
CREATE INDEX idx_historical_questions_current
  ON historical_question_artifacts(current_experience_id, created_at);
CREATE TRIGGER delete_historical_artifacts_before_source_delete
BEFORE DELETE ON experience_entries
BEGIN
  DELETE FROM historical_question_artifacts
  WHERE id IN (
    SELECT historical_artifact_id FROM historical_artifact_dependencies
    WHERE source_entry_id = OLD.id
  );
END;
CREATE TRIGGER delete_historical_provenance_after_artifact_delete
AFTER DELETE ON historical_question_artifacts
BEGIN
  DELETE FROM historical_transmission_events WHERE id = OLD.transmission_id;
  DELETE FROM historical_consent_events WHERE id = OLD.consent_id;
END;

PRAGMA foreign_keys = ON;
PRAGMA defer_foreign_keys = ON;

CREATE TABLE schema_migration_receipts (
  migration_id TEXT PRIMARY KEY NOT NULL,
  from_version INTEGER NOT NULL,
  to_version INTEGER NOT NULL,
  state TEXT NOT NULL CHECK(state = 'committed'),
  application_version TEXT NOT NULL,
  backup_id TEXT,
  source_manifest_digest TEXT NOT NULL
    CHECK(length(source_manifest_digest) = 64
      AND source_manifest_digest NOT GLOB '*[^0-9a-f]*'),
  target_manifest_digest TEXT NOT NULL
    CHECK(length(target_manifest_digest) = 64
      AND target_manifest_digest NOT GLOB '*[^0-9a-f]*'),
  started_at TEXT NOT NULL,
  committed_at TEXT NOT NULL,
  CHECK(from_version = 4 AND to_version = 5)
);

CREATE TABLE database_contract (
 singleton INTEGER PRIMARY KEY NOT NULL CHECK(singleton=1),
 authoritative_schema INTEGER NOT NULL CHECK(authoritative_schema=15004),
 contract_id TEXT NOT NULL CHECK(contract_id='life-os/android-v15-core/schema-3'),
 application_id TEXT NOT NULL CHECK(application_id='com.lifeos.review.v15.core'),
 profile_id TEXT NOT NULL CHECK(length(profile_id)=32 AND profile_id NOT GLOB '*[^0-9a-f]*'),
 origin TEXT NOT NULL CHECK(origin='direct_fresh'),
 runtime_abi INTEGER NOT NULL CHECK(runtime_abi=1),
 initialized_at TEXT NOT NULL,
 compatibility_projection TEXT NOT NULL CHECK(compatibility_projection='enabled'),
 lifecycle_writes TEXT NOT NULL CHECK(lifecycle_writes='enabled'),
 export_v2 TEXT NOT NULL CHECK(export_v2='enabled')
);

-- This is a transaction-scoped compatibility guard, not a security boundary.
-- A typed Rust write inserts one unpredictable token, performs the v5 and v4
-- projection writes on the same connection, deletes the token, then commits.
CREATE TABLE v5_compatibility_write_guard (
  token TEXT PRIMARY KEY NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE provenance_records (
  id TEXT PRIMARY KEY NOT NULL,
  fingerprint TEXT NOT NULL UNIQUE
    CHECK(length(fingerprint) = 64
      AND fingerprint NOT GLOB '*[^0-9a-f]*'),
  origin TEXT NOT NULL
    CHECK(origin IN ('user','ai','local_mock','legacy_unknown')),
  provider TEXT
    CHECK(provider IS NULL OR provider IN ('openai','gemini','mock','legacy_unknown')),
  model TEXT,
  harness_version TEXT,
  prompt_version TEXT,
  generated_at TEXT,
  canonical_payload TEXT NOT NULL CHECK(json_valid(canonical_payload)),
  created_at TEXT NOT NULL
);

-- Created before source_heads intentionally. SQLite resolves the deferred
-- cyclic relationship after both tables exist and the transaction commits.
CREATE TABLE source_revisions (
  id TEXT PRIMARY KEY NOT NULL,
  source_id TEXT NOT NULL,
  revision_number INTEGER NOT NULL CHECK(revision_number >= 1),
  predecessor_revision_id TEXT,
  authorship TEXT NOT NULL
    CHECK(authorship IN ('user','legacy_unknown')),
  revision_reason TEXT NOT NULL
    CHECK(revision_reason IN ('created','corrected','legacy_v4_baseline')),
  serialization_version TEXT NOT NULL
    CHECK(serialization_version IN ('utf8-text-v1','legacy-v4-raw')),
  content_digest TEXT NOT NULL
    CHECK(length(content_digest) = 64
      AND content_digest NOT GLOB '*[^0-9a-f]*'),
  created_at TEXT NOT NULL,
  UNIQUE(source_id, revision_number),
  UNIQUE(source_id, id),
  FOREIGN KEY(source_id) REFERENCES source_heads(id)
    ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
  FOREIGN KEY(source_id, predecessor_revision_id)
    REFERENCES source_revisions(source_id, id)
    DEFERRABLE INITIALLY DEFERRED,
  CHECK((revision_number = 1 AND predecessor_revision_id IS NULL)
     OR (revision_number > 1 AND predecessor_revision_id IS NOT NULL))
);

CREATE TABLE source_heads (
  id TEXT PRIMARY KEY NOT NULL,
  current_revision_id TEXT,
  lifecycle_state TEXT NOT NULL
    CHECK(lifecycle_state IN ('active','deleted')),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY(id, current_revision_id)
    REFERENCES source_revisions(source_id, id)
    DEFERRABLE INITIALLY DEFERRED,
  CHECK((lifecycle_state = 'active' AND current_revision_id IS NOT NULL)
     OR (lifecycle_state = 'deleted' AND current_revision_id IS NULL))
);

CREATE TABLE source_revision_content (
  revision_id TEXT PRIMARY KEY NOT NULL,
  content TEXT NOT NULL,
  byte_length INTEGER NOT NULL CHECK(byte_length >= 0),
  FOREIGN KEY(revision_id) REFERENCES source_revisions(id) ON DELETE CASCADE
);

CREATE TABLE source_revision_provenance (
  source_revision_id TEXT NOT NULL,
  role TEXT NOT NULL CHECK(role = 'content'),
  provenance_id TEXT NOT NULL,
  PRIMARY KEY(source_revision_id, role),
  FOREIGN KEY(source_revision_id) REFERENCES source_revisions(id) ON DELETE CASCADE,
  FOREIGN KEY(provenance_id) REFERENCES provenance_records(id)
);

CREATE TABLE artifact_revisions (
  id TEXT PRIMARY KEY NOT NULL,
  artifact_id TEXT NOT NULL,
  source_id TEXT NOT NULL,
  revision_number INTEGER NOT NULL CHECK(revision_number >= 1),
  predecessor_revision_id TEXT,
  authorship TEXT NOT NULL
    CHECK(authorship IN ('user','ai','local_mock','legacy_unknown','mixed')),
  revision_reason TEXT NOT NULL
    CHECK(revision_reason IN (
      'created','corrected','answered','legacy_v4_baseline'
    )),
  serialization_version TEXT NOT NULL
    CHECK(serialization_version IN ('canonical-json-v1','legacy-v4-raw')),
  content_digest TEXT NOT NULL
    CHECK(length(content_digest) = 64
      AND content_digest NOT GLOB '*[^0-9a-f]*'),
  created_at TEXT NOT NULL,
  UNIQUE(artifact_id, revision_number),
  UNIQUE(artifact_id, id),
  FOREIGN KEY(artifact_id) REFERENCES artifact_heads(id)
    ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
  FOREIGN KEY(source_id) REFERENCES source_heads(id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id, predecessor_revision_id)
    REFERENCES artifact_revisions(artifact_id, id)
    DEFERRABLE INITIALLY DEFERRED,
  CHECK((revision_number = 1 AND predecessor_revision_id IS NULL)
     OR (revision_number > 1 AND predecessor_revision_id IS NOT NULL))
);

CREATE TABLE artifact_heads (
  id TEXT PRIMARY KEY NOT NULL,
  source_id TEXT NOT NULL,
  artifact_kind TEXT NOT NULL CHECK(artifact_kind IN (
    'evidence','reflection','pattern','recovery_turn','historical_question'
  )),
  current_revision_id TEXT,
  review_state TEXT NOT NULL CHECK(review_state IN (
    'pending','confirmed','rejected','skipped','not_applicable'
  )),
  lifecycle_state TEXT NOT NULL CHECK(lifecycle_state IN (
    'active','invalidated','content_purged','deleted'
  )),
  eligibility_state TEXT NOT NULL
    CHECK(eligibility_state IN ('eligible','ineligible')),
  eligibility_reason TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE(id, source_id),
  FOREIGN KEY(source_id) REFERENCES source_heads(id) ON DELETE CASCADE,
  FOREIGN KEY(id, current_revision_id)
    REFERENCES artifact_revisions(artifact_id, id)
    DEFERRABLE INITIALLY DEFERRED,
  CHECK((lifecycle_state IN ('active','invalidated') AND current_revision_id IS NOT NULL)
     OR (lifecycle_state IN ('content_purged','deleted') AND current_revision_id IS NULL)),
  CHECK(lifecycle_state = 'active' OR eligibility_state = 'ineligible')
);

CREATE TABLE artifact_revision_content (
  revision_id TEXT PRIMARY KEY NOT NULL,
  payload TEXT NOT NULL CHECK(json_valid(payload)),
  byte_length INTEGER NOT NULL CHECK(byte_length >= 0),
  FOREIGN KEY(revision_id) REFERENCES artifact_revisions(id) ON DELETE CASCADE
);

CREATE TABLE artifact_revision_provenance (
  artifact_revision_id TEXT NOT NULL,
  role TEXT NOT NULL CHECK(role IN ('content','prompt','response')),
  provenance_id TEXT NOT NULL,
  PRIMARY KEY(artifact_revision_id, role),
  FOREIGN KEY(artifact_revision_id) REFERENCES artifact_revisions(id) ON DELETE CASCADE,
  FOREIGN KEY(provenance_id) REFERENCES provenance_records(id)
);

CREATE TABLE artifact_review_events (
  id TEXT PRIMARY KEY NOT NULL,
  artifact_id TEXT NOT NULL,
  subject_revision_id TEXT NOT NULL,
  decision TEXT NOT NULL CHECK(decision IN ('confirmed','rejected','skipped')),
  actor TEXT NOT NULL CHECK(actor IN ('user','legacy_import')),
  event_origin TEXT NOT NULL
    CHECK(event_origin IN ('explicit_user_action','legacy_v4_baseline')),
  occurred_at TEXT NOT NULL,
  timestamp_quality TEXT NOT NULL CHECK(timestamp_quality IN (
    'exact_action_time','record_updated_at_not_decision_time'
  )),
  UNIQUE(artifact_id, subject_revision_id),
  FOREIGN KEY(artifact_id, subject_revision_id)
    REFERENCES artifact_revisions(artifact_id, id) ON DELETE CASCADE,
  CHECK((actor = 'user'
      AND event_origin = 'explicit_user_action'
      AND timestamp_quality = 'exact_action_time')
     OR (actor = 'legacy_import'
      AND event_origin = 'legacy_v4_baseline'
      AND timestamp_quality = 'record_updated_at_not_decision_time'))
);

CREATE TABLE artifact_lifecycle_events (
  id TEXT PRIMARY KEY NOT NULL,
  artifact_id TEXT NOT NULL,
  subject_revision_id TEXT,
  related_revision_id TEXT,
  dependency_id TEXT,
  event_type TEXT NOT NULL CHECK(event_type IN (
    'baseline_imported','created','corrected','superseded',
    'invalidated','deleted','content_purged'
  )),
  actor TEXT NOT NULL CHECK(actor IN ('user','system','legacy_import')),
  reason_code TEXT NOT NULL,
  occurred_at TEXT NOT NULL,
  FOREIGN KEY(artifact_id) REFERENCES artifact_heads(id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id, subject_revision_id)
    REFERENCES artifact_revisions(artifact_id, id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id, related_revision_id)
    REFERENCES artifact_revisions(artifact_id, id) ON DELETE CASCADE,
  FOREIGN KEY(dependency_id) REFERENCES artifact_dependencies(id)
    DEFERRABLE INITIALLY DEFERRED,
  CHECK(event_type NOT IN ('corrected','superseded')
     OR (subject_revision_id IS NOT NULL AND related_revision_id IS NOT NULL)),
  CHECK(event_type <> 'content_purged' OR subject_revision_id IS NOT NULL),
  CHECK(event_type <> 'invalidated' OR dependency_id IS NOT NULL)
);

CREATE TABLE artifact_dependencies (
  id TEXT PRIMARY KEY NOT NULL,
  dependent_artifact_id TEXT NOT NULL,
  dependent_revision_id TEXT NOT NULL,
  relationship_type TEXT NOT NULL CHECK(relationship_type IN (
    'derived_from_experience','uses_evidence','answers_prompt',
    'uses_reflection_response','historical_current_experience',
    'historical_packet_item'
  )),
  source_revision_id TEXT,
  source_artifact_id TEXT,
  source_artifact_revision_id TEXT,
  created_at TEXT NOT NULL,
  FOREIGN KEY(dependent_artifact_id, dependent_revision_id)
    REFERENCES artifact_revisions(artifact_id, id) ON DELETE CASCADE,
  FOREIGN KEY(source_revision_id) REFERENCES source_revisions(id),
  FOREIGN KEY(source_artifact_id, source_artifact_revision_id)
    REFERENCES artifact_revisions(artifact_id, id),
  CHECK((source_revision_id IS NOT NULL
      AND source_artifact_id IS NULL
      AND source_artifact_revision_id IS NULL)
     OR (source_revision_id IS NULL
      AND source_artifact_id IS NOT NULL
      AND source_artifact_revision_id IS NOT NULL))
);

CREATE TABLE content_tombstones (
  id TEXT PRIMARY KEY NOT NULL,
  subject_type TEXT NOT NULL CHECK(subject_type IN (
    'source_revision','artifact_revision','artifact'
  )),
  source_id TEXT,
  source_revision_id TEXT,
  artifact_id TEXT,
  artifact_revision_id TEXT,
  content_digest TEXT
    CHECK(content_digest IS NULL OR (
      length(content_digest) = 64
      AND content_digest NOT GLOB '*[^0-9a-f]*'
    )),
  reason_code TEXT NOT NULL CHECK(reason_code IN (
    'user_purged_revision','user_deleted_artifact','rejected_content_purged'
  )),
  purged_at TEXT NOT NULL,
  CHECK((subject_type = 'source_revision'
      AND source_id IS NOT NULL AND source_revision_id IS NOT NULL
      AND artifact_id IS NULL AND artifact_revision_id IS NULL)
     OR (subject_type = 'artifact_revision'
      AND source_id IS NULL AND source_revision_id IS NULL
      AND artifact_id IS NOT NULL AND artifact_revision_id IS NOT NULL)
     OR (subject_type = 'artifact'
      AND source_id IS NULL AND source_revision_id IS NULL
      AND artifact_id IS NOT NULL AND artifact_revision_id IS NULL)),
  FOREIGN KEY(source_id, source_revision_id)
    REFERENCES source_revisions(source_id, id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id) REFERENCES artifact_heads(id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id, artifact_revision_id)
    REFERENCES artifact_revisions(artifact_id, id) ON DELETE CASCADE
);

CREATE TABLE historical_question_lifecycle_links (
  historical_artifact_id TEXT PRIMARY KEY NOT NULL,
  artifact_id TEXT NOT NULL UNIQUE,
  FOREIGN KEY(historical_artifact_id)
    REFERENCES historical_question_artifacts(id) ON DELETE CASCADE,
  FOREIGN KEY(artifact_id) REFERENCES artifact_heads(id) ON DELETE CASCADE
);

CREATE INDEX idx_source_revisions_source
  ON source_revisions(source_id, revision_number DESC);
CREATE INDEX idx_artifact_heads_source_kind
  ON artifact_heads(source_id, artifact_kind, created_at);
CREATE INDEX idx_artifact_heads_current_state
  ON artifact_heads(lifecycle_state, review_state, eligibility_state);
CREATE INDEX idx_artifact_revisions_artifact
  ON artifact_revisions(artifact_id, revision_number DESC);
CREATE INDEX idx_review_events_artifact_time
  ON artifact_review_events(artifact_id, occurred_at);
CREATE INDEX idx_lifecycle_events_artifact_time
  ON artifact_lifecycle_events(artifact_id, occurred_at);
CREATE INDEX idx_dependencies_dependent
  ON artifact_dependencies(dependent_artifact_id, dependent_revision_id);
CREATE INDEX idx_dependencies_source_revision
  ON artifact_dependencies(source_revision_id)
  WHERE source_revision_id IS NOT NULL;
CREATE INDEX idx_dependencies_source_artifact_revision
  ON artifact_dependencies(source_artifact_id, source_artifact_revision_id)
  WHERE source_artifact_revision_id IS NOT NULL;
CREATE UNIQUE INDEX uq_dependencies_source_revision
  ON artifact_dependencies(
    dependent_revision_id, relationship_type, source_revision_id
  ) WHERE source_revision_id IS NOT NULL;
CREATE UNIQUE INDEX uq_dependencies_source_artifact_revision
  ON artifact_dependencies(
    dependent_revision_id, relationship_type,
    source_artifact_id, source_artifact_revision_id
  ) WHERE source_artifact_revision_id IS NOT NULL;
CREATE INDEX idx_tombstones_artifact
  ON content_tombstones(artifact_id, purged_at)
  WHERE artifact_id IS NOT NULL;

CREATE TRIGGER source_revisions_immutable_update
BEFORE UPDATE ON source_revisions
BEGIN
  SELECT RAISE(ABORT, 'source_revision_immutable');
END;

CREATE TRIGGER artifact_revisions_immutable_update
BEFORE UPDATE ON artifact_revisions
BEGIN
  SELECT RAISE(ABORT, 'artifact_revision_immutable');
END;

CREATE TRIGGER provenance_records_immutable_update
BEFORE UPDATE ON provenance_records
BEGIN
  SELECT RAISE(ABORT, 'provenance_immutable');
END;

CREATE TRIGGER review_events_immutable_update
BEFORE UPDATE ON artifact_review_events
BEGIN
  SELECT RAISE(ABORT, 'review_event_immutable');
END;

CREATE TRIGGER lifecycle_events_immutable_update
BEFORE UPDATE ON artifact_lifecycle_events
BEGIN
  SELECT RAISE(ABORT, 'lifecycle_event_immutable');
END;

CREATE TRIGGER dependencies_immutable_update
BEFORE UPDATE ON artifact_dependencies
BEGIN
  SELECT RAISE(ABORT, 'dependency_immutable');
END;

CREATE TRIGGER source_revision_content_immutable_update
BEFORE UPDATE ON source_revision_content
BEGIN
  SELECT RAISE(ABORT, 'source_revision_content_immutable');
END;

CREATE TRIGGER artifact_revision_content_immutable_update
BEFORE UPDATE ON artifact_revision_content
BEGIN
  SELECT RAISE(ABORT, 'artifact_revision_content_immutable');
END;

CREATE TRIGGER tombstones_immutable_update
BEFORE UPDATE ON content_tombstones
BEGIN
  SELECT RAISE(ABORT, 'content_tombstone_immutable');
END;

CREATE TRIGGER migration_receipts_immutable_update
BEFORE UPDATE ON schema_migration_receipts
BEGIN
  SELECT RAISE(ABORT, 'schema_migration_receipt_immutable');
END;

CREATE TRIGGER migration_receipts_immutable_delete
BEFORE DELETE ON schema_migration_receipts
BEGIN
  SELECT RAISE(ABORT, 'schema_migration_receipt_immutable');
END;

CREATE TRIGGER source_revision_provenance_immutable_update
BEFORE UPDATE ON source_revision_provenance
BEGIN
  SELECT RAISE(ABORT, 'source_revision_provenance_immutable');
END;

CREATE TRIGGER artifact_revision_provenance_immutable_update
BEFORE UPDATE ON artifact_revision_provenance
BEGIN
  SELECT RAISE(ABORT, 'artifact_revision_provenance_immutable');
END;

CREATE TRIGGER historical_lifecycle_links_immutable_update
BEFORE UPDATE ON historical_question_lifecycle_links
BEGIN
  SELECT RAISE(ABORT, 'historical_lifecycle_link_immutable');
END;

-- database_contract is intentionally a mutable operational projection. Only a
-- typed transaction holding the compatibility token may create or change it.
CREATE TRIGGER database_contract_insert_requires_guard
BEFORE INSERT ON database_contract
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'database_contract_requires_lifecycle_transaction');
END;

CREATE TRIGGER database_contract_update_requires_guard
BEFORE UPDATE ON database_contract
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'database_contract_requires_lifecycle_transaction');
END;

CREATE TRIGGER database_contract_delete_requires_guard
BEFORE DELETE ON database_contract
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'database_contract_requires_lifecycle_transaction');
END;

-- Guard rows are intentionally ephemeral transaction-local capability records:
-- INSERT and DELETE are required, but rewriting a token in place is forbidden.
CREATE TRIGGER compatibility_guard_immutable_update
BEFORE UPDATE ON v5_compatibility_write_guard
BEGIN
  SELECT RAISE(ABORT, 'compatibility_guard_token_immutable');
END;

CREATE TRIGGER source_revisions_delete_requires_guard
BEFORE DELETE ON source_revisions
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'source_revision_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER artifact_revisions_delete_requires_guard
BEFORE DELETE ON artifact_revisions
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'artifact_revision_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER provenance_delete_requires_guard
BEFORE DELETE ON provenance_records
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'provenance_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER review_event_delete_requires_guard
BEFORE DELETE ON artifact_review_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'review_event_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER lifecycle_event_delete_requires_guard
BEFORE DELETE ON artifact_lifecycle_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'lifecycle_event_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER dependency_delete_requires_guard
BEFORE DELETE ON artifact_dependencies
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'dependency_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER tombstone_delete_requires_guard
BEFORE DELETE ON content_tombstones
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'tombstone_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER source_revision_content_delete_requires_guard
BEFORE DELETE ON source_revision_content
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'source_content_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER artifact_revision_content_delete_requires_guard
BEFORE DELETE ON artifact_revision_content
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'artifact_content_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER source_revision_provenance_delete_requires_guard
BEFORE DELETE ON source_revision_provenance
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'source_revision_provenance_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER artifact_revision_provenance_delete_requires_guard
BEFORE DELETE ON artifact_revision_provenance
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'artifact_revision_provenance_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER historical_lifecycle_link_delete_requires_guard
BEFORE DELETE ON historical_question_lifecycle_links
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'historical_lifecycle_link_delete_requires_lifecycle_transaction');
END;

CREATE TRIGGER source_head_insert_requires_content
BEFORE INSERT ON source_heads
WHEN NEW.current_revision_id IS NOT NULL
 AND NOT EXISTS (
   SELECT 1 FROM source_revision_content
   WHERE revision_id = NEW.current_revision_id
 )
BEGIN
  SELECT RAISE(ABORT, 'current_source_revision_content_missing');
END;

CREATE TRIGGER source_head_current_requires_content
BEFORE UPDATE ON source_heads
WHEN NEW.current_revision_id IS NOT NULL
 AND NOT EXISTS (
   SELECT 1 FROM source_revision_content
   WHERE revision_id = NEW.current_revision_id
 )
BEGIN
  SELECT RAISE(ABORT, 'current_source_revision_content_missing');
END;

CREATE TRIGGER artifact_head_insert_requires_content
BEFORE INSERT ON artifact_heads
WHEN NEW.current_revision_id IS NOT NULL
 AND NOT EXISTS (
   SELECT 1 FROM artifact_revision_content
   WHERE revision_id = NEW.current_revision_id
 )
BEGIN
  SELECT RAISE(ABORT, 'current_artifact_revision_content_missing');
END;

CREATE TRIGGER artifact_head_current_requires_content
BEFORE UPDATE ON artifact_heads
WHEN NEW.current_revision_id IS NOT NULL
 AND NOT EXISTS (
   SELECT 1 FROM artifact_revision_content
   WHERE revision_id = NEW.current_revision_id
 )
BEGIN
  SELECT RAISE(ABORT, 'current_artifact_revision_content_missing');
END;

CREATE TRIGGER current_source_content_cannot_be_purged
BEFORE DELETE ON source_revision_content
WHEN EXISTS (
  SELECT 1 FROM source_heads
  WHERE current_revision_id = OLD.revision_id
)
BEGIN
  SELECT RAISE(ABORT, 'cannot_purge_current_source_revision');
END;

CREATE TRIGGER current_artifact_content_cannot_be_purged
BEFORE DELETE ON artifact_revision_content
WHEN EXISTS (
  SELECT 1 FROM artifact_heads
  WHERE current_revision_id = OLD.revision_id
)
BEGIN
  SELECT RAISE(ABORT, 'cannot_purge_current_artifact_revision');
END;

-- Existing v4/current-state tables become guarded compatibility projections.
CREATE TRIGGER guard_experience_entries_insert
BEFORE INSERT ON experience_entries
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_experience_entries_update
BEFORE UPDATE ON experience_entries
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_experience_entries_delete
BEFORE DELETE ON experience_entries
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

CREATE TRIGGER guard_persisted_artifacts_insert
BEFORE INSERT ON persisted_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_persisted_artifacts_update
BEFORE UPDATE ON persisted_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_persisted_artifacts_delete
BEFORE DELETE ON persisted_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

CREATE TRIGGER guard_historical_consent_events_insert
BEFORE INSERT ON historical_consent_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_consent_events_update
BEFORE UPDATE ON historical_consent_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_consent_events_delete
BEFORE DELETE ON historical_consent_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

CREATE TRIGGER guard_historical_transmission_events_insert
BEFORE INSERT ON historical_transmission_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_transmission_events_update
BEFORE UPDATE ON historical_transmission_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_transmission_events_delete
BEFORE DELETE ON historical_transmission_events
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

CREATE TRIGGER guard_historical_question_artifacts_insert
BEFORE INSERT ON historical_question_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_question_artifacts_update
BEFORE UPDATE ON historical_question_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_question_artifacts_delete
BEFORE DELETE ON historical_question_artifacts
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

CREATE TRIGGER guard_historical_artifact_dependencies_insert
BEFORE INSERT ON historical_artifact_dependencies
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_artifact_dependencies_update
BEFORE UPDATE ON historical_artifact_dependencies
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;
CREATE TRIGGER guard_historical_artifact_dependencies_delete
BEFORE DELETE ON historical_artifact_dependencies
WHEN NOT EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  SELECT RAISE(ABORT, 'schema_v5_requires_compatible_application');
END;

-- This bridge preserves ADR-0009. The guarded v5 delete command deletes the
-- historical row; the existing v4 provenance trigger removes its consent and
-- transmission, and this trigger removes the lifecycle projection.
CREATE TRIGGER delete_v5_historical_projection_before_historical_delete
BEFORE DELETE ON historical_question_artifacts
WHEN EXISTS (SELECT 1 FROM v5_compatibility_write_guard)
BEGIN
  DELETE FROM artifact_heads
  WHERE id = (
    SELECT artifact_id FROM historical_question_lifecycle_links
    WHERE historical_artifact_id = OLD.id
  );
END;

CREATE TABLE a_understanding_heads (
 id TEXT PRIMARY KEY NOT NULL,
 current_revision_id TEXT NOT NULL,
 created_at TEXT NOT NULL,
 last_saved_at TEXT NOT NULL,
 FOREIGN KEY(id,current_revision_id) REFERENCES a_understanding_revisions(understanding_id,id) DEFERRABLE INITIALLY DEFERRED
);
CREATE TABLE a_understanding_revisions (
 id TEXT PRIMARY KEY NOT NULL,
 understanding_id TEXT NOT NULL REFERENCES a_understanding_heads(id) ON DELETE CASCADE,
 seq INTEGER NOT NULL CHECK(typeof(seq)='integer' AND seq>=1),
 predecessor_id TEXT,
 author TEXT NOT NULL CHECK(author IN ('user','assisted','adopted_ai')),
 created_at TEXT NOT NULL,
 UNIQUE(understanding_id,id), UNIQUE(understanding_id,seq),
 CHECK((seq=1 AND predecessor_id IS NULL) OR (seq>1 AND predecessor_id IS NOT NULL)),
 FOREIGN KEY(understanding_id,predecessor_id) REFERENCES a_understanding_revisions(understanding_id,id) DEFERRABLE INITIALLY DEFERRED
);
CREATE TABLE a_understanding_revision_content (
 revision_id TEXT PRIMARY KEY NOT NULL REFERENCES a_understanding_revisions(id) ON DELETE CASCADE,
 title TEXT CHECK(title IS NULL OR (typeof(title)='text' AND length(CAST(title AS BLOB)) BETWEEN 1 AND 256 AND instr(title,char(0))=0)),
 body TEXT NOT NULL CHECK(typeof(body)='text' AND length(CAST(body AS BLOB)) BETWEEN 1 AND 32768 AND instr(body,char(0))=0)
);
CREATE TABLE a_understanding_revision_sources (
 understanding_revision_id TEXT NOT NULL REFERENCES a_understanding_revisions(id) ON DELETE CASCADE,
 ordinal INTEGER NOT NULL CHECK(typeof(ordinal)='integer' AND ordinal BETWEEN 1 AND 32),
 role TEXT NOT NULL CHECK(role IN ('start','later')),
 state TEXT NOT NULL CHECK(state IN ('bound','removed')),
 source_id TEXT, source_revision_id TEXT,
 PRIMARY KEY(understanding_revision_id,ordinal),
 CHECK((state='bound' AND source_id IS NOT NULL AND source_revision_id IS NOT NULL) OR (state='removed' AND source_id IS NULL AND source_revision_id IS NULL)),
 FOREIGN KEY(source_id,source_revision_id) REFERENCES source_revisions(source_id,id)
);
CREATE TABLE a_understanding_followup_links (
 id TEXT PRIMARY KEY NOT NULL,
 moment_id TEXT NOT NULL UNIQUE REFERENCES source_heads(id),
 understanding_id TEXT NOT NULL REFERENCES a_understanding_heads(id) ON DELETE CASCADE,
 target_revision_id TEXT NOT NULL,
 created_at TEXT NOT NULL,
 FOREIGN KEY(understanding_id,target_revision_id) REFERENCES a_understanding_revisions(understanding_id,id)
);
CREATE TABLE a_operation_receipts (
 op_id TEXT PRIMARY KEY NOT NULL,
 kind TEXT NOT NULL CHECK(kind IN ('u_create','u_revise','u_delete','moment_create','moment_create_linked','moment_correct','moment_delete','set_preferences','set_moment_flags','set_view_flags','record_save','record_correct','record_delete','record_skip','record_reject','revision_purge','set_filter_terms','ai_consume','ai_settle','ai_cleanup','p4_consume','p4_settle','p4_accept','p4_revise','p4_remove','p4_purge','p4_cleanup')),
 state TEXT NOT NULL CHECK(state IN ('pending','committed','not_applied')),
 prepared_at TEXT NOT NULL,
 settled_at TEXT,
 result_kind TEXT CHECK(result_kind IN ('understanding_revision','source_revision','deletion_ack','core_ack')),
 result_id TEXT, result_revision_id TEXT,
 result_removed INTEGER NOT NULL CHECK(result_removed IN (0,1)),
 CHECK((
  (state='pending' AND settled_at IS NULL AND result_kind IS NULL AND result_id IS NULL AND result_revision_id IS NULL AND result_removed=0)
  OR (state='not_applied' AND settled_at IS NOT NULL AND result_kind IS NULL AND result_id IS NULL AND result_revision_id IS NULL AND result_removed=0)
  OR (state='committed' AND settled_at IS NOT NULL AND (
   (result_removed=1 AND kind IN ('u_create','u_revise','moment_create','moment_create_linked','moment_correct') AND result_kind IS NULL AND result_id IS NULL AND result_revision_id IS NULL)
   OR (result_removed=0 AND result_kind='core_ack' AND result_id IS NULL AND result_revision_id IS NULL AND kind IN ('set_preferences','set_moment_flags','set_view_flags','record_save','record_correct','record_delete','record_skip','record_reject','revision_purge','set_filter_terms','ai_consume','ai_settle','ai_cleanup','p4_consume','p4_settle','p4_accept','p4_revise','p4_remove','p4_purge','p4_cleanup'))
   OR (result_removed=0 AND result_kind='deletion_ack' AND result_id IS NULL AND result_revision_id IS NULL AND kind IN ('u_delete','moment_delete'))
   OR (result_removed=0 AND result_kind='understanding_revision' AND result_id IS NOT NULL AND result_revision_id IS NOT NULL AND kind IN ('u_create','u_revise'))
   OR (result_removed=0 AND result_kind='source_revision' AND result_id IS NOT NULL AND result_revision_id IS NOT NULL AND kind IN ('moment_create','moment_create_linked','moment_correct'))
  ))
 ) IS TRUE)
);
CREATE INDEX a_heads_cursor ON a_understanding_heads(last_saved_at DESC,id DESC);
CREATE INDEX a_sources_reverse ON a_understanding_revision_sources(source_id,state,understanding_revision_id);
CREATE INDEX a_followup_navigation ON a_understanding_followup_links(understanding_id,created_at,id);
CREATE INDEX a_receipts_unsettled ON a_operation_receipts(state,prepared_at,op_id);
CREATE UNIQUE INDEX a_one_start ON a_understanding_revision_sources(understanding_revision_id) WHERE role='start';
CREATE UNIQUE INDEX a_unique_bound ON a_understanding_revision_sources(understanding_revision_id,source_id) WHERE state='bound';
CREATE UNIQUE INDEX a_one_pending ON a_operation_receipts(state) WHERE state='pending';
CREATE TRIGGER a_receipts_capacity BEFORE INSERT ON a_operation_receipts
WHEN (SELECT COUNT(*) FROM a_operation_receipts)>=64
BEGIN SELECT RAISE(ABORT,'a_receipt_capacity'); END;
CREATE TRIGGER a_revision_immutable BEFORE UPDATE ON a_understanding_revisions
BEGIN SELECT RAISE(ABORT,'a_revision_immutable'); END;
CREATE TRIGGER a_content_immutable BEFORE UPDATE ON a_understanding_revision_content
BEGIN SELECT RAISE(ABORT,'a_content_immutable'); END;
CREATE TRIGGER a_contract_immutable_update BEFORE UPDATE ON database_contract
BEGIN SELECT RAISE(ABORT,'a_contract_immutable'); END;
CREATE TRIGGER a_contract_immutable_delete BEFORE DELETE ON database_contract
BEGIN SELECT RAISE(ABORT,'a_contract_immutable'); END;

CREATE TRIGGER a_understanding_heads_insert_guard BEFORE INSERT ON a_understanding_heads
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_heads_update_guard BEFORE UPDATE ON a_understanding_heads
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_heads_delete_guard BEFORE DELETE ON a_understanding_heads
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revisions_insert_guard BEFORE INSERT ON a_understanding_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revisions_update_guard BEFORE UPDATE ON a_understanding_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revisions_delete_guard BEFORE DELETE ON a_understanding_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_content_insert_guard BEFORE INSERT ON a_understanding_revision_content
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_content_update_guard BEFORE UPDATE ON a_understanding_revision_content
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_content_delete_guard BEFORE DELETE ON a_understanding_revision_content
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_sources_insert_guard BEFORE INSERT ON a_understanding_revision_sources
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_sources_update_guard BEFORE UPDATE ON a_understanding_revision_sources
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_revision_sources_delete_guard BEFORE DELETE ON a_understanding_revision_sources
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_followup_links_insert_guard BEFORE INSERT ON a_understanding_followup_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_followup_links_update_guard BEFORE UPDATE ON a_understanding_followup_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

CREATE TRIGGER a_understanding_followup_links_delete_guard BEFORE DELETE ON a_understanding_followup_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'a_effect_requires_checked_transaction'); END;

-- PROPOSED. Fresh 15002 only, never an ALTER or a migration.
CREATE TABLE core_preferences (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 generation INTEGER NOT NULL CHECK(generation>0),
 tone INTEGER NOT NULL CHECK(tone BETWEEN 0 AND 5),
 font INTEGER NOT NULL CHECK(font BETWEEN 0 AND 2),
 locale TEXT NOT NULL CHECK(locale IN ('zh-TW','ja','en')),
 frequency TEXT NOT NULL CHECK(frequency IN ('week','twoWeeks','month','off')),
 days INTEGER NOT NULL CHECK(days BETWEEN 1 AND 365),
 expand_references INTEGER NOT NULL DEFAULT 1 CHECK(expand_references IN (0,1)),
 last_review_day TEXT CHECK(last_review_day IS NULL OR date(last_review_day) IS last_review_day)
) STRICT;
CREATE TABLE core_titles (
 revision TEXT PRIMARY KEY REFERENCES source_revisions(id) ON DELETE CASCADE,
 title TEXT NOT NULL CHECK(length(CAST(title AS BLOB)) BETWEEN 1 AND 256 AND instr(title,char(0))=0)
) STRICT;
CREATE TABLE core_moment_flags (
 source TEXT PRIMARY KEY REFERENCES source_heads(id) ON DELETE CASCADE,
 generation INTEGER NOT NULL CHECK(generation>0),
 skipped INTEGER NOT NULL CHECK(skipped IN (0,1))
) STRICT;
CREATE TABLE core_view_flags (
 view TEXT PRIMARY KEY REFERENCES a_understanding_heads(id) ON DELETE CASCADE,
 generation INTEGER NOT NULL CHECK(generation>0),
 paused INTEGER NOT NULL CHECK(paused IN (0,1)),
 reminder TEXT CHECK(reminder IS NULL OR (length(reminder) BETWEEN 1 AND 280 AND instr(reminder,char(0))=0))
) STRICT;
CREATE TABLE core_attempts (
 id TEXT PRIMARY KEY, purpose TEXT NOT NULL CHECK(purpose IN ('question','feedback','counterexample','alternate','draft')),
 provider TEXT NOT NULL CHECK(provider='gemini'), model TEXT NOT NULL, prompt_version TEXT NOT NULL,
 packet_version INTEGER NOT NULL CHECK(packet_version=1),
 packet_digest TEXT NOT NULL CHECK(length(packet_digest)=64 AND packet_digest NOT GLOB '*[^0-9a-f]*'),
 consumed_at INTEGER NOT NULL, outcome TEXT NOT NULL CHECK(outcome IN ('unknown','sent','failed','rejected','cancelled')),
 expiry INTEGER CHECK(expiry IS NULL OR expiry=consumed_at+2592000),
 retries INTEGER NOT NULL DEFAULT 0 CHECK(retries>=0),
 cleanup_error TEXT CHECK(cleanup_error IN ('busy','io','verify'))
) STRICT;
-- Pinning is separate from confirming a hypothesis. No durable candidate state.
CREATE TABLE core_records (
 id TEXT PRIMARY KEY, kind TEXT NOT NULL CHECK(kind IN ('question','answer','observation','response','supplement')),
 head TEXT NOT NULL,
 FOREIGN KEY(id,head) REFERENCES core_revisions(record,id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE core_revisions (
 id TEXT PRIMARY KEY, record TEXT NOT NULL REFERENCES core_records(id) ON DELETE CASCADE,
 previous TEXT, author TEXT NOT NULL CHECK(author IN ('ai','user')),
 attempt TEXT REFERENCES core_attempts(id), reviewed_at TEXT NOT NULL,
 state TEXT NOT NULL CHECK(state IN ('reviewed','invalidated')),
 UNIQUE(record,id), FOREIGN KEY(record,previous) REFERENCES core_revisions(record,id) DEFERRABLE INITIALLY DEFERRED,
 CHECK((author='ai' AND attempt IS NOT NULL) OR (author='user' AND attempt IS NULL))
) STRICT;
CREATE TABLE core_record_text (
 revision TEXT PRIMARY KEY REFERENCES core_revisions(id) ON DELETE CASCADE,
 text TEXT NOT NULL CHECK(length(CAST(text AS BLOB)) BETWEEN 1 AND 32768 AND instr(text,char(0))=0)
) STRICT;
CREATE TABLE core_inputs (
 revision TEXT NOT NULL REFERENCES core_revisions(id) ON DELETE CASCADE,
 ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 1 AND 6),
 role TEXT NOT NULL CHECK(role IN ('moment','question','answer','observation','interpretation','supplement')),
 source_revision TEXT REFERENCES source_revisions(id), parent_revision TEXT REFERENCES core_revisions(id),
 state TEXT NOT NULL CHECK(state IN ('bound','removed','session_only')),
 PRIMARY KEY(revision,ordinal), UNIQUE(revision,role),
 CHECK((state='bound' AND ((role='moment' AND source_revision IS NOT NULL AND parent_revision IS NULL)
 OR (role<>'moment' AND source_revision IS NULL AND parent_revision IS NOT NULL)))
 OR (state<>'bound' AND source_revision IS NULL AND parent_revision IS NULL))
) STRICT;
CREATE TABLE core_view_links (
 revision TEXT NOT NULL REFERENCES a_understanding_revisions(id) ON DELETE CASCADE,
 ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 1 AND 32),
 kind TEXT NOT NULL CHECK(kind IN ('view','record')),
 peer_revision TEXT REFERENCES a_understanding_revisions(id),
 record_revision TEXT REFERENCES core_revisions(id),
 state TEXT NOT NULL CHECK(state IN ('bound','removed')),
 PRIMARY KEY(revision,ordinal),
 CHECK((state='bound' AND ((kind='view' AND peer_revision IS NOT NULL AND peer_revision<>revision AND record_revision IS NULL)
 OR (kind='record' AND peer_revision IS NULL AND record_revision IS NOT NULL)))
 OR (state='removed' AND peer_revision IS NULL AND record_revision IS NULL))
) STRICT;
CREATE TABLE core_assistance (
 revision TEXT PRIMARY KEY REFERENCES a_understanding_revisions(id) ON DELETE CASCADE,
 attempt TEXT NOT NULL REFERENCES core_attempts(id), adopted_at TEXT NOT NULL
) STRICT;
CREATE INDEX core_input_source ON core_inputs(source_revision);
CREATE INDEX core_input_parent ON core_inputs(parent_revision);
CREATE INDEX core_link_peer ON core_view_links(peer_revision);
CREATE INDEX core_link_record ON core_view_links(record_revision);
CREATE INDEX core_cleanup ON core_attempts(expiry);
CREATE TRIGGER core_preferences_INSERT BEFORE INSERT ON core_preferences
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_preferences_UPDATE BEFORE UPDATE ON core_preferences
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_preferences_DELETE BEFORE DELETE ON core_preferences
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_titles_INSERT BEFORE INSERT ON core_titles
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_titles_DELETE BEFORE DELETE ON core_titles
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_titles_immutable BEFORE UPDATE ON core_titles
BEGIN SELECT RAISE(ABORT,'core_immutable'); END;
CREATE TRIGGER core_moment_flags_INSERT BEFORE INSERT ON core_moment_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_moment_flags_UPDATE BEFORE UPDATE ON core_moment_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_moment_flags_DELETE BEFORE DELETE ON core_moment_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_flags_INSERT BEFORE INSERT ON core_view_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_flags_UPDATE BEFORE UPDATE ON core_view_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_flags_DELETE BEFORE DELETE ON core_view_flags
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_attempts_INSERT BEFORE INSERT ON core_attempts
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_attempts_UPDATE BEFORE UPDATE ON core_attempts
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_attempts_DELETE BEFORE DELETE ON core_attempts
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_records_INSERT BEFORE INSERT ON core_records
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_records_UPDATE BEFORE UPDATE ON core_records
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_records_DELETE BEFORE DELETE ON core_records
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_revisions_INSERT BEFORE INSERT ON core_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_revisions_UPDATE BEFORE UPDATE ON core_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_revisions_DELETE BEFORE DELETE ON core_revisions
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_record_text_INSERT BEFORE INSERT ON core_record_text
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_record_text_DELETE BEFORE DELETE ON core_record_text
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_record_text_immutable BEFORE UPDATE ON core_record_text
BEGIN SELECT RAISE(ABORT,'core_immutable'); END;
CREATE TRIGGER core_inputs_INSERT BEFORE INSERT ON core_inputs
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_inputs_UPDATE BEFORE UPDATE ON core_inputs
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_inputs_DELETE BEFORE DELETE ON core_inputs
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_links_INSERT BEFORE INSERT ON core_view_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_links_UPDATE BEFORE UPDATE ON core_view_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_view_links_DELETE BEFORE DELETE ON core_view_links
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_assistance_INSERT BEFORE INSERT ON core_assistance
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_assistance_DELETE BEFORE DELETE ON core_assistance
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_assistance_immutable BEFORE UPDATE ON core_assistance
BEGIN SELECT RAISE(ABORT,'core_immutable'); END;

-- V15-FULL-02 A. Design for a separate empty synthetic profile only.
CREATE TABLE core_review_events (
 seq INTEGER PRIMARY KEY CHECK(seq>0),
 event_id TEXT NOT NULL UNIQUE CHECK(length(event_id)=32 AND event_id NOT GLOB '*[^0-9a-f]*'),
 source_revision TEXT NOT NULL REFERENCES source_revisions(id) ON DELETE CASCADE,
 subject TEXT NOT NULL CHECK(subject IN ('question','answer','observation','response','draft','supplement')),
 revision_id TEXT NOT NULL CHECK(length(revision_id)=32 AND revision_id NOT GLOB '*[^0-9a-f]*'),
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^0-9a-f]*'),
 action TEXT NOT NULL CHECK(action IN ('confirmed','rejected','skipped','corrected','superseded','invalidated','deleted','purged')),
 actor TEXT NOT NULL CHECK(actor IN ('user','system')),
 occurred_at INTEGER NOT NULL CHECK(occurred_at>0),
 UNIQUE(revision_id,action),
 CHECK(action IN ('superseded','invalidated','purged') OR actor='user'),
 CHECK(action NOT IN ('rejected','skipped') OR subject NOT IN ('answer','supplement'))
) STRICT;
CREATE INDEX core_review_parent ON core_review_events(source_revision,seq);
CREATE UNIQUE INDEX core_review_choice ON core_review_events(revision_id)
 WHERE action IN ('confirmed','rejected','skipped');
CREATE TRIGGER core_review_validate BEFORE INSERT ON core_review_events
WHEN EXISTS(SELECT 1 FROM core_review_events e WHERE e.revision_id=NEW.revision_id AND
  (e.digest<>NEW.digest OR e.subject<>NEW.subject OR e.source_revision<>NEW.source_revision
   OR e.action IN ('rejected','skipped','purged') OR NEW.action IN ('rejected','skipped')))
 OR NOT EXISTS(SELECT 1 FROM source_revisions r JOIN source_heads h ON h.id=r.source_id
               WHERE r.id=NEW.source_revision AND h.lifecycle_state='active')
BEGIN SELECT RAISE(ABORT,'inconsistent_review'); END;
CREATE TRIGGER core_review_immutable BEFORE UPDATE ON core_review_events
BEGIN SELECT RAISE(ABORT,'immutable_review'); END;
CREATE TABLE core_filter_sets (
 source_revision TEXT PRIMARY KEY REFERENCES source_revisions(id) ON DELETE CASCADE,
 generation INTEGER NOT NULL CHECK(generation>0)
) STRICT;
CREATE TABLE core_filter_terms (
 source_revision TEXT NOT NULL REFERENCES core_filter_sets(source_revision) ON DELETE CASCADE,
 facet TEXT NOT NULL CHECK(facet IN ('theme','emotion','relationship','value_conflict')),
 ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 1 AND 8),
 term TEXT NOT NULL CHECK(length(trim(term)) BETWEEN 1 AND 40 AND instr(term,char(0))=0 AND length(CAST(term AS BLOB))<=160),
 counterpart TEXT NOT NULL DEFAULT '' CHECK(length(counterpart)<=40 AND instr(counterpart,char(0))=0 AND length(CAST(counterpart AS BLOB))<=160),
 PRIMARY KEY(source_revision,facet,ordinal),
 UNIQUE(source_revision,facet,term,counterpart),
 CHECK((facet='value_conflict' AND length(trim(counterpart))>0 AND trim(term)<>trim(counterpart))
        OR (facet<>'value_conflict' AND counterpart=''))
) STRICT;
CREATE TRIGGER core_terms_immutable BEFORE UPDATE ON core_filter_terms
BEGIN SELECT RAISE(ABORT,'replace_checked_terms'); END;
CREATE TRIGGER core_review_keep_until_parent BEFORE DELETE ON core_review_events
WHEN EXISTS(SELECT 1 FROM source_revisions r JOIN source_heads h ON h.id=r.source_id
            WHERE r.id=OLD.source_revision AND h.lifecycle_state='active')
BEGIN SELECT RAISE(ABORT,'active_review_parent'); END;
CREATE TRIGGER core_review_events_INSERT BEFORE INSERT ON core_review_events
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_review_events_UPDATE BEFORE UPDATE ON core_review_events
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_review_events_DELETE BEFORE DELETE ON core_review_events
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_sets_INSERT BEFORE INSERT ON core_filter_sets
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_sets_UPDATE BEFORE UPDATE ON core_filter_sets
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_sets_DELETE BEFORE DELETE ON core_filter_sets
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_terms_INSERT BEFORE INSERT ON core_filter_terms
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_terms_UPDATE BEFORE UPDATE ON core_filter_terms
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
CREATE TRIGGER core_filter_terms_DELETE BEFORE DELETE ON core_filter_terms
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;

-- Design input only. All times are UTC seconds. This file never opens a profile.
-- Unique, native-only consent and packet tokens. No retry or payload column.
CREATE TABLE p4_attempt (
 id TEXT PRIMARY KEY,
 consent TEXT NOT NULL UNIQUE,
 packet TEXT NOT NULL UNIQUE,
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^0-9a-f]*'),
 purpose TEXT NOT NULL CHECK(purpose IN
   ('tension_review','recurrence_review','change_review','perspective_question','view_draft')),
 provider TEXT NOT NULL CHECK(provider='gemini'),
 model TEXT NOT NULL CHECK(length(model) BETWEEN 1 AND 96),
 locale TEXT NOT NULL CHECK(locale IN ('zh-TW','en','ja')),
 packet_version INTEGER NOT NULL CHECK(packet_version=1),
 harness INTEGER NOT NULL CHECK(harness>0),
 prompt INTEGER NOT NULL CHECK(prompt>0),
 evaluator INTEGER NOT NULL CHECK(evaluator>0),
 safety INTEGER NOT NULL CHECK(safety>0),
 output_version INTEGER NOT NULL CHECK(output_version>0),
 prepared INTEGER NOT NULL CHECK(prepared>=0),
 consumed INTEGER NOT NULL CHECK(consumed>=prepared AND consumed<prepared+120),
 outcome TEXT NOT NULL CHECK(outcome IN
   ('uncertain','failed','cancelled','stale','invalid','insufficient','none','candidate',
    'rejected','expired','accepted','adopted','removed')),
 generated INTEGER CHECK(generated IS NULL OR generated>=consumed),
 closed INTEGER CHECK(closed IS NULL OR closed>=consumed),
 expiry INTEGER,
 retries INTEGER NOT NULL DEFAULT 0 CHECK(retries>=0),
 cleanup_error TEXT CHECK(cleanup_error IN ('io','busy','verify')),
 CHECK((outcome IN ('accepted','adopted') AND expiry IS NULL AND closed IS NULL) OR
       (outcome='removed' AND closed IS NOT NULL AND expiry IS NOT NULL AND expiry=closed+2592000) OR
       (outcome NOT IN ('accepted','adopted','removed') AND closed IS NULL AND
        expiry IS NOT NULL AND expiry=consumed+2592000)),
 CHECK(outcome NOT IN ('candidate','accepted','adopted') OR generated IS NOT NULL),
 CHECK(outcome<>'accepted' OR purpose IN ('tension_review','recurrence_review','change_review')),
 CHECK(outcome<>'adopted' OR purpose='view_draft')
) STRICT;

CREATE TABLE p4_hypothesis (
 id TEXT PRIMARY KEY,
 attempt TEXT NOT NULL UNIQUE REFERENCES p4_attempt(id),
 head TEXT NOT NULL,
 state TEXT NOT NULL CHECK(state IN ('current','invalidated')),
 invalidated INTEGER,
 reason TEXT CHECK(reason IN ('corrected','deleted','superseded','rejected','ineligible')),
 CHECK((state='current' AND invalidated IS NULL AND reason IS NULL) OR
       (state='invalidated' AND invalidated IS NOT NULL AND reason IS NOT NULL)),
 FOREIGN KEY(id,head) REFERENCES p4_revision(hypothesis,id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE TABLE p4_revision (
 id TEXT PRIMARY KEY,
 hypothesis TEXT NOT NULL REFERENCES p4_hypothesis(id) ON DELETE CASCADE,
 seq INTEGER NOT NULL CHECK(seq>=1),
 previous TEXT,
 author TEXT NOT NULL CHECK(author IN ('ai_accepted','user_edited')),
 reviewed INTEGER NOT NULL,
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^0-9a-f]*'),
 UNIQUE(hypothesis,id), UNIQUE(hypothesis,seq), UNIQUE(hypothesis,previous),
 FOREIGN KEY(hypothesis,previous) REFERENCES p4_revision(hypothesis,id) DEFERRABLE INITIALLY DEFERRED,
 CHECK((seq=1 AND previous IS NULL) OR
       (seq>1 AND previous IS NOT NULL AND previous<>id AND author='user_edited'))
) STRICT;

CREATE TABLE p4_text (
 revision TEXT PRIMARY KEY REFERENCES p4_revision(id) ON DELETE CASCADE,
 body TEXT NOT NULL CHECK(length(CAST(body AS BLOB)) BETWEEN 1 AND 32768)
) STRICT;

-- Exact wire body (without auth), local alias map and original validated AI answer.
CREATE TABLE p4_archive (
 hypothesis TEXT PRIMARY KEY REFERENCES p4_hypothesis(id) ON DELETE CASCADE,
 wire BLOB NOT NULL CHECK(length(wire) BETWEEN 1 AND 8192),
 manifest BLOB NOT NULL CHECK(length(manifest) BETWEEN 1 AND 32768),
 original BLOB NOT NULL CHECK(length(original) BETWEEN 1 AND 32768)
) STRICT;

-- Separate origin for an explicitly adopted writing aid. Never a hypothesis.
CREATE TABLE p4_adoption (
 revision TEXT PRIMARY KEY REFERENCES a_understanding_revisions(id),
 attempt TEXT NOT NULL UNIQUE REFERENCES p4_attempt(id),
 adopted INTEGER NOT NULL
) STRICT;

-- Typed historical identifiers survive source removal. Owner resolves exact heads
-- and revisions in Tx E. No cascading FK back to a source or fallback by text.
CREATE TABLE p4_input (
 attempt TEXT NOT NULL REFERENCES p4_attempt(id),
 ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 1 AND 32),
 kind TEXT NOT NULL CHECK(kind IN ('moment','answer','evidence','view','pattern')),
 target TEXT NOT NULL,
 revision TEXT NOT NULL,
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^0-9a-f]*'),
 author TEXT NOT NULL CHECK(author IN ('user','reviewed_ai')),
 supports INTEGER NOT NULL CHECK(supports IN (0,1)),
 counters INTEGER NOT NULL CHECK(counters IN (0,1)),
 PRIMARY KEY(attempt,ordinal), UNIQUE(attempt,kind,target),
 CHECK(kind NOT IN ('moment','answer','view') OR author='user'),
 CHECK(kind NOT IN ('view','pattern') OR (supports=0 AND counters=0))
) STRICT;

CREATE TABLE p4_event (
 hypothesis TEXT NOT NULL REFERENCES p4_hypothesis(id) ON DELETE CASCADE,
 seq INTEGER NOT NULL CHECK(seq>=1),
 revision TEXT NOT NULL,
 action TEXT NOT NULL CHECK(action IN ('accept','edit_accept','revise','invalidate','purge')),
 actor TEXT NOT NULL CHECK(actor IN ('user','system')),
 happened INTEGER NOT NULL,
 PRIMARY KEY(hypothesis,seq),
 FOREIGN KEY(hypothesis,revision) REFERENCES p4_revision(hypothesis,id) DEFERRABLE INITIALLY DEFERRED,
 CHECK((seq=1 AND action IN ('accept','edit_accept')) OR
       (seq>1 AND action IN ('revise','invalidate','purge'))),
 CHECK((actor='system')=(action='invalidate'))
) STRICT;

CREATE INDEX p4_due ON p4_attempt(expiry) WHERE expiry IS NOT NULL;
CREATE INDEX p4_reverse ON p4_input(kind,target,revision);

CREATE TRIGGER p4_new BEFORE INSERT ON p4_attempt
WHEN NEW.outcome<>'uncertain' OR NEW.generated IS NOT NULL
BEGIN SELECT RAISE(ABORT,'p4_consume_first'); END;
CREATE TRIGGER p4_binding BEFORE UPDATE OF id,consent,packet,digest,purpose,provider,model,
 locale,packet_version,harness,prompt,evaluator,safety,output_version,prepared,consumed ON p4_attempt
BEGIN SELECT RAISE(ABORT,'p4_bound'); END;
CREATE TRIGGER p4_state BEFORE UPDATE OF outcome ON p4_attempt
WHEN NOT ((OLD.outcome='uncertain' AND NEW.outcome IN
            ('failed','cancelled','stale','invalid','insufficient','none','candidate'))
 OR (OLD.outcome='candidate' AND NEW.outcome IN
            ('rejected','expired','cancelled','stale','accepted','adopted'))
 OR (OLD.outcome IN ('accepted','adopted') AND NEW.outcome='removed'))
BEGIN SELECT RAISE(ABORT,'p4_terminal'); END;
CREATE TRIGGER p4_accept BEFORE INSERT ON p4_hypothesis
WHEN NEW.state<>'current' OR NOT EXISTS
 (SELECT 1 FROM p4_attempt WHERE id=NEW.attempt AND outcome='accepted')
BEGIN SELECT RAISE(ABORT,'p4_no_acceptance'); END;
CREATE TRIGGER p4_adopt BEFORE INSERT ON p4_adoption
WHEN NOT EXISTS (SELECT 1 FROM p4_attempt WHERE id=NEW.attempt AND outcome='adopted')
 OR NOT EXISTS (SELECT 1 FROM a_understanding_revisions WHERE id=NEW.revision AND author IN ('assisted','adopted_ai'))
BEGIN SELECT RAISE(ABORT,'p4_no_adoption'); END;
CREATE TRIGGER p4_link BEFORE INSERT ON p4_input
WHEN NOT EXISTS (SELECT 1 FROM p4_hypothesis WHERE attempt=NEW.attempt AND state='current')
 AND NOT EXISTS (SELECT 1 FROM p4_adoption WHERE attempt=NEW.attempt)
BEGIN SELECT RAISE(ABORT,'p4_no_owner'); END;
CREATE TRIGGER p4_frozen BEFORE UPDATE ON p4_hypothesis
WHEN OLD.state='invalidated' OR NEW.attempt<>OLD.attempt OR NEW.id<>OLD.id
 OR (NEW.state='invalidated' AND (NEW.head<>OLD.head
 OR EXISTS (SELECT 1 FROM p4_archive WHERE hypothesis=OLD.id)
 OR EXISTS (SELECT 1 FROM p4_text t JOIN p4_revision r ON r.id=t.revision
             WHERE r.hypothesis=OLD.id AND t.revision<>OLD.head)))
BEGIN SELECT RAISE(ABORT,'p4_freeze'); END;
CREATE TRIGGER p4_no_old_text BEFORE INSERT ON p4_text
WHEN EXISTS (SELECT 1 FROM p4_revision r JOIN p4_hypothesis h ON h.id=r.hypothesis
 WHERE r.id=NEW.revision AND h.state='invalidated')
BEGIN SELECT RAISE(ABORT,'p4_ineligible'); END;
CREATE TRIGGER p4_sequence BEFORE INSERT ON p4_revision
WHEN NOT EXISTS (SELECT 1 FROM p4_hypothesis WHERE id=NEW.hypothesis AND state='current')
 OR (NEW.seq>1 AND NOT EXISTS
 (SELECT 1 FROM p4_revision r JOIN p4_hypothesis h ON h.id=r.hypothesis
  WHERE h.id=NEW.hypothesis AND r.id=NEW.previous AND h.head=r.id
  AND r.seq+1=NEW.seq AND r.reviewed<=NEW.reviewed))
BEGIN SELECT RAISE(ABORT,'p4_revision_order'); END;
CREATE TRIGGER p4_packet BEFORE INSERT ON p4_archive
WHEN NOT EXISTS (SELECT 1 FROM p4_hypothesis WHERE id=NEW.hypothesis AND state='current')
BEGIN SELECT RAISE(ABORT,'p4_stale_packet'); END;
CREATE TRIGGER p4_unlink BEFORE UPDATE OF outcome ON p4_attempt
WHEN NEW.outcome='removed' AND
 (EXISTS (SELECT 1 FROM p4_hypothesis WHERE attempt=OLD.id)
 OR EXISTS (SELECT 1 FROM p4_adoption WHERE attempt=OLD.id)
 OR EXISTS (SELECT 1 FROM p4_input WHERE attempt=OLD.id))
BEGIN SELECT RAISE(ABORT,'p4_linked'); END;
CREATE TRIGGER p4_generation BEFORE UPDATE OF generated ON p4_attempt
WHEN OLD.generated IS NOT NULL OR OLD.outcome<>'uncertain' OR NEW.outcome<>'candidate'
BEGIN SELECT RAISE(ABORT,'p4_generated'); END;
CREATE TRIGGER p4_forward BEFORE UPDATE OF head ON p4_hypothesis
WHEN NEW.head<>OLD.head AND NOT EXISTS (SELECT 1 FROM p4_revision
  WHERE hypothesis=OLD.id AND previous=OLD.head AND id=NEW.head)
BEGIN SELECT RAISE(ABORT,'p4_head_order'); END;
CREATE TRIGGER p4_order BEFORE INSERT ON p4_event
WHEN NEW.seq<>COALESCE((SELECT MAX(seq)+1 FROM p4_event WHERE hypothesis=NEW.hypothesis),1)
 OR NOT EXISTS (SELECT 1 FROM p4_revision WHERE hypothesis=NEW.hypothesis AND id=NEW.revision
                AND reviewed<=NEW.happened)
 OR EXISTS (SELECT 1 FROM p4_event WHERE hypothesis=NEW.hypothesis AND happened>NEW.happened)
BEGIN SELECT RAISE(ABORT,'p4_event_order'); END;
CREATE TRIGGER p4_keep_head BEFORE DELETE ON p4_text
WHEN EXISTS (SELECT 1 FROM p4_hypothesis WHERE head=OLD.revision)
BEGIN SELECT RAISE(ABORT,'p4_current_text'); END;
CREATE TRIGGER p4_no_refill BEFORE INSERT ON p4_text
WHEN EXISTS (SELECT 1 FROM p4_event WHERE revision=NEW.revision AND action='purge')
BEGIN SELECT RAISE(ABORT,'p4_purged'); END;
CREATE TRIGGER p4_attempt_INSERT BEFORE INSERT ON p4_attempt
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_attempt_UPDATE BEFORE UPDATE ON p4_attempt
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_attempt_DELETE BEFORE DELETE ON p4_attempt
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_hypothesis_INSERT BEFORE INSERT ON p4_hypothesis
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_hypothesis_UPDATE BEFORE UPDATE ON p4_hypothesis
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_hypothesis_DELETE BEFORE DELETE ON p4_hypothesis
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_revision_INSERT BEFORE INSERT ON p4_revision
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_revision_UPDATE BEFORE UPDATE ON p4_revision

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_revision_DELETE BEFORE DELETE ON p4_revision
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_text_INSERT BEFORE INSERT ON p4_text
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_text_UPDATE BEFORE UPDATE ON p4_text

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_text_DELETE BEFORE DELETE ON p4_text
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_archive_INSERT BEFORE INSERT ON p4_archive
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_archive_UPDATE BEFORE UPDATE ON p4_archive

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_archive_DELETE BEFORE DELETE ON p4_archive
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_adoption_INSERT BEFORE INSERT ON p4_adoption
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_adoption_UPDATE BEFORE UPDATE ON p4_adoption

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_adoption_DELETE BEFORE DELETE ON p4_adoption
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_input_INSERT BEFORE INSERT ON p4_input
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_input_UPDATE BEFORE UPDATE ON p4_input

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_input_DELETE BEFORE DELETE ON p4_input
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_event_INSERT BEFORE INSERT ON p4_event
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_event_UPDATE BEFORE UPDATE ON p4_event

BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
CREATE TRIGGER p4_event_DELETE BEFORE DELETE ON p4_event
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
PRAGMA user_version=15004;
