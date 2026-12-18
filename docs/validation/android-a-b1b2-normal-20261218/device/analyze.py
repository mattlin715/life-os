"""Validate archived device observations only. No device, replay or exit-code substitution."""
from pathlib import Path
from collections import Counter
import sys,hashlib,json,sqlite3,io,tarfile,zipfile
assert __debug__
digest=lambda data:hashlib.sha256(data).hexdigest()
z=Path(sys.argv[1])
assert digest(z.read_bytes())=='44a10be40af7a05ee9ca2ff1d097045965c3113ec23b1e50a49ebf1cb88d7057'
with zipfile.ZipFile(z) as archive:
    files={n.split('\\')[-1]:archive.read(n) for n in archive.namelist()}
    manifest=json.loads(files['FILE_HASHES.json'])
    assert len(files)==len(archive.namelist())==244
    assert set(files)-{'FILE_HASHES.json'}=={e['path'] for e in manifest}
    for e in manifest:
        v=files[e['path']]
        assert e['sha256']==digest(v) and e['bytes']==len(v)
def out(i):
    return next(v for n,v in files.items() if n.startswith(f'{i:03}-') and n.endswith('.stdout'))
assert [out(i).strip() for i in (2,3,4,5,13,43)]==[b'ASUS_AI2302',b'35',b'arm64-v8a',b'0',b'10246',b'10246']
assert out(56).startswith(b'5ea69528e5d4242c3063bf00d68f0da134cf814efdcd816f630f5be43057d0d6')
assert out(54).startswith(b'91c795f3b936a2992cdfb4e76affff4d492d55f60a4d9ecff66ebc618cc1e9d5')
assert all(out(i)==out(i+5) for i in [18,19,28,29,46,47])
assert out(22)==out(32)==out(50)
assert digest(out(50))=='3af3438644aa048ebdc09d56e45852c989411a8a71cada1f0887f83c72f81f74'
res=json.loads(files['057-candidate-ui-instrumentation-once.result.json'])
assert res['exit']==255 and not res['timed_out'] and not res['wrapper_error']
assert not out(57) and not files['057-candidate-ui-instrumentation-once.stderr']
assert b'pid=32609 realUid=10246' in out(59) and b'reason=4 (APP CRASH(EXCEPTION))' in out(59)
assert all(token in out(60) for token in (b'32609 32626 E UiAutomation: android.os.DeadObjectException',b'Instrumentation.finish(',b'UiAutomation.disconnect(',b'ProductionProbe.onStart(ProductionProbe.java:316)'))
with tarfile.open(fileobj=io.BytesIO(out(58))) as t:
    ui={m.name.split('/',3)[3]:t.extractfile(m).read() for m in t if m.isfile()}
assert len(ui)==94
suite=json.loads(ui['UI_SUITE.json'])
assert suite['status']=='PASS' and [(c['case'],c['status']) for c in suite['cases']]==[('A-E4-A-E5','PASS')]
ev=[json.loads(v) for v in ui['CHECKPOINTS.jsonl'].splitlines()]
assert ev==json.loads(ui['LIFECYCLE.json']) and {e['pid'] for e in ev}=={32609}
def values(tag):return [e['value'] for e in ev if e['tag']==tag]
assert [e['tag'] for e in ev[-3:]]==['screenshot_unavailable','case_pass','same-process-end']
assert values('screenshot_unavailable')==['05-after-deletion'] and '05-after-deletion.png' not in ui
assert len(set(values('onCreate')))==2 and 'changingConfigurations=true' in values('onDestroy')[0]
assert values('activity_recreated')==values('onCreate')[1:]
start,finish=values('read_only_handshake')
assert start['armed'] and not finish['armed']
for event in (start,finish):
    assert event['protected_count']==15 and event['ready']['schema_version']==15001 and event['ready']['synthetic_only']
    assert {x['command'] for x in event['trace'] if x['phase']=='native_reply'}=={'v15_a_storage_status','v15_a_operation_list'}
labels=ui['00b-receipt-labels.dom.html'].decode()
assert labels.count('<h2>已保存，之後已有新版</h2>')==4 and '<h2></h2>' not in labels
for tag,s in [('04-preview','將移除 2 筆出處指標與 0 個導覽關聯'),('04b-repreview','將移除 3 筆出處指標與 0 個導覽關聯'),('04c-last-source','將移除 2 筆出處指標與 1 個導覽關聯'),('04d-understanding-preview','將刪除 4 個理解版本，並移除 7 筆出處與 0 個導覽關聯')]:
    assert s in ui[tag+'.dom.html'].decode()
