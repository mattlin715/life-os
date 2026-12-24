"""Inspect a proposed DDL in a new memory-only SQLite database. No runtime imports."""
from hashlib import sha256
from pathlib import Path
import re
import sqlite3

here = Path(__file__).resolve().parent
schema = here.parents[2] / 'src-tauri/schema/schema_core_15003.sql'
base = schema.read_bytes()
assert sha256(base).hexdigest() == '5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b'
sql = base.decode()
ops = "'p4_consume','p4_settle','p4_accept','p4_revise','p4_remove','p4_purge','p4_cleanup'"
for old, new, count in [
    ('authoritative_schema=15003', 'authoritative_schema=15004', 1),
    ('life-os/android-v15-core/schema-2', 'life-os/android-v15-core/schema-3', 1),
    ('PRAGMA user_version=15003;', '', 1),
    ("'ai_cleanup'))", "'ai_cleanup'," + ops + "))", 2),
]:
    assert sql.count(old) == count
    sql = sql.replace(old, new)
addon = (here / 'proposed.sql').read_bytes().decode()
tables = re.findall(r'^CREATE TABLE (p4_\w+) ', addon, re.M)
assert len(tables) == len(set(tables)) == 8
sql += addon
for table in tables:
    for op in ('INSERT', 'UPDATE', 'DELETE'):
        immutable = op == 'UPDATE' and table not in ('p4_attempt', 'p4_hypothesis')
        check = '' if immutable else 'WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)<>1'
        sql += f"""CREATE TRIGGER {table}_{op} BEFORE {op} ON {table}
{check}
BEGIN SELECT RAISE(ABORT,'p4_checked_write'); END;
"""
sql += 'PRAGMA user_version=15004;\n'
digest = sha256(sql.encode()).hexdigest()
print('DDL 15004 SHA-256', digest)
assert digest == '374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2'
db = sqlite3.connect(':memory:')
db.executescript('PRAGMA foreign_keys=ON; PRAGMA temp_store=MEMORY;' + sql)
assert db.execute('PRAGMA foreign_keys').fetchone() == (1,)
assert db.execute('PRAGMA user_version').fetchone() == (15004,)
print('SQLite', sqlite3.sqlite_version, 'new tables', len(tables))
negative = []

def run(statement, *args):
    return db.execute(statement, args).fetchall()

def refuse(name, statement, *args):
    try:
        run(statement, *args)
    except sqlite3.IntegrityError:
        negative.append(name)
        return
    raise AssertionError(name)

def integrity():
    assert run('PRAGMA foreign_key_check') == []
    assert run('PRAGMA integrity_check') == [('ok',)]

guard = "INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')"
unguard = 'DELETE FROM v5_compatibility_write_guard'
ttl = 2592000
h = sha256(b'synthetic').hexdigest()
consume = """INSERT INTO p4_attempt
(id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,
 evaluator,safety,output_version,prepared,consumed,outcome,expiry)
VALUES (?,?,?,?,?,?,?,?,1,1,1,1,1,1,1,?,'uncertain',?)"""
values = ['a','c','p',h,'tension_review','gemini','fixture','zh-TW',10,ttl+10]
refuse('unguarded', consume, *values)
run(guard)
for i, val, label in [(3,'x'*64,'digest'), (4,'history','old consent purpose'),
                      (4,'combined','mixed purpose'), (5,'fallback','provider'),
                      (7,'xx','locale'), (9,0,'wrong expiry'), (9,None,'immortal attempt')]:
    args = values.copy()
    args[i] = val
    refuse(label, consume, *args)
refuse('120 seconds', consume, *values[:8], 121, ttl+121)
for op in ops.replace("'",'').split(','):
    run("INSERT INTO a_operation_receipts VALUES(?,?,'pending','t',NULL,NULL,NULL,NULL,0)", op, op)
    refuse('no result pointer '+op, """UPDATE a_operation_receipts SET state='committed',
           settled_at='t2',result_kind='core_ack',result_id='text' WHERE op_id=?""", op)
    run("""UPDATE a_operation_receipts SET state='committed',settled_at='t2',
        result_kind='core_ack' WHERE op_id=?""", op)
