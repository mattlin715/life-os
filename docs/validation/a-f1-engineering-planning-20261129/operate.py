from pathlib import Path
import sys,os,json,hashlib,subprocess,shutil,datetime
b=Path(__file__).resolve().parent;root=Path('/workspace/r3-governance-source');wf=root/'.ai/workflow';node='/workspace/a-f1-linux-baseline-20261129/tools/node-v24.18.0-linux-x64/bin/node'
name=sys.argv[1];env={**os.environ,'GIT_OPTIONAL_LOCKS':'0','PYTHONDONTWRITEBYTECODE':'1'}
allowed=['CURRENT_MISSION.md','PRODUCT_REVIEW.md','ENGINEERING_PLAN.md','WORKFLOW_STATE.json','EVENTS.jsonl'];ref=json.loads((b/'before/FILE_HASHES.json').read_text());last=json.loads((b/'LAST_OBSERVED_HASHES.json').read_text())
for n,h in ref.items():
 if n not in {'.ai/workflow/'+x for x in allowed}:assert hashlib.sha256((root/n).read_bytes()).hexdigest()==h,('protected drift',n)
paths=set(subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard'],cwd=root,env=env,text=True).splitlines());assert paths==set(ref),'path drift'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,env=env,text=True).strip()=='0e8e464c2a6057ec557f315571f3e9e0c80f550f'
assert subprocess.check_output(['git','branch','--show-current'],cwd=root,env=env,text=True).strip()=='codex/r3-gov-01-governance-candidate'
assert hashlib.sha256((root/'.git/index').read_bytes()).hexdigest()==(b/'before/index-sha256.txt').read_text().strip()
assert not (root/'.git/index.lock').exists()
assert not any(p.name=='.governance-operation' or p.name.startswith('.governance-preparing-') or '.tmp-' in p.name for p in wf.iterdir())
assert not any(k.startswith('LIFE_OS_') for k in env)
for n,h in last.items():assert hashlib.sha256((wf/n).read_bytes()).hexdigest()==h,('unobserved control/artifact drift',n)
writers=[]
for proc in Path('/proc').iterdir():
 if not proc.name.isdigit():continue
 try:a=(proc/'cmdline').read_bytes().split(b'\0');exe=Path(a[0].decode()).name if a[0] else '';args=[x.decode(errors='replace') for x in a[1:] if x]
 except (PermissionError,FileNotFoundError,ProcessLookupError):continue
 if exe in {'node','nodejs'} and any(x.endswith('/scripts/ai-workflow.mjs') or x=='scripts/ai-workflow.mjs' for x in args):writers.append(int(proc.name))
 if exe=='git' and args and args[0] in {'add','commit','checkout','switch','merge','reset','rebase','cherry-pick'}:writers.append(int(proc.name))
assert not writers,('competing writers',writers)
state=json.loads((wf/'WORKFLOW_STATE.json').read_text());seq=state['state_revision'];phase=state['status'];assert state['sprint_id']=='a-f1-host-feasibility-20261128'
commands={
 'record-mission':(1,'intake',['record-artifact','--artifact','current_mission','--status','ready'],2,'intake'),
 'enter-product-review':(2,'intake',['transition','--to','product_review'],3,'product_review'),
 'record-product-review':(3,'product_review',['record-artifact','--artifact','product_review','--status','approved'],4,'product_review'),
 'enter-engineering-planning':(4,'product_review',['transition','--to','engineering_planning'],5,'engineering_planning')}
write_specs={'write-mission':(1,'intake','CURRENT_MISSION.md'),'write-product-review':(3,'product_review','PRODUCT_REVIEW.md'),'write-plan':(5,'engineering_planning','ENGINEERING_PLAN.md'),'align-mission-metadata':(5,'engineering_planning','CURRENT_MISSION.md')}
folder=b/'steps'/name;folder.mkdir(parents=True,exist_ok=False)
for stage in ['before','after']:(folder/stage).mkdir()
for n in allowed:shutil.copyfile(wf/n,folder/'before'/n)
old_events=(wf/'EVENTS.jsonl').read_bytes();old_state=(wf/'WORKFLOW_STATE.json').read_bytes();code=0
if name in write_specs:
 expected,expected_phase,n=write_specs[name];assert (seq,phase)==(expected,expected_phase)
 if name=='align-mission-metadata':
  content=(wf/n).read_text().replace('- Current owner: orchestrator','- Current owner: senior_product_engineer').replace('- Current phase: intake','- Current phase: engineering_planning')
  content='\n'.join('- Updated at: '+datetime.datetime.now(datetime.timezone.utc).isoformat() if line.startswith('- Updated at:') else line for line in content.splitlines())+'\n';(wf/n).write_text(content)
 else:(wf/n).write_bytes((b/'prepared'/n).read_bytes())
 assert (wf/'EVENTS.jsonl').read_bytes()==old_events and (wf/'WORKFLOW_STATE.json').read_bytes()==old_state,'document write changed state/events'
 (folder/'write.json').write_text(json.dumps({'document':n,'before_sha256':last[n],'after_sha256':hashlib.sha256((wf/n).read_bytes()).hexdigest(),'sequence_unchanged':seq,'kind':'authorized Markdown authoring only'},indent=2)+'\n')
elif name in commands:
 expected,expected_phase,args,next_seq,next_phase=commands[name];assert (seq,phase)==(expected,expected_phase)
 cmd=[node,str(root/'scripts/ai-workflow.mjs'),*args,'--expected-sequence',str(seq),'--root',str(root)]
 result=subprocess.run([sys.executable,str(b/'run_logged.py'),name,'--',*cmd],cwd=root,env=env);code=result.returncode
else:raise SystemExit('unknown bounded action')
for n in allowed:shutil.copyfile(wf/n,folder/'after'/n)
after=json.loads((wf/'WORKFLOW_STATE.json').read_text());events=(wf/'EVENTS.jsonl').read_bytes()
(folder/'result.json').write_text(json.dumps({'action':name,'exit_code':code,'before_sequence':seq,'after_sequence':after['state_revision'],'before_phase':phase,'after_phase':after['status'],'original_event_prefix_preserved':events.startswith((b/'before/EVENTS.jsonl').read_bytes()),'timestamp_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()},indent=2)+'\n')
if code:raise SystemExit(code)
if name in commands:
 assert after['state_revision']==next_seq and after['status']==next_phase
 assert events.startswith(old_events) and len(events.splitlines())==len(old_events.splitlines())+1,'event append mismatch'
assert after['artifacts']['engineering_plan']=='pending';assert after['status']!='implementation'
for n,h in ref.items():
 if n not in {'.ai/workflow/'+x for x in allowed}:assert hashlib.sha256((root/n).read_bytes()).hexdigest()==h,('post-operation protected drift',n)
(b/'LAST_OBSERVED_HASHES.json').write_text(json.dumps({n:hashlib.sha256((wf/n).read_bytes()).hexdigest() for n in allowed},indent=2)+'\n')
print(json.dumps({'action':name,'exit_code':code,'sequence':after['state_revision'],'phase':after['status'],'artifacts':after['artifacts']},ensure_ascii=False))