calls=json.loads(ui['04d-understanding-preview.events.json'])
assert [v['error'] for v in calls if v['phase']=='native_error']==['a_stale_preview']
assert sum(v['command']=='v15_a_abandon_edit' and v['phase']=='native_reply' for v in calls)==1
ledgers=[json.loads(ui[n])['effects'] for n in sorted(ui) if n.startswith('ledger-')]
effects=ledgers[-1]
assert all(a==effects[:len(a)] for a in ledgers)
req=[e['request'] for e in effects]
saved=[e['result'] for e in effects]
ops=[e['op_id'] for e in saved]
assert ops==suite['new_ops'] and len(set(ops))==11
assert values('checked_single_effect')==[effects[i] for i in [5,7,8,9,10]]
assert [(v['java'],v['renderer']) for v in values('before_single_effect')]==[(i,i) for i in (5,7,8,9,10)]
refusal,=values('stale_refusal_readback')
assert refusal['state']=='not_applied' and refusal['op_id'] not in ops
mid,uid,later,single=suite['new_ids']
assert [saved[i]['result_id'] for i in [0,1,2,4]]==[mid,uid,later,single]
assert [req[i]['id'] for i in [7,8,10]]==[mid,later,uid]
mark='b1b2-b1b2-ui-20261218T131348-749ea616-'
assert all(v.get('body',v.get('content',mark)).startswith(mark) for v in req)
assert mark not in ui['05-after-deletion.dom.html'].decode() and '我的理解' in ui['05-after-deletion.dom.html'].decode()
ids=None
summaries={}
for tag,n,ver,refs,removed,moments in [
    ('before-ui',0,0,0,0,0),('new-deletion-fixture',5,2,3,0,3),
    ('before-stale-delete',6,2,3,0,3),('after-stale-delete',7,3,5,0,3),
    ('after-first-source-delete',8,3,5,3,2),('after-last-source-delete',9,3,5,5,1),
    ('after-all-removed-edit',10,4,7,7,1),('before-final-recreation',11,0,0,0,1),
    ('after-ui',11,0,0,0,1)]:
    rows=json.loads(ui[tag+'-FILES.json'])
    assert set(rows)=={'.v15-a.lock','v15-a-synthetic.db','v15-a-fresh.receipt.json'}
    for file,rec in rows.items():
        data=ui[tag+'/'+file]
        assert digest(data)==rec['sha256'] and len(data)==rec['bytes']
        if file!='v15-a-synthetic.db':assert data==ui['before-ui/'+file]
    native={f:[v[k] for k in ['dev','inode','uid','mode','nlink']] for f,v in rows.items()}
    ids=ids or native
    assert native==ids
    blob=ui[tag+'/v15-a-synthetic.db']
    con=sqlite3.connect(':memory:')
    con.deserialize(blob)
    con.execute('pragma trusted_schema=off')
    con.execute('pragma query_only=on')
    assert con.execute('pragma quick_check').fetchall()==[('ok',)] and not con.execute('pragma foreign_key_check').fetchall()
    tables={t:Counter(con.execute('select * from "'+t.replace('"','""')+'"')) for t, in con.execute("select name from sqlite_master where type='table'")}
    con.close()
    if not n:
        assert blob==out(50)
        protected=tables
        assert len(tables)==29 and len(protected['a_operation_receipts'])==15
    assert tables.keys()==protected.keys() and all(not old-tables[t] for t,old in protected.items())
    delta={t:list((cur-protected[t]).elements()) for t,cur in tables.items()}
    receipts={v[0]:v for v in delta['a_operation_receipts']}
    assert set(receipts)==set(ops[:n])|({refusal['op_id']} if n>=7 else set())
    assert all(receipts[o][1:3]==(req[i]['kind'],'committed') for i,o in enumerate(ops[:n]))
    if n>=7:assert receipts[refusal['op_id']][2]=='not_applied'
    live={v[0]:v[1] for v in delta['experience_entries']}
    assert len(live)==moments
    if n:assert live[single]==mark+'standalone'
    if 6<=n<8:assert live[mid]==mark+'source-corrected'
    if 5<=n<9:assert live[later]==mark+'later'
    revisions=delta['a_understanding_revisions']
    assert len(revisions)==ver and all(row[1]==uid and row[4]=='user' for row in revisions)
    sources=delta['a_understanding_revision_sources']
    assert len(sources)==refs and sum(row[3]=='removed' for row in sources)==removed
    for row in sources:
        i=0 if row[1]==1 else 2
        assert row[4:]==((None,None) if row[3]=='removed' else (saved[i]['result_id'],saved[i]['revision']))
    if n in [8,9,10]:
        assert (saved[6]['revision'],None,req[6]['body']) in delta['a_understanding_revision_content']
    if n==10:
        assert (saved[9]['revision'],None,mark+'understanding-all-removed-edit') in delta['a_understanding_revision_content']
    if n==11:
        assert all(not delta[k] for k in delta if k.startswith('a_understanding'))
        assert all(v[1] not in (mark+'source',mark+'source-corrected',mark+'later') for v in delta['source_revision_content'])
        assert all(receipts[ops[i]][5:]==(None,None,None,1) for i in (0,1,2,3,5,6,9))
        assert all(receipts[ops[i]][5:] == ('deletion_ack',None,None,0) for i in (7,8,10))
        assert receipts[ops[4]][6]==single
    summaries[tag]=dict(db_sha256=digest(blob),new_business_effects=n,receipts=len(tables['a_operation_receipts']),fixture_moments=len(live),fixture_versions=len(revisions),fixture_refs=len(sources),removed=removed)
assert ui['before-final-recreation/v15-a-synthetic.db']==ui['after-ui/v15-a-synthetic.db']
print(json.dumps(dict(zip_sha256=digest(z.read_bytes()),zip_verified=len(manifest),tar_files=len(ui),raw_exit=res,controller='STOP',runner_result_file=suite['status'],android_finish='fatal UiAutomation.disconnect DeadObjectException',last_png='unavailable',case='A-E4-A-E5',handshakes=2,old_tables=29,all_prior_rows_retained=True,old_receipts=15,identities=ids,snapshots=summaries,post_crash_live_state='not observed yet',normal_update='not run'),indent=2))
