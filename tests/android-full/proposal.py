"""Inspect the proposed fresh-only SQL in :memory:. No file DB or product loader."""
from pathlib import Path
import re
import sqlite3
from hashlib import sha256

root = Path(__file__).resolve().parents[2]
base = (root/'src-tauri/schema/schema_a_f1.sql').read_bytes()
assert sha256(base).hexdigest() == '053ae375a816df6ffe63df58a8ca69d61f2f0f5b225c6a485f087b499c49dc58'
sql = base.decode()
more = "'set_preferences','set_moment_flags','set_view_flags','record_save','record_correct','record_delete','record_skip','ai_consume','ai_settle','ai_cleanup'"
for old, new in [
    ('authoritative_schema=15001','authoritative_schema=15002'),
    ('life-os/android-v15-a/schema-1','life-os/android-v15-core/schema-1'),
    ('com.lifeos.review.v15.a','com.lifeos.review.v15.core'),
    ("export_v2='disabled'", "export_v2='enabled'"),
    ("CHECK(author='user')","CHECK(author IN ('user','assisted','adopted_ai'))"),
    ("'moment_delete')),", "'moment_delete',"+more+")),"),
    ("'source_revision','deletion_ack'", "'source_revision','deletion_ack','core_ack'"),
    ("(result_removed=0 AND result_kind='deletion_ack'", "(result_removed=0 AND result_kind='core_ack' AND result_id IS NULL AND result_revision_id IS NULL AND kind IN ("+more+"))\n   OR (result_removed=0 AND result_kind='deletion_ack'")]:
    assert sql.count(old)==1, old
    sql=sql.replace(old,new)
ext = (root/'docs/validation/v15-full/design/local.sql').read_text()
sql += '\n'+ext
tables = re.findall(r'^CREATE TABLE (core_\w+) ', ext, re.M)
for table in tables:
    operations = ('INSERT','DELETE') if table in ('core_titles','core_record_text','core_assistance') else ('INSERT','UPDATE','DELETE')
    for op in operations:
        sql+=f"""CREATE TRIGGER {table}_{op} BEFORE {op} ON {table}
WHEN (SELECT COUNT(*) FROM v5_compatibility_write_guard)!=1
BEGIN SELECT RAISE(ABORT,'core_requires_checked_transaction'); END;
"""
    if 'UPDATE' not in operations:
        sql+=f"""CREATE TRIGGER {table}_immutable BEFORE UPDATE ON {table}
BEGIN SELECT RAISE(ABORT,'core_immutable'); END;
"""
sql+='PRAGMA user_version=15002;\n'
con = sqlite3.connect(':memory:')
con.executescript('PRAGMA foreign_keys=ON;'+sql)
assert con.execute('PRAGMA user_version').fetchone()==(15002,)
assert con.execute('PRAGMA foreign_key_check').fetchall()==[]
assert con.execute('PRAGMA integrity_check').fetchall()==[('ok',)]
assert len(tables)==11
def refused(statement, params=()):
    try:
        con.execute(statement,params)
    except sqlite3.IntegrityError:
        return
    raise AssertionError(statement)
prefs='INSERT INTO core_preferences VALUES(1,1,?,?,?,?,?,NULL)'
valid=(5,2,'zh-TW','month',365)
refused(prefs,valid)
con.execute("INSERT INTO v5_compatibility_write_guard VALUES(1,?)", ('a'*40,))
for i,v in [(0,6),(1,3),(2,'xx'),(3,'daily'),(4,366),(4,0)]:
    invalid=list(valid)
    invalid[i]=v
    refused(prefs,invalid)
con.execute(prefs,valid)
refused("INSERT INTO core_titles VALUES('missing','X')")
refused("INSERT INTO core_view_flags VALUES('missing',1,1,NULL)")
refused("INSERT INTO core_attempts VALUES('x','question','gemini','model','v1',1,?,1,'sent',2,0,NULL)",('a'*64,))
refused("INSERT INTO core_attempts VALUES('x','history','gemini','model','v1',1,?,1,'sent',NULL,0,NULL)",('a'*64,))
con.execute("INSERT INTO a_operation_receipts VALUES('o','set_preferences','pending','t',NULL,NULL,NULL,NULL,0)")
refused("INSERT INTO a_operation_receipts VALUES('q','moment_create','pending','t',NULL,NULL,NULL,NULL,0)")
con.execute("UPDATE a_operation_receipts SET state='committed',settled_at='t2',result_kind='core_ack' WHERE op_id='o'")
con.execute("DELETE FROM v5_compatibility_write_guard")
assert not con.execute('PRAGMA foreign_key_check').fetchall()
print('proposal sha256',sha256(sql.encode()).hexdigest(),len(tables),'additive tables, 12 constraint refusals, sqlite',sqlite3.sqlite_version)
