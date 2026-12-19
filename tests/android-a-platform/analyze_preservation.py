"""Read-only comparison of exported *copies*, never a device writer/verifier.
Usage: python analyze_preservation.py BEFORE.db AFTER.db UI_SUITE.json LEDGER.json
All pre-existing rows must survive byte/value-identically. New synthetic rows
are reported separately. This does not substitute for the product S3 verifier.
"""
import collections, hashlib, json, pathlib, sqlite3, sys

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(path):
    db=sqlite3.connect(path.resolve().as_uri()+'?mode=ro&immutable=1',uri=True)
    db.execute('PRAGMA query_only=ON')
    schema=db.execute("SELECT type,name,tbl_name,sql FROM sqlite_master WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name").fetchall()
    tables=[s[1] for s in schema if s[0]=='table']
    # Quote only schema-derived identifiers, not SQL supplied by an artifact.
    result={t:collections.Counter(db.execute('SELECT * FROM "'+t.replace('"','""')+'"').fetchall()) for t in tables}
    integrity=db.execute('PRAGMA integrity_check').fetchall();fk=db.execute('PRAGMA foreign_key_check').fetchall()
    db.close();return schema,result,integrity,fk

def main():
    before,after,suite,ledger=map(pathlib.Path,sys.argv[1:])
    digests={str(p):sha(p) for p in [before,after,suite,ledger]}
    a,old,ai,af=rows(before);b,new,bi,bf=rows(after)
    u=json.loads(suite.read_text());l=json.loads(ledger.read_text())
    missing={t:sum((r-new.get(t,collections.Counter())).values()) for t,r in old.items()}
    missing={t:n for t,n in missing.items() if n}
    added={t:sum((r-old.get(t,collections.Counter())).values()) for t,r in new.items()}
    report={'analysis':'offline exported copies only; no recovery or device open',
      'sqlite_on_analysis_host':sqlite3.sqlite_version,'hashes':digests,'schema_unchanged':a==b,
      'pre_existing_rows_missing_or_changed':missing,'new_rows_by_table':added,
      'integrity_before':ai,'integrity_after':bi,'fk_before':af,'fk_after':bf,
      'ui_suite_status':u.get('status'),'new_ids':l.get('new_ids'),
      'new_ops':l.get('new_ops'),'result':'PASS' if a==b and not missing and ai==bi==[('ok',)] and not af and not bf and u.get('status')=='PASS' else 'FAIL'}
    assert all(sha(pathlib.Path(p))==h for p,h in digests.items()), 'Evidence copy changed while reading'
    print(json.dumps(report,ensure_ascii=False,indent=2));return 0 if report['result']=='PASS' else 1
if __name__=='__main__':raise SystemExit(main())
