"""Inert read-only collector tests. No adb executable or device is used."""
import pathlib,subprocess,os,json,sys
pwsh,output=map(pathlib.Path,sys.argv[1:]);output.mkdir(exist_ok=False)
script=pathlib.Path(__file__).resolve().parent/'windows/Collect-Postmortem.ps1'
mock=output/'inert-readonly-adb'
mock.write_text(r'''#!/usr/bin/env python3
import sys,os,json,pathlib
args=sys.argv[1:]
with open(os.environ['POSTMORTEM_CALLS'],'a') as f:f.write(json.dumps(args)+'\n')
a=args[2:] if args[:1]==['-s'] else args
case=os.environ['POSTMORTEM_CASE']
main='com.lifeos.review.v15.a';proof=main+'.b1b2';runner=proof+'.runner'
hashes={'main':'14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca','proof':'0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875','runner':'3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a'}
if a==['devices','-l']:print('List of devices attached\n'+os.environ['LIFEOS_CONTROLLER_TEST_SERIAL']+' device product:synthetic model:synthetic')
elif a==['shell','am','get-current-user']:print('0')
elif a[:2]==['shell','getprop']:print({'ro.build.version.sdk':'35','ro.product.cpu.abi':'arm64-v8a'}[a[2]])
elif a[:3]==['shell','pm','path']:print('package:/data/app/'+{main:'main',proof:'proof',runner:'runner'}[a[-1]]+'/base.apk')
elif a[:2]==['shell','sha256sum']:
 k=a[2].split('/')[3];print(('0'*64 if case=='bad_source' and k=='proof' else hashes[k])+'  '+a[2])
elif a[:3]==['shell','dumpsys','activity'] and a[3]=='exit-info' and a[4] in [main,proof]:print('inert exit-info, not a device result')
elif a[:2]==['shell','date']:print('2026-12-16T00:00:00Z')
elif a==['logcat','--help']:print('--uid --pid',file=sys.stderr)
elif a[:1]==['logcat']:
 assert '--uid=10246' in a and '--pid=31329' in a or '--uid=10332' in a and '--pid=30814' in a
 assert '-d' in a and '-c' not in a;print('inert scoped history, not an Android log')
elif a==['shell','pidof',main]:
 if case=='live_main':print('99999')
 else:sys.exit(1)
elif a[:3]==['shell','run-as',proof] and a[3:]==['id','-u']:print('10332')
elif a[:3]==['shell','run-as',main]:
 c=a[3:]
 if c==['id','-u']:print('10246')
 elif c==['pwd']:print('/data/user/0/'+main)
 elif c==['ls','-A','v15-a']:print('.v15-a.lock\nv15-a-synthetic.db\nv15-a-fresh.receipt.json'+('\nunknown-journal' if case=='sidecar' else ''))
 elif c[:1]==['sha256sum']:
  print('e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  v15-a/.v15-a.lock\nc89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f  v15-a/v15-a-synthetic.db\n1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1  v15-a/v15-a-fresh.receipt.json')
 elif c[:1]==['stat']:print('65082,767033,10246,10246,700,9,3452,directory,.\n65082,896869,10246,10246,700,2,3452,directory,v15-a\n65082,872191,10246,10246,600,1,0,regular empty file,v15-a/.v15-a.lock\n65082,897004,10246,10246,600,1,430080,regular file,v15-a/v15-a-synthetic.db\n65082,509347,10246,10246,600,1,522,regular file,v15-a/v15-a-fresh.receipt.json')
 else:raise RuntimeError(('unexpected readonly command',a))
elif a[:4]==['exec-out','run-as',main,'cat']:
 f={'v15-a/.v15-a.lock':'current-saved-export-lock.stdout','v15-a/v15-a-synthetic.db':'current-saved-export-db.stdout','v15-a/v15-a-fresh.receipt.json':'current-saved-export-receipt-json.stdout'}[a[4]]
 sys.stdout.buffer.write((pathlib.Path(os.environ['LIFEOS_CONTROLLER_TEST_FIXTURE'])/f).read_bytes())
else:raise RuntimeError(('forbidden/unexpected command',a))
''');mock.chmod(0o700)
results=[]
for case in ['quiescent','live_main','sidecar','bad_source']:
 d=output/case;d.mkdir();calls=d/'calls.jsonl'
 args=[str(pwsh),'-NoProfile','-NonInteractive','-File',str(script),'-AdbPath',str(mock),'-EvidenceParent',str(d)]
 (d/'command.json').write_text(json.dumps({'argv':args,'scope':'inert process only'},indent=2)+'\n')
 r=subprocess.run(args,env={**os.environ,'POSTMORTEM_CASE':case,'POSTMORTEM_CALLS':str(calls)},capture_output=True)
 (d/'stdout').write_bytes(r.stdout);(d/'stderr').write_bytes(r.stderr)
 commands=[json.loads(x) for x in calls.read_text().splitlines()]
 forbidden=[x for x in commands if any(k in x for k in ['install','uninstall','force-stop','instrument','start','clear'])]
 exports=[x for x in commands if 'exec-out' in x]
 summaries=list(d.glob('life-os-*/SUMMARY.json'));stops=list(d.glob('life-os-*/STOP.json'))
 error=json.loads(stops[0].read_text(encoding='utf-8-sig')).get('error','') if stops else ''
 expected={'live_main':'Main process already running','sidecar':'Unknown sidecar/material','bad_source':'Proof APK changed.'}.get(case)
 ok=not forbidden and ((case=='quiescent' and r.returncode==0 and len(summaries)==1 and len(exports)==3) or (case!='quiescent' and r.returncode==1 and len(stops)==1 and len(exports)==0 and expected in error))
 results.append({'case':case,'actual_exit':r.returncode,'mock_exports':len(exports),'passed':ok,'actual_device_commands':0,'forbidden_calls':forbidden,'error':error,'expected_error':expected});print(case,ok,'exit',r.returncode)
(output/'RESULTS.json').write_text(json.dumps({'scope':'Linux PowerShell inert collector cases; not Android/canonical PASS','cases':results},indent=2)+'\n')
raise SystemExit(0 if all(x['passed'] for x in results) else 1)
