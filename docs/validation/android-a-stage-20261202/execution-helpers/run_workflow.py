from pathlib import Path
import subprocess,json,os,hashlib,datetime,shutil,re
ROOT=Path('/workspace/r3-governance-source');OUT=Path('/workspace/a-android-stage-20261202');W=ROOT/'.ai/workflow';PREP=OUT/'prepared';env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}
assert not (OUT/'workflow-steps').exists(), 'Do not blindly rerun workflow'
STEPS=OUT/'workflow-steps';STEPS.mkdir()
old=json.loads((OUT/'PREEXISTING_HASHES.json').read_bytes());prefix=(W/'EVENTS.jsonl').read_bytes();idx=hashlib.sha256((ROOT/'.git/index').read_bytes()).hexdigest()
MUTABLE={'.ai/workflow/'+n for n in ['CURRENT_MISSION.md','PRODUCT_REVIEW.md','ENGINEERING_PLAN.md','ENGINEERING_REPORT.md','DECISION_REQUIRED.md','WORKFLOW_STATE.json','EVENTS.jsonl']}
def state():return json.loads((W/'WORKFLOW_STATE.json').read_bytes())
def snapshot(dest):
 dest.mkdir()
 for p in W.iterdir():
  if p.is_file():shutil.copyfile(p,dest/p.name)
 (dest/'HASHES.json').write_text(json.dumps({p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in dest.iterdir() if p.is_file()},indent=2)+'\n')
def safe():
 assert hashlib.sha256((ROOT/'.git/index').read_bytes()).hexdigest()==idx,'index drift'
 bad=[p for p,h in old.items() if p not in MUTABLE and (not (ROOT/p).is_file() or hashlib.sha256((ROOT/p).read_bytes()).hexdigest()!=h)]
 assert not bad,bad
 assert (W/'EVENTS.jsonl').read_bytes().startswith(prefix),'old event prefix modified'
