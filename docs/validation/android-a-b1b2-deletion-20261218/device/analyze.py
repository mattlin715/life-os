"""Offline checks for f57f350a only. Run with the retained private ZIP as argument."""
import sys, sqlite3, tarfile, zipfile, io, hashlib, json
from collections import Counter
from pathlib import Path
assert __debug__
sha=lambda b:hashlib.sha256(b).hexdigest()
z=Path(sys.argv[1])
assert sha(z.read_bytes())=='c9448cf4e9cd390abebe4e1a2a80f0000c628da460d6f7e57e897e08f4a331e0'
with zipfile.ZipFile(z) as archive:
    files={n.split('\\')[-1]:archive.read(n) for n in archive.namelist()}
    assert len(files)==len(archive.namelist())==273
for f in json.loads(files['FILE_HASHES.json']):
    assert sha(files[f['path']])==f['sha256'] and len(files[f['path']])==f['bytes']
def raw(i):
    return next(b for n,b in files.items() if n.startswith(f'{i:03}-') and n.endswith('.stdout'))
assert [raw(i).strip() for i in [2,3,4,5,13,48]]==[b'ASUS_AI2302',b'35',b'arm64-v8a',b'0',b'10246',b'10246']
assert raw(61).decode().startswith('35b40a297188ec692419a1b1c4be2d93605c09656683066ef3b45a0ed6f0f58e')
assert raw(59).decode().startswith('c8145daee4f3d45ccd42538df66085b0a24c029c9c04047b54b963928db4034d')
assert raw(22)==raw(37)==raw(55) and b'status=FAIL' in raw(62)
assert all(raw(i)==raw(i+5) for i in (18,19,33,34,51,52))
with tarfile.open(fileobj=io.BytesIO(raw(63))) as tar:
    ui={m.name.split('/',3)[3]:tar.extractfile(m).read() for m in tar if m.isfile()}
events=[json.loads(l) for l in ui['CHECKPOINTS.jsonl'].splitlines()]
assert events==json.loads(ui['LIFECYCLE.json'])
cases=[e['value'] for e in events if e['tag']=='case_pass']
assert cases==['A-E1','B1-02','A-E2','B1-03-05','B1-03-recreate','B1-06','B1-06-recreate']
assert events[-1]['tag']=='FAIL' and 'Expected one new native effect' in events[-1]['value']
assert len({e['pid'] for e in events})==1
assert sum(e['tag']=='activity_recreated' for e in events)==3
handshakes=[e['value'] for e in events if e['tag']=='read_only_handshake']
assert len(handshakes)==4
for e in handshakes:
    assert e['armed'] and e['protected_count']==3 and {'v15_a_storage_status','v15_a_operation_list'}<={c['command'] for c in e['trace'] if c['phase']=='native_reply'}
ledgers=[json.loads(ui[n])['effects'] for n in sorted(ui) if n.startswith('ledger-')]
effects=ledgers[-1]
assert [len(a) for a in ledgers[-3:]]==[11,13,13]
assert all(a==effects[:len(a)] for a in ledgers)
assert [a['request']['kind'] for a in effects[-3:]]==['moment_delete','moment_delete','u_revise']
op=[a['result']['op_id'] for a in effects]
assert len(set(op))==13
stale,=[e['value']['op_id'] for e in events if e['tag']=='stale_refusal_readback' and e['value']['state']=='not_applied']
assert stale not in op
counts={}
identity=None
for name in ['before-ui','after-AE1','after-AE2','before-stale-delete','after-stale-delete','after-first-source-delete','failure-profile']:
    items=json.loads(ui[name+'-FILES.json'])
    for file,meta in items.items():
        data=ui[name+'/'+file]
        assert sha(data)==meta['sha256'] and len(data)==meta['bytes']
        if file!='v15-a-synthetic.db':assert data==ui['before-ui/'+file]
    ids={n:tuple(o[k] for k in ['dev','inode','uid','mode','nlink']) for n,o in items.items()}
    identity=identity or ids
    assert ids==identity and len(ids)==3
    data=ui[name+'/v15-a-synthetic.db']
    con=sqlite3.connect(':memory:')
    con.deserialize(data)
    con.execute('pragma trusted_schema=off')
    con.execute('pragma query_only=on')
    assert con.execute('pragma quick_check').fetchall()==[('ok',)] and not con.execute('pragma foreign_key_check').fetchall()
    tables={t:Counter(con.execute('select * from "' + t.replace('"','""') + '"')) for t, in con.execute("select name from sqlite_master where type='table'")}
    if name=='before-ui':
        assert data==raw(55)
        protected=tables
    assert tables.keys()==protected.keys() and all(not rows-tables[t] for t,rows in protected.items())
    new={t:list((rows-protected[t]).elements()) for t,rows in tables.items()}
    receipts={row[0]:row for row in new['a_operation_receipts']}
    versions=sorted(new['a_understanding_revisions'],key=lambda a:a[2])
    assert all(r[4]=='user' for r in versions)
    refs=new['a_understanding_revision_sources']
    counts[name]={'db':sha(data),'new_receipts':len(receipts),'new_versions':len(versions),'source_rows':len(refs)}
    if name=='after-AE1':
        assert len(versions)==2 and versions[1][3]==versions[0][0] and set(receipts)==set(op[:3])
        assert all(r[1] is None for r in new['a_understanding_revision_content'])
        assert len(refs)==2 and all(r[-2:]==(effects[0]['result']['result_id'],effects[0]['result']['revision']) for r in refs)
    if name=='after-AE2':
        link,=new['a_understanding_followup_links']
        assert len(versions)==3 and link[1]==effects[4]['result']['result_id'] and link[3]==versions[1][0]
        assert len(refs)==4 and set(receipts)==set(op[:6])
    if name=='after-stale-delete':
        assert receipts[stale][2]=='not_applied' and all(r[-1]==effects[0]['result']['revision'] for r in refs if r[1]==1)
    if name=='after-first-source-delete':
        assert all(r[3]==('removed' if r[1]==1 else 'bound') for r in refs)
    con.close()
assert len(versions)==5 and all(r[3:] == ('removed',None,None) for r in refs) and len(refs)==8
assert set(receipts)==(set(op)-{op[0],op[7]})|{stale}
assert all(row[2]==('not_applied' if k==stale else 'committed') for k,row in receipts.items())
assert {row[0] for row in new['experience_entries']}=={effects[i]['result']['result_id'] for i in (3,6,7)}
assert (versions[-1][0],None,effects[-1]['request']['body']) in new['a_understanding_revision_content']
assert len(new['a_understanding_heads'])==1 and new['a_understanding_heads'][0][1]==versions[-1][0]
assert not new['a_understanding_followup_links']
assert not any(e['request']['kind']=='u_delete' for e in effects)
print(json.dumps(dict(zip_sha256=sha(z.read_bytes()),manifest_entries=272,tar_files=len(ui),adb_instrumentation_exit=0,runner_status='FAIL',completed=cases,unfinished='A-E4-A-E5',handshakes=4,recreations=3,protected_table_count=len(protected),all_prior_rows_retained=True,identities=identity,snapshots=counts,observed_ledger_tail=[11,13,13],distinct_commits=13,closed=[op[0],op[7]],not_applied=stale,total_receipts=15,all_removed_revision=versions[-1][0],understanding_deletion='not reached'),indent=2))