run(consume, *values)
refuse('replay consent',consume,'b','c','p2',*values[3:])
refuse('replay packet',consume,'b','c2','p',*values[3:])
refuse('rebind model',"UPDATE p4_attempt SET model='other'")
refuse('early accept',"UPDATE p4_attempt SET outcome='accepted',expiry=NULL")
link = "INSERT INTO p4_input VALUES('a',?,'moment',?,'v1',?,'user',?,?)"
refuse('unowned dependency',link,1,'s1',h,1,0)
run("UPDATE p4_attempt SET outcome='candidate',generated=12")
hyp = "INSERT INTO p4_hypothesis VALUES('h','a','r1','current',NULL,NULL)"
refuse('candidate archive', hyp)
archive = "INSERT INTO p4_archive VALUES('h',?,?,?)"
bodies = (b'wire-marker', b'map-marker', b'original-marker')
refuse('before acceptance', archive, *bodies)
run(unguard)
db.commit()
for purpose in ('perspective_question','view_draft','recurrence_review'):
    run(guard)
    run(consume,'b','c2','p2',h,purpose,*values[5:])
    run("UPDATE p4_attempt SET outcome='candidate',generated=11 WHERE id='b'")
    if purpose != 'recurrence_review':
        refuse('no hypothesis from '+purpose,
               "UPDATE p4_attempt SET outcome='accepted',expiry=NULL WHERE id='b'")
    if purpose != 'view_draft':
        refuse('no adoption from '+purpose,
               "UPDATE p4_attempt SET outcome='adopted',expiry=NULL WHERE id='b'")
    run("UPDATE p4_attempt SET outcome='rejected' WHERE id='b'")
    refuse('rejected replay '+purpose,"UPDATE p4_attempt SET outcome='candidate' WHERE id='b'")
    db.rollback()

# Separate adopted draft. Never upgrade it to an accepted hypothesis.
run(guard)
run(consume,'b','c2','p2',h,'view_draft',*values[5:])
run("UPDATE p4_attempt SET outcome='candidate',generated=11 WHERE id='b'")
run("UPDATE p4_attempt SET outcome='adopted',expiry=NULL WHERE id='b'")
for author in ('user','assisted'):
    run("INSERT INTO a_understanding_heads VALUES(?,?,'t','t')",author,'v'+author)
    run("INSERT INTO a_understanding_revisions VALUES(?,?,1,NULL,?,'t')",'v'+author,author,author)
refuse('false user author',"INSERT INTO p4_adoption VALUES('vuser','b',12)")
run("INSERT INTO p4_adoption VALUES('vassisted','b',12)")
refuse('draft as hypothesis',"INSERT INTO p4_hypothesis VALUES('x','b','rev','current',NULL,NULL)")
integrity()
db.rollback()
print('PASS separate assisted adoption, no hypothesis')
run(guard)
run("UPDATE p4_attempt SET outcome='accepted',expiry=NULL")
run(hyp)
run("INSERT INTO p4_revision VALUES('r1','h',1,NULL,'ai_accepted',13,?)", h)
run("INSERT INTO p4_text VALUES('r1','old-marker')")
run("INSERT INTO p4_event VALUES('h',1,'r1','accept','user',13)")
run(link,1,'s1',h,1,0)
run(link,2,'s2',h,0,1)
refuse('same source twice',link,3,'s1',h,0,1)
refuse('overflow',link,33,'s3',h,1,0)
for author, support in [('user',1), ('reviewed_ai',0)]:
    refuse('view eligibility '+author,
           "INSERT INTO p4_input VALUES('a',3,'view','v','v1',?,?,?,0)",h,author,support)
