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
