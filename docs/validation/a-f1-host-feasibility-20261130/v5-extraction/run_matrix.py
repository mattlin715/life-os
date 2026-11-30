from pathlib import Path
import json,subprocess,re,sys
b=Path(__file__).resolve().parent;specs=json.loads((b/'NATIVE_COMMANDS.json').read_text());results=[]
for spec in specs:
 label=spec['label'];cmd=['python',str(b/'run_logged.py'),label,'--','python',str(Path('/workspace/a-f1-native-baseline-20261129/docker.py')),'exec','--workdir','/source','--user','1000:1000','a-f1-v5-extraction-20261130',*spec['command']]
 r=subprocess.run(cmd);txt=(b/'logs'/(label+'.log')).read_text(errors='replace')
 summaries=[{'result':m[0],'passed':int(m[1]),'failed':int(m[2]),'ignored':int(m[3]),'measured':int(m[4]),'filtered_out':int(m[5])} for m in re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;',txt,re.M)]
 counts=sum(s['passed']+s['failed'] for s in summaries)
 status='passed' if r.returncode==0 and counts>0 else 'invalid_zero_match' if r.returncode==0 else 'failed'
 results.append({**spec,'exit_code':r.returncode,'status':status,'executed_tests':counts,'summaries':summaries,'log':'logs/'+label+'.log'})
 (b/'MATRIX_RESULTS.json').write_text(json.dumps(results,indent=2)+'\n')
 print('MATRIX',label,status,'executed',counts,flush=True)
 if status=='invalid_zero_match':
  print('STOP: zero matched/executed tests cannot pass',flush=True);sys.exit(3)
 # Preserve an existing test failure and continue independent listed suites. Compile failures block the shared path.
 if r.returncode!=0 and not summaries:
  print('STOP: compilation/infrastructure failure; remaining commands not run',flush=True);sys.exit(r.returncode)
sys.exit(0 if all(r['status']=='passed' for r in results) else 1)
