"""V15-FULL-02. Design inspection in memory only. No runtime wiring or profile."""
import sqlite3
from pathlib import Path
from hashlib import sha256

here = Path(__file__).resolve().parent
base = (here.parents[3]/'src-tauri/schema/schema_core_15002.sql').read_bytes()
assert sha256(base).hexdigest() == '739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845'
sql = base.decode()
for before, after, hits in [
    ('authoritative_schema=15002', 'authoritative_schema=15003', 1),
    ('life-os/android-v15-core/schema-1','life-os/android-v15-core/schema-2', 1),
    ('PRAGMA user_version=15002;', '', 1),
    ("'record_skip',", "'record_skip','record_reject','revision_purge','set_filter_terms',", 2),
    (' last_review_day TEXT CHECK(', ' expand_references INTEGER NOT NULL DEFAULT 1 CHECK(expand_references IN (0,1)),\n last_review_day TEXT CHECK(', 1)
]:
    assert sql.count(before) == hits
    sql = sql.replace(before, after)
sql += (here/'review.sql').read_bytes().decode()
for table in ('core_review_events', 'core_filter_sets', 'core_filter_terms'):
    for op in ('INSERT', 'UPDATE', 'DELETE'):
        sql += f"""CREATE TRIGGER {table}_{op} BEFORE {op} ON {table}
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
"""
sql += 'PRAGMA user_version=15003;\n'
digest = sha256(sql.encode()).hexdigest()
print('15003 proposal SHA-256', digest)
assert digest == '5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b'
db = sqlite3.connect(':memory:')
db.executescript('PRAGMA foreign_keys=ON;'+sql)
def run(statement, *args):
    return db.execute(statement, args).fetchall()
negative = []
def refuse(statement, *args):
    try:
        run(statement, *args)
    except sqlite3.IntegrityError:
        negative.append(statement)
        return
    raise AssertionError(statement)
assert run('PRAGMA user_version') == [(15003,)]
guard = "INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')"
run(guard)
run("INSERT INTO source_revisions VALUES('rev','src',1,NULL,'user','created','utf8-text-v1',?,'t')",sha256(b'abc').hexdigest())
run("INSERT INTO source_revision_content VALUES('rev','abc',3)")
run("INSERT INTO source_heads VALUES('src','rev','active','t','t')")
run('DELETE FROM v5_compatibility_write_guard')
db.commit()
event = "INSERT INTO core_review_events VALUES(NULL,?,'rev',?,?,?,?,?,10)"
args = ['1'*32,'question','2'*32,'3'*64,'rejected','user']
refuse(event,*args)
refuse("INSERT INTO core_filter_sets VALUES('rev',1)")
run(guard)
for index, bad in [(0,'bad'),(1,'hypothesis'),(2,'wrong'),(3,'text'),(4,'closed'),(5,'system'),(1,'answer')]:
    row = args.copy()
    row[index] = bad
    refuse(event,*row)
run(event,*args)
args[0]='4'*32
for action in ('confirmed','skipped','rejected','corrected'):
    args[4]=action
    refuse(event,*args)
refuse("UPDATE core_review_events SET actor='user'")
refuse("DELETE FROM core_review_events")
assert len(run("SELECT * FROM core_review_events")) == 1
run("INSERT INTO core_filter_sets VALUES('rev',1)")
term = "INSERT INTO core_filter_terms VALUES('rev',?,?,?,?)"
for row in [('identity',1,'a',''),('theme',9,'a',''),('emotion',1,'',''),
            ('relationship',1,'a','b'),('value_conflict',1,'a','a'),
            ('value_conflict',1,'a',''),('emotion',1,'a'*41,'')]:
    refuse(term,*row)
for facet in ('emotion','theme','relationship','value_conflict'):
    run(term,facet,1,'a','b' if facet=='value_conflict' else '')
refuse(term,'emotion',2,'a','')
refuse("UPDATE core_filter_terms SET term='other'")
refuse("INSERT INTO core_preferences VALUES(1,1,0,0,'en','week',7,2,NULL)")
run("INSERT INTO a_operation_receipts VALUES('x','record_reject','pending','t',NULL,NULL,NULL,NULL,0)")
run("UPDATE a_operation_receipts SET state='committed',settled_at='t2',result_kind='core_ack' WHERE op_id='x'")
run("DELETE FROM source_heads WHERE id='src'")
for table in ('core_review_events','core_filter_sets','core_filter_terms'):
    assert not run('SELECT * FROM '+table)
run('DELETE FROM v5_compatibility_write_guard')
db.commit()
assert not run('PRAGMA foreign_key_check')
assert run('PRAGMA integrity_check') == [('ok',)]
print(len(negative),'constraint refusals, guarded insert, core_ack and physical parent cascade verified in memory only')
