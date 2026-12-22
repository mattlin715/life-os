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