run("INSERT INTO p4_input VALUES('a',3,'view','v','v1',?,'user',0,0)",h)
refuse('oversize packet',archive,b'x'*8193,*bodies[1:])
run(archive,*bodies)
refuse('replace original',"UPDATE p4_archive SET original=x'11'")
refuse('rewrite role',"UPDATE p4_input SET supports=0")
refuse('rewrite review',"UPDATE p4_event SET happened=8")
refuse('skip revision',"INSERT INTO p4_revision VALUES('r2','h',3,'r1','user_edited',14,?)",h)
run("INSERT INTO p4_revision VALUES('r2','h',2,'r1','user_edited',14,?)",h)
run("INSERT INTO p4_text VALUES('r2','accepted-marker')")
run("UPDATE p4_hypothesis SET head='r2'")
run("INSERT INTO p4_event VALUES('h',2,'r2','revise','user',14)")
refuse('head rollback',"UPDATE p4_hypothesis SET head='r1'")
refuse('event gap',"INSERT INTO p4_event VALUES('h',4,'r2','purge','user',15)")
refuse('head purge',"DELETE FROM p4_text WHERE revision='r2'")
run(unguard)
db.commit()
integrity()
print('PASS explicit acceptance, distinct original, ordered revision, support and counter roles')
invalidate = "UPDATE p4_hypothesis SET state='invalidated',invalidated=15,reason='corrected'"
refuse('unguarded purge','DELETE FROM p4_archive')
run(guard)
refuse('snapshot still present',invalidate)
run('DELETE FROM p4_archive')
refuse('superseded text still present',invalidate)
db.rollback()
assert run('SELECT wire,manifest,original FROM p4_archive') == [bodies]
assert run('SELECT state FROM p4_hypothesis') == [('current',)]
print('PASS interrupted invalidation rolls back as a unit in memory')
run(guard)
run('DELETE FROM p4_archive')
run("DELETE FROM p4_text WHERE revision='r1'")
run(invalidate)
run("INSERT INTO p4_event VALUES('h',3,'r2','invalidate','system',15)")
refuse('restore packet',archive,*bodies)
refuse('restore prior text',"INSERT INTO p4_text VALUES('r1','old-marker')")
refuse('reactivate',"UPDATE p4_hypothesis SET state='current',invalidated=NULL,reason=NULL")
refuse('unpin before delete',"UPDATE p4_attempt SET outcome='removed',closed=20,expiry=?",20+ttl)
run(unguard)
db.commit()
assert not run('SELECT * FROM p4_archive')
assert run('SELECT body FROM p4_text') == [('accepted-marker',)]
integrity()
print('PASS invalidated head retained alone, no archive, no resurrection')
run(guard)
run('DELETE FROM p4_hypothesis')
run("DELETE FROM p4_input WHERE attempt='a'")
run("UPDATE p4_attempt SET outcome='removed',closed=20,expiry=?",20+ttl)
assert all(not run('SELECT * FROM '+table) for table in tables if table!='p4_attempt')
run("UPDATE p4_attempt SET retries=1,cleanup_error='io'")
cleanup = 'DELETE FROM p4_attempt WHERE expiry<=? AND cleanup_error IS NULL'
run(cleanup,20+ttl)
assert run('SELECT retries FROM p4_attempt') == [(1,)]
run("UPDATE p4_attempt SET cleanup_error=NULL")
run(cleanup,19+ttl)
assert run('SELECT count(*) FROM p4_attempt') == [(1,)]
run(cleanup,20+ttl)
run(cleanup,20+ttl)
run(unguard)
db.commit()
integrity()
assert not run('SELECT * FROM p4_attempt')
print('PASS deletion, visible cleanup failure, 30-day boundary and repeat cleanup')
print('Refused', len(negative), ', '.join(negative))
print('Design fixtures only. No live graph, transport, device, production cleanup or migration.')
