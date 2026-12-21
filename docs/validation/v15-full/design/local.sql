-- PROPOSED. Fresh 15002 only, never an ALTER or a migration.
CREATE TABLE core_preferences (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 generation INTEGER NOT NULL CHECK(generation>0),
 tone INTEGER NOT NULL CHECK(tone BETWEEN 0 AND 5),
 font INTEGER NOT NULL CHECK(font BETWEEN 0 AND 2),
 locale TEXT NOT NULL CHECK(locale IN ('zh-TW','ja','en')),
 frequency TEXT NOT NULL CHECK(frequency IN ('week','twoWeeks','month','off')),
 days INTEGER NOT NULL CHECK(days BETWEEN 1 AND 365),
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
