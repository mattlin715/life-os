"""Show the boundary of the fixed old contract, without opening any file database."""
import sqlite3
from pathlib import Path
from hashlib import sha256

src = Path(__file__).resolve().parents[3] / 'src-tauri/schema/schema_core_15003.sql'
body = src.read_bytes()
assert sha256(body).hexdigest() == '5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b'
db = sqlite3.connect(':memory:')
db.executescript('PRAGMA foreign_keys=ON;' + body.decode())
assert db.execute('PRAGMA user_version').fetchone() == (15003,)
assert not db.execute("SELECT name FROM sqlite_schema WHERE name GLOB 'p4_*'").fetchall()
db.execute("INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')")
def probe(op):
    db.execute("""INSERT INTO core_attempts VALUES(?,?,'gemini','fixture','v1',1,?,10,
               'unknown',2592010,0,NULL)""", (op, op, 'a'*64))
probe('question')
for purpose in ['tension_review','recurrence_review','change_review','perspective_question','view_draft']:
    try:
        probe(purpose)
    except sqlite3.IntegrityError as e:
        assert e.sqlite_errorname == 'SQLITE_CONSTRAINT_CHECK' and 'purpose' in str(e)
        print('15003 refused', purpose)
    else:
        raise AssertionError(purpose)
assert db.execute('SELECT purpose FROM core_attempts').fetchall() == [('question',)]
print('Single question control accepted, 5 new purposes refused, no Phase 4 tables.')
