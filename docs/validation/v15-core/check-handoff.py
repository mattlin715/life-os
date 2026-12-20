"""Read-only check for sequence 10 after reconstruct.py. Run with Node 24.18.0."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

here = Path(__file__).resolve().parent
ci = here.parents[2]/'windows-cloud'
root = Path(sys.argv[1]).resolve()
snap = json.loads((here/'windows.json').read_bytes())['snapshot']
sha = lambda b: hashlib.sha256(b).hexdigest()
git = lambda *args: subprocess.check_output(['git',*args],cwd=root).decode()
if not __debug__:
    raise RuntimeError('Python assertions must be enabled')
assert git('rev-parse','HEAD').strip()==snap['head']
assert git('branch','--show-current').strip()==snap['branch']
assert not git('diff','--cached','--name-only')
raw = (ci/'pins.json').read_bytes()
assert sha(raw)==snap['manifest']
pins = json.loads(raw)
assert sorted(git('ls-files','--cached','--others','--exclude-standard','-z').strip('\0').split('\0'))==sorted(pins)
for name in ['WORKFLOW_STATE.json','EVENTS.jsonl','ENGINEERING_REPORT.md']:
    before = (ci/'formal/9'/name).read_bytes()
    after = (ci/'formal/10'/name).read_bytes()
    rel = '.ai/workflow/'+name
    assert pins[rel]==sha(before)
    if name=='EVENTS.jsonl':
        assert after.startswith(before)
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
assert i==state['state_revision']==10 and state['status']=='validation'
assert previous==state['last_event_hash']=='18e1b9f26c7327c87ae5e412086ec45ec9faba9542365d8f38e466a0984006de'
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
