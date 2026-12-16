"""Linux PowerShell controller rejection tests using an inert executable.
Never opens adb or contacts a device. Requires explicit private serial and
accepted exported fixture directory from the operator's evidence custody.
These are controller tests, not Android/Windows canonical results.
"""
import pathlib,os,subprocess,json,sys
root=pathlib.Path(__file__).resolve().parent
pwsh,apks,out=map(pathlib.Path,sys.argv[1:4]);out.mkdir(exist_ok=False)
mock=out/'inert-adb'
mock.write_text('''#!/usr/bin/env python3
import sys,os,json,pathlib
args=sys.argv[1:]
with open(os.environ['B1B2_MOCK_COMMANDS'],'a') as f:f.write(json.dumps(args)+'\\n')
a=args[2:] if args[:1]==['-s'] else args
case=os.environ['B1B2_MOCK_CASE'];serial=os.environ['LIFEOS_CONTROLLER_TEST_SERIAL']
if a==['devices','-l']:
 print('List of devices attached')
 print((('wrong-target' if case=='wrong_serial' else serial)+'\\t'+('unauthorized' if case=='unauthorized' else 'device product:JP_AI2302 model:ASUS_AI2302')));sys.exit(0)
if a[:2]==['shell','getprop']:print({'ro.product.model':'ASUS_AI2302','ro.build.version.sdk':'35','ro.product.cpu.abi':'arm64-v8a'}[a[2]])
elif a==['shell','am','get-current-user']:print('0')
elif a==['shell','pm','list','users']:print('Users: user 0')
elif a[:3]==['shell','pm','path']:print('package:/data/app/mock/base.apk')
elif a[:2]==['shell','sha256sum']:print(('0'*64 if case=='apk_drift' else '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca')+'  '+a[2])
elif a[:3]==['shell','dumpsys','package']:print('versionName=0.3.9 versionCode=10')
elif a[:2]==['shell','pidof']:sys.exit(1)
elif a[:4]==['shell','pm','list','packages']:
 print('' if case=='test_install_failure' else 'package:com.lifeos.review.v15.a.b1b2')
elif a[:1]==['install']:
 print('inert install failure, no device contacted',file=sys.stderr);sys.exit(23)
elif a[:3]==['shell','run-as','com.lifeos.review.v15.a']:
 cmd=a[3:]
 if cmd==['id','-u']:print('999' if case=='uid_drift' else '10246')
 elif cmd==['pwd']:print('/data/user/0/com.lifeos.review.v15.a')
 elif cmd==['ls','-A','.']:print('app_webview\\ncache\\ncode_cache\\nfiles\\nv15-a')
 elif cmd==['ls','-A','v15-a']:
  print('.v15-a.lock\\nv15-a-fresh.receipt.json\\nv15-a-synthetic.db'+('\\nv15-a-synthetic.db-journal' if case=='unknown_sidecar' else ''))
 elif cmd[:1]==['sha256sum']:
  print('e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  v15-a/.v15-a.lock')
  print('1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1  v15-a/v15-a-fresh.receipt.json')
  print(('0'*64 if case=='db_drift' else 'c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f')+'  v15-a/v15-a-synthetic.db')
 elif cmd[:1]==['stat']:
  print('65082,767033,10246,10246,700,9,3452,directory,.\\n65082,896869,10246,10246,700,2,3452,directory,v15-a\\n65082,872191,10246,10246,600,1,0,regular empty file,v15-a/.v15-a.lock\\n65082,509347,10246,10246,600,1,522,regular file,v15-a/v15-a-fresh.receipt.json\\n65082,897004,10246,10246,600,1,430080,regular file,v15-a/v15-a-synthetic.db')
 elif cmd==['tar','--help']:print('inert tar help')
 else:print('unexpected mock query',a,file=sys.stderr);sys.exit(97)
elif a[:4]==['exec-out','run-as','com.lifeos.review.v15.a','cat']:
 name={'v15-a/.v15-a.lock':'current-saved-export-lock.stdout','v15-a/v15-a-synthetic.db':'current-saved-export-db.stdout','v15-a/v15-a-fresh.receipt.json':'current-saved-export-receipt-json.stdout'}[a[4]]
 sys.stdout.buffer.write((pathlib.Path(os.environ['LIFEOS_CONTROLLER_TEST_FIXTURE'])/name).read_bytes())
else:print('unexpected mock command',a,file=sys.stderr);sys.exit(97)
''');mock.chmod(0o700)
results=[]
for case,expected in [('no_draft_confirmation','NoUnfinishedDraft'),('wrong_serial','Not the previously authorized'),('unauthorized','exactly one authorized'),('apk_drift','Main APK differs'),('uid_drift','Main UID differs'),('db_drift','Existing accepted data drifted'),('unknown_sidecar','Unexpected A sidecar'),('test_package_conflict','Test package already exists'),('test_install_failure','failed/unknown')]:
 d=out/case;d.mkdir();commands=d/'mock.commands.jsonl'
 env={**os.environ,'B1B2_MOCK_COMMANDS':str(commands),'B1B2_MOCK_CASE':case}
 args=[str(pwsh),'-NoProfile','-NonInteractive','-File',str(root/'windows/Run-B1B2.ps1'),'-AdbPath',str(mock),'-ApkDirectory',str(apks),'-EvidenceParent',str(d)]
 if case!='no_draft_confirmation':args+=['-NoUnfinishedDraft']
 (d/'command.json').write_text(json.dumps({'argv':args,'scope':'inert executable, not adb'},indent=2)+'\n')
 r=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=env)
 (d/'stdout').write_bytes(r.stdout);(d/'stderr').write_bytes(r.stderr)
 stops=list(d.glob('life-os-*/STOP.json'));text=r.stderr.decode(errors='replace')+'\n'+r.stdout.decode(errors='replace')+''.join(p.read_text() for p in stops)
 calls=[json.loads(x) for x in commands.read_text().splitlines()] if commands.exists() else []
 mutation=[a for a in calls if 'install' in a or 'instrument' in a or 'force-stop' in a or 'start' in a or 'clear' in a or 'uninstall' in a]
 expected_installs=1 if case=='test_install_failure' else 0
 installs=[a for a in mutation if 'install' in a]
 forbidden=[a for a in mutation if 'install' not in a]
 ok=expected in text and len(installs)==expected_installs and not forbidden and not list(d.glob('life-os-*/SUMMARY.json'))
 results.append({'case':case,'actual_exit':r.returncode,'expected_refusal':expected,'observed':ok,'mock_adb_commands':len(calls),'device_commands':0,'mock_mutation_commands':mutation,'expected_mock_install_commands':expected_installs})
 print(case,ok,'exit',r.returncode)
(out/'RESULTS.json').write_text(json.dumps({'scope':'inert Linux PowerShell controller negatives only, no device or Windows verification','cases':results},indent=2)+'\n')
raise SystemExit(0 if all(r['observed'] for r in results) else 1)
