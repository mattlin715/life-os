"""Read-only check for sequence 15 after reconstruct.py. Run with Node 24.18.0."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

here = Path(__file__).resolve().parent
ci = here.parents[2]/'windows-cloud/r1'
root = Path(sys.argv[1]).resolve()
snap = json.loads((here/'windows.json').read_bytes())['snapshot']
sha = lambda b: hashlib.sha256(b).hexdigest()
git = lambda *args: subprocess.check_output(['git',*args],cwd=root).decode()
if not __debug__:
    raise RuntimeError('Python assertions must be enabled')
proof = json.loads((here/'windows.json').read_bytes())
assert proof['GITHUB_SHA']=='bd58c627524b31d335f64c6166c695018a1f98a3'
assert proof['GITHUB_RUN_ID']=='50651449530' and proof['GITHUB_RUN_ATTEMPT']=='1'
assert proof['job_id']==156293699926 and proof['exit']==proof['post']==0 and proof['pre_post_equal']
assert snap['sequence']==14 and snap['files']==snap['identities']==1271
assert git('rev-parse','HEAD').strip()==snap['head']=='6fc57e41281085cf963bebb74cb249d7012aee12'
assert git('rev-parse','HEAD^').strip()=='c13bcecc63c9cad0e617d7241debc0bdd82a6e0a'
assert git('rev-parse','--is-shallow-repository').strip()=='false'
assert int(git('rev-list','--count','HEAD'))==snap['commits']==160
ids=sorted(git('rev-list','--objects','--no-object-names','HEAD').splitlines())
assert len(ids)==snap['objects']==3089
assert sha(('\n'.join(ids)+'\n').encode())==snap['history']
assert json.loads((here/'checks.json').read_bytes())['product']==snap['head']
assert git('branch','--show-current').strip()==snap['branch']
assert not git('diff','--cached','--name-only')
raw = (ci/'pins.json').read_bytes()
assert sha(raw)==snap['manifest']
pins = json.loads(raw)
assert sorted(git('ls-files','--cached','--others','--exclude-standard','-z').strip('\0').split('\0'))==sorted(pins)
for name in ['WORKFLOW_STATE.json','EVENTS.jsonl','ENGINEERING_REPORT.md']:
    before = (ci/'formal/14'/name).read_bytes()
    after = (ci/'formal/15'/name).read_bytes()
    rel = '.ai/workflow/'+name
    assert pins[rel]==sha(before)
    if name=='EVENTS.jsonl':
        old=(ci.parent/'formal/10'/name).read_bytes()
        assert before.startswith(old) and len(old.splitlines())==10
        assert len(before.splitlines())==14 and after.startswith(before)
    elif name=='WORKFLOW_STATE.json':
        previous_pass=json.loads((ci.parent/'formal/10'/name).read_bytes())['verification']['repository_verify']
        assert json.loads(before)['verification']['repository_verify']==previous_pass
        assert previous_pass['repository_head']==git('rev-parse','HEAD^').strip()
    elif name=='ENGINEERING_REPORT.md':
        assert after==before
    pins[rel]=sha(after)
identities=set()
for path, digest in pins.items():
    f=root/path
    st=f.stat()
    assert f.resolve()==f and f.is_file() and st.st_nlink==1 and sha(f.read_bytes())==digest, path
    identities.add((st.st_dev,st.st_ino))
assert len(identities)==len(pins)==snap['files']
a=root/'.ai/workflow'
state=json.loads((a/'WORKFLOW_STATE.json').read_bytes())
previous=None
for i,line in enumerate((a/'EVENTS.jsonl').read_bytes().splitlines(),1):
    event=json.loads(line)
    assert event['sequence']==i and event['previous_event_hash']==previous
    previous=event.pop('event_hash')
    assert previous==sha(json.dumps(event,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode())
assert i==state['state_revision']==15 and state['status']=='validation'
assert previous==state['last_event_hash']=='f957b7c715a89cde85d7342fd6d05b7bf97a2cf2ff30b1748a965be1b77feb0c'
assert state['sprint_id']=='v15-android-core-experience' and state['review_cycle']==1
assert state['artifacts']['theory_alignment_review']=='pending'
assert state['artifacts']['engineering_report']=='completed_with_follow_up'
assert state['verification']['manual_ui']['status']=='not_run'
v=state['verification']['repository_verify']
assert v['status']=='passed' and v['exit_code']==0
assert v['repository_head']==state['repository_head']==snap['head']
assert v['working_tree_digest']==state['working_tree_digest']==snap['working_tree_digest']
assert json.loads(subprocess.check_output(['node','--input-type=module','-e',
    "import {repositorySnapshot} from './scripts/ai-workflow.mjs'; console.log(JSON.stringify(repositorySnapshot(process.cwd())))"],
    cwd=root))=={k:snap[k] for k in ('head','branch','working_tree_digest')}
for cmd in ['validate','status']:
    subprocess.run(['node','scripts/ai-workflow.mjs',cmd],cwd=root,check=True)
print('Verified',len(pins),'files and',i,'events')