def run(label,args,seq,write=None,expected_phase=None):
 safe();s=state();assert s['state_revision']==seq,(label,s['state_revision'])
 d=STEPS/f'{seq:02d}-{label}';d.mkdir();snapshot(d/'before')
 if write:
  name,content=write;(W/name).write_text(content)
 argv=['node','scripts/ai-workflow.mjs',*args]
 (d/'COMMAND_STARTED.json').write_text(json.dumps({'argv':argv,'cwd':str(ROOT),'env_override':{'GIT_OPTIONAL_LOCKS':'0'},'started_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'before_sequence':seq},ensure_ascii=False,indent=2)+'\n')
 with (d/'stdout.log').open('wb') as so,(d/'stderr.log').open('wb') as se:
  r=subprocess.run(argv,cwd=ROOT,env=env,stdout=so,stderr=se)
 snapshot(d/'after');a=state()
 result={'exit_code':r.returncode,'after_sequence':a['state_revision'],'after_phase':a['status'],'finished_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'raw_logs':{n:hashlib.sha256((d/n).read_bytes()).hexdigest() for n in ['stdout.log','stderr.log']}}
 (d/'RESULT.json').write_text(json.dumps(result,indent=2)+'\n');print(label,json.dumps(result),flush=True)
 assert r.returncode==0, f'{label} failed: preserve all evidence, do not rerun'
 assert a['state_revision']==seq+1
 if expected_phase:assert a['status']==expected_phase
 safe()
def rec(key,status,seq,name,content=None):
 if content is None:content=(PREP/name).read_text()
 run('record-'+key+'-'+status,['record-artifact','--artifact',key,'--status',status,'--expected-sequence',str(seq)],seq,(name,content))
def approved(text,kind):
 text=text.replace('Status: pending','Status: approved',1)
 if kind=='product':
  text=re.sub(r'(## Review Status\n\n).*?(?=\n## |\Z)',r'\g<1>approved。核准依據：本session Founder明確核定Android r1及兩段reviewer修正，並授權正式登記／實作；不是對尚未存在的Android程式或裝置成果的獨立審閱。\n',text,flags=re.S)
 else:
  text+='\n## Current Plan Approval\n\napproved：Founder已明確核定本修正版工程計畫及執行範圍；P0必須先通過，平台not_run與停止條件保留。新PRODUCT_REVIEW現已正式approved；不沿用舊host核准。\n'
 return text
safe()
assert (state()['status'],state()['state_revision'])==('validation',9)
rec('decision_required','open',9,'DECISION_REQUIRED.md')
run('enter-scope-decision',['transition','--to','human_decision_required','--resume-phase','product_review','--decision-ids','A-ANDROID-SCOPE-20261202','--reason','Founder authorized same-mission Android scope amendment; retain accepted Linux milestone and completion gates','--expected-sequence','10'],10,expected_phase='human_decision_required')
rec('product_review','pending',11,'PRODUCT_REVIEW.md')
rec('engineering_plan','pending',12,'ENGINEERING_PLAN.md')
rec('engineering_report','pending',13,'ENGINEERING_REPORT.md')
rec('current_mission','ready',14,'CURRENT_MISSION.md')
response='我核定「Android A 階段草案 r1」，並納入 reviewer 本次提供的兩段 terminal 結案修正文句；以下流程登記、實作／環境、候選發布及條件式裝置操作授權，均以此修正版為準。P0 在既有信任模型內通過後，可依計畫續作；停止條件成立時僅停止受影響路徑，不自行擴張權限。'
assert response in (OUT/'AUTHORIZATION.md').read_text()
run('resolve-scope-decision',['resolve-decision','--decision-reference','/workspace/a-android-stage-20261202/AUTHORIZATION.md','--founder-response',response,'--selected-option','A: same mission Android stage','--authorized-scope','Android A r1 with both verbatim terminal corrections; P0-P6 subject to stop conditions; workflow registration, implementation/environment, candidate Git publication; device and APK upload only when concrete access/destination exists; no theory/completed/archive/ADR/merge/release','--expected-sequence','15'],15,expected_phase='human_decision_required')
run('resume-product-review',['transition','--to','product_review','--decision-reference','/workspace/a-android-stage-20261202/AUTHORIZATION.md','--reason','Resume at recorded product_review for genuinely new scope; old Linux approvals retained as history','--expected-sequence','16'],16,expected_phase='product_review')
rec('product_review','approved',17,'PRODUCT_REVIEW.md',approved((PREP/'PRODUCT_REVIEW.md').read_text(),'product'))
run('enter-engineering-planning',['transition','--to','engineering_planning','--expected-sequence','18'],18,expected_phase='engineering_planning')
rec('engineering_plan','pending',19,'ENGINEERING_PLAN.md')
rec('engineering_plan','approved',20,'ENGINEERING_PLAN.md',approved((PREP/'ENGINEERING_PLAN.md').read_text(),'plan'))
run('enter-implementation',['transition','--to','implementation','--expected-sequence','21'],21,expected_phase='implementation')
report=(PREP/'ENGINEERING_REPORT.md').read_text().replace('Status: pending','Status: in_progress',1).replace('pending；Android尚未交付','in_progress；已開始P0，Android尚未交付')
rec('engineering_report','in_progress',22,'ENGINEERING_REPORT.md',report)
safe();(OUT/'WORKFLOW_RESULT.json').write_text(json.dumps({'phase':state()['status'],'sequence':state()['state_revision'],'old_prefix_preserved':True,'original_index_sha256':idx,'old_linux_originals_preserved':all(hashlib.sha256((OUT/'linux-milestone-originals'/n).read_bytes()).hexdigest()==h for n,h in json.loads((OUT/'LINUX_ORIGINAL_HASHES.json').read_bytes()).items()),'non_workflow_preexisting_files_unchanged':True,'device_operations':False,'tests_run':False,'git_writes':False},indent=2)+'\n')
