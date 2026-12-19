"""Count actual hits by verifier step. Preserve all Rust targets including zero-match helpers."""
from pathlib import Path
import sys, json, re, hashlib
def counts(folder):
    raw=(folder/'decoded/stdout.log').read_bytes()
    source=re.sub(r'\x1b\[[0-9;]*m','',raw.decode('utf8')).replace('\r','')
    result={'stdout_sha256':hashlib.sha256(raw).hexdigest(),'steps':[],'node':{},'rust':{},'vitest':{},'termination_witnesses':0}
    for row in source.splitlines():
        if row.startswith('{"governance_fault":'):
            r=json.loads(row)
            if 'witness' in r:
                assert r['status']==1 and r['signal'] is None and r['stderr']=='' and json.loads(r['witness'])==[r['pid'],'SIGKILL',r['governance_fault']]
                result['termination_witnesses']+=1
    for section in source.split('\n==> ')[1:]:
        label,body=section.split('\n',1)
        result['steps'].append(label)
        totals=dict((name,int(n)) for name,n in re.findall(r'^ℹ (tests|pass|fail|cancelled|skipped|todo) (\d+)',body,re.M))
        if totals:result['node'][label]=totals
        if label=='Vitest':
            for key,value in re.findall(r'^\s*(Test Files|Tests)\s+(\d+) passed',body,re.M):
                result['vitest'][key]=int(value)
        targets=[dict(zip(['pass','failed','ignored','measured','filtered'],map(int,t))) for t in re.findall(
            r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;',body,re.M)]
        if targets:result['rust'][label]={'pass':sum(t['pass'] for t in targets),'targets':targets}
    result['final_marker']='All deterministic verification checks passed.' in source
    return result
if __name__=='__main__':
    folder=Path(sys.argv[1])
    result=counts(folder)
    with (folder/'counts.json').open('x') as f:json.dump(result,f,ensure_ascii=False,indent=2)
    print(result['steps'],[row['pass'] for row in result['node'].values()],result['vitest'],[row['pass'] for row in result['rust'].values()],result['termination_witnesses'],result['final_marker'])
