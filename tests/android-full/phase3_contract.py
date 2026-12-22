"""Cross-parent, retention and transition probes using only the pinned 15003 in memory."""
from hashlib import sha256
from pathlib import Path
import sqlite3

sql = (Path(__file__).resolve().parents[2]/'src-tauri/schema/schema_core_15003.sql').read_bytes()
assert sha256(sql).hexdigest()=='5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b'
c = sqlite3.connect(':memory:')
c.executescript('PRAGMA foreign_keys=ON;'+sql.decode())
q = c.execute
q("INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
for i in ['a','b']:
    q("INSERT INTO source_revisions VALUES(?,?,1,NULL,'user','created','utf8-text-v1',?,'t')",('r'+i,i,sha256(i.encode()).hexdigest()))
    q("INSERT INTO source_revision_content VALUES(?,?,1)",('r'+i,i))
    q("INSERT INTO source_heads VALUES(?,?,'active','t','t')",(i,'r'+i))
q("INSERT INTO core_attempts VALUES(?,'question','gemini','gemini-3.1-flash-lite','core.single.zh-Hant.1',1,?,100,'sent',2592100,0,NULL)",('ai_'+'a'*32,'0'*64))
add="INSERT INTO core_review_events VALUES(NULL,?,?,'question',?,?,?,'user',100)"
q(add,('1'*32,'ra','2'*32,'3'*64,'confirmed'))
q(add,('4'*32,'rb','5'*32,'6'*64,'rejected'))
blocked=0
def reject(sql,args=()):
    global blocked
    try:
        q(sql,args)
    except sqlite3.IntegrityError:
        blocked+=1
        return
    raise AssertionError('unexpected write')
reject(add,('7'*32,'rb','2'*32,'3'*64,'deleted'))
reject(add,('7'*32,'ra','2'*32,'0'*64,'deleted'))
reject(add,('7'*32,'rb','5'*32,'6'*64,'confirmed'))
reject(add,('7'*32,'rb','5'*32,'6'*64,'skipped'))
reject("UPDATE core_review_events SET digest=?",('9'*64,))
reject('DELETE FROM core_review_events')
q("DELETE FROM core_attempts WHERE expiry<=2592099")
assert q("SELECT count(*) FROM core_attempts").fetchone()==(1,)
q("DELETE FROM core_attempts WHERE expiry<=2592100")
assert q("SELECT count(*) FROM core_attempts").fetchone()==(0,)
assert q("SELECT count(*) FROM core_review_events").fetchone()==(2,)
q("UPDATE source_heads SET lifecycle_state='deleted', current_revision_id=NULL WHERE id='b'")
q("DELETE FROM core_review_events WHERE source_revision IN (SELECT id FROM source_revisions WHERE source_id='b')")
assert q("SELECT source_revision FROM core_review_events").fetchall()==[('ra',)]
reject(add,('7'*32,'rb','8'*32,'9'*64,'skipped'))
q('DELETE FROM v5_compatibility_write_guard')
c.commit()
assert q('PRAGMA integrity_check').fetchall()==[('ok',)]
assert not q('PRAGMA foreign_key_check').fetchall()
print(blocked, 'SQL refusals; expiry independent of review events; logical parent delete isolated')
