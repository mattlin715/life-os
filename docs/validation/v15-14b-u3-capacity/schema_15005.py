"""Fresh, synthetic SQL contract only. Does not open an existing database."""
from hashlib import sha256
from pathlib import Path
import json
import sqlite3
import sys

source = Path(__file__).resolve().parents[3] / "src-tauri/schema/schema_core_15004.sql"
base = source.read_bytes()
assert sha256(base).hexdigest() == "374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2"
sql = base.decode()
for before, after, n in [
    ("=15004", "=15005", 2),
    ("life-os/android-v15-core/schema-3", "life-os/android-v15-core/schema-4", 1),
    ("ordinal BETWEEN 1 AND 32", "ordinal >= 1", 3),
    ("length(CAST(body AS BLOB)) BETWEEN 1 AND 32768", "length(CAST(body AS BLOB)) >= 1", 2),
    ("length(CAST(text AS BLOB)) BETWEEN 1 AND 32768", "length(CAST(text AS BLOB)) >= 1", 1),
    ("length(wire) BETWEEN 1 AND 8192", "length(wire) >= 1", 1),
    ("length(manifest) BETWEEN 1 AND 32768", "length(manifest) >= 1", 1),
    ("length(original) BETWEEN 1 AND 32768", "length(original) >= 1", 1),
]:
    assert sql.count(before) == n, before
    sql = sql.replace(before, after)
digest = sha256(sql.encode()).hexdigest()
assert digest == "aa1967b41410e505a76855b2a95fdefc66d443eb26c043de8441f8cecbeb8d00"
if sys.argv[1:] == ["--sql"]:
    sys.stdout.buffer.write(sql.encode())
    sys.exit()
print("DDL 15005 SHA-256", digest)
db = sqlite3.connect(":memory:")
db.executescript("PRAGMA foreign_keys=ON; PRAGMA temp_store=MEMORY;" + sql)
assert db.execute("PRAGMA user_version").fetchone() == (15005,)
assert db.execute("PRAGMA foreign_keys").fetchone() == (1,)

def run(stmt, *args):
    return db.execute(stmt, args).fetchall()

def refuse(stmt, *args):
    try:
        run(stmt, *args)
    except sqlite3.IntegrityError:
        return
    raise AssertionError(stmt)

def integrity():
    assert run("PRAGMA integrity_check") == [("ok",)]
    assert not run("PRAGMA foreign_key_check")

def blob(value):
    return json.dumps(value, ensure_ascii=False).encode()

lines = [str(i) + "合成 synthetic 原文 ことば 🌱" * 500 for i in range(1, 54)]
values = (blob(lines), blob(list(enumerate(lines, 1))), blob({"observation": "".join(lines)}))
body = "".join(lines)
assert all(len(b) > 32768 for b in values)
h = sha256(values[0]).hexdigest()
guard = "INSERT INTO v5_compatibility_write_guard VALUES('fixture','fixture')"
unguard = "DELETE FROM v5_compatibility_write_guard"
consume = """INSERT INTO p4_attempt
(id,consent,packet,digest,purpose,provider,model,locale,packet_version,harness,prompt,
 evaluator,safety,output_version,prepared,consumed,outcome,expiry)
VALUES ('a','c','p',?,'recurrence_review','gemini','fixture','zh-TW',1,1,1,1,1,1,1,10,'uncertain',2592010)"""
refuse(consume, h)
run(guard)
run(consume, h)
run("UPDATE p4_attempt SET outcome='candidate',generated=12")
run("UPDATE p4_attempt SET outcome='accepted',expiry=NULL")
run("INSERT INTO p4_hypothesis VALUES('h','a','r','current',NULL,NULL)")
run("INSERT INTO p4_revision VALUES('r','h',1,NULL,'ai_accepted',13,?)", sha256(body.encode()).hexdigest())
refuse("INSERT INTO p4_text VALUES('r','')")
run("INSERT INTO p4_text VALUES('r',?)", body)
run("INSERT INTO p4_event VALUES('h',1,'r','accept','user',13)")
link = "INSERT INTO p4_input VALUES('a',?,'moment',?,'v1',?,'user',1,0)"
refuse(link, 0, 'm0', h)
for i, text in enumerate(lines, 1):
    run(link, i, 'm'+str(i), sha256(text.encode()).hexdigest())
refuse(link, 54, 'm1', h)
archive = "INSERT INTO p4_archive VALUES('h',?,?,?)"
for i in range(3):
    invalid = list(values)
    invalid[i] = b''
    refuse(archive, *invalid)
run(archive, *values)
refuse("UPDATE p4_archive SET wire=x'11'")
run(unguard)
db.commit()
integrity()
# Roundtrip a complete SQL dump in fresh memory. This is not Android import.
copy = sqlite3.connect(":memory:")
copy.executescript("\n".join(db.iterdump()))
assert copy.execute("SELECT wire,manifest,original FROM p4_archive").fetchall() == [values]
assert copy.execute("SELECT body FROM p4_text").fetchall() == [(body,)]
assert copy.execute("SELECT COUNT(*) FROM p4_input").fetchone() == (53,)
assert not copy.execute("PRAGMA foreign_key_check").fetchall()
print("PASS 53 dependencies, bytes", list(map(len,values)), "SQL dump roundtrip")
invalidate = "UPDATE p4_hypothesis SET state='invalidated',invalidated=15,reason='corrected'"
run(guard)
refuse(invalidate)
run("DELETE FROM p4_archive")
run(invalidate)
db.rollback()
assert run("SELECT wire,manifest,original FROM p4_archive") == [values]
run(guard)
run("DELETE FROM p4_archive")
run(invalidate)
run("INSERT INTO p4_event VALUES('h',2,'r','invalidate','system',15)")
refuse(archive, *values)
assert run("SELECT body FROM p4_text") == [(body,)]
run("DELETE FROM p4_hypothesis")
run("DELETE FROM p4_input")
run("UPDATE p4_attempt SET outcome='removed',closed=20,expiry=2592020")
run(unguard)
db.commit()
integrity()
for table in ('input','archive','text','revision','hypothesis','event'):
    assert not run("SELECT 1 FROM p4_"+table)
print("PASS invalidation, rollback, head retention, purge, integrity, 10 refusals")
