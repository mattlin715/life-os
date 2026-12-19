"""Continuation controller tests against an inert executable, never ADB/device.
Usage: python test_resume.py PINNED_PWSH ACTUAL_APK_DIR NEW_OUTPUT_DIR [CASE,...]
Private fixture directory/serial are supplied only through environment variables.
"""
from pathlib import Path
import subprocess, json, os, sys
pwsh,apks,out=map(Path,sys.argv[1:4]);out.mkdir(exist_ok=False)
root=Path(__file__).resolve().parent
mock=out/'inert-resume-adb'
mock.write_text(r'''#!/usr/bin/env python3
import os,sys,json,pathlib,hashlib
args=sys.argv[1:];case=os.environ['RESUME_CASE'];state=pathlib.Path(os.environ['RESUME_STATE']);calls=pathlib.Path(os.environ['RESUME_CALLS'])
s=json.loads(state.read_text()) if state.exists() else {'updated':{},'stopped':False,'native':False}
with calls.open('a') as f:f.write(json.dumps(args)+'\n')
a=args[2:] if args[:1]==['-s'] else args
main='com.lifeos.review.v15.a';proof=main+'.b1b2';runner=proof+'.runner'
old={main:'14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca',proof:'0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875',runner:'3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a'}
if a==['devices','-l']:
 serial=os.environ['LIFEOS_CONTROLLER_TEST_SERIAL'];phone=serial+' device model:ASUS_AI2302';other='emulator-5554 device model:SCG02'
 if case=='actual_unauthorized_plus_other':sys.stdout.buffer.write(pathlib.Path(os.environ['LIFEOS_DEVICES_CAPTURE']).read_bytes())
 elif case=='mixed_ready':print('List of devices attached\n'+phone+'\n'+other)
 elif case=='other_before_target':print('List of devices attached\n'+other+'\n'+phone)
 elif case=='other_unauthorized':print('List of devices attached\n'+phone+'\nother-target unauthorized')
 elif case=='duplicate_target':print('List of devices attached\n'+phone+'\n'+phone)
 elif case=='target_offline':print('List of devices attached\n'+serial+' offline\n'+other)
 elif case=='emulator_only':print('List of devices attached\n'+other)
 else:print('List of devices attached\n'+('wrong' if case=='wrong_serial' else serial)+' '+('unauthorized' if case=='unauthorized' else 'device model:ASUS_AI2302'))
elif a[:2]==['shell','getprop']:print({'ro.product.model':'ASUS_AI2302','ro.build.version.sdk':'35','ro.product.cpu.abi':'arm64-v8a'}[a[2]])
elif a==['shell','am','get-current-user']:print('0')
elif a==['shell','pm','list','users']:print('user0')
elif a[:3]==['shell','pm','path']:print('package:/data/app/'+a[-1]+'/base.apk')
elif a[:2]==['shell','sha256sum']:
 pkg=a[2].split('/')[3];print(('0'*64 if case=='source_drift' and pkg==proof else s['updated'].get(pkg,old[pkg]))+'  '+a[2])
elif a[:3]==['shell','dumpsys','package']:print('inert package details')
elif a[:3]==['shell','dumpsys','activity']:assert a[3:]==['exit-info',main];print('inert app exit-info')
elif a[:1]==['logcat']:assert '--uid=10246' in a and '-d' in a and '-c' not in a;print('inert logs only')
elif a[:1]==['install']:
 assert '-r' in a and '--user' in a and '-d' not in a
 if case=='install_failure':print('inert install failure',file=sys.stderr);sys.exit(23)
 p=pathlib.Path(a[-1]);pkg=main if p.name.startswith('LifeOS-Android-A-') else (proof if p.name.startswith('LifeOS-A-PlatformProof-') else runner);s['updated'][pkg]=hashlib.sha256(p.read_bytes()).hexdigest();state.write_text(json.dumps(s));print('Success')
elif a[:3]==['shell','am','force-stop']:
 assert a[3:]==['--user','0',main];s['stopped']=True;state.write_text(json.dumps(s))
elif a[:3]==['shell','am','instrument']:
 assert a[-1] in [runner+'/com.lifeos.review.v15.a.b1b2.runner.PlatformProbe',runner+'/com.lifeos.review.v15.a.b1b2.runner.ProductionProbe']
 if a[-1].endswith('PlatformProbe'):
  assert a[a.index('scope')+1]=='remaining';s['native']=True;state.write_text(json.dumps(s));print('INSTRUMENTATION_RESULT: cases='+('0' if case=='zero_hit' else '4')+'\nINSTRUMENTATION_RESULT: passed=4\nINSTRUMENTATION_RESULT: not_passed=0\nINSTRUMENTATION_CODE: -1')
 else:print('INSTRUMENTATION_RESULT: status='+('FAIL' if case=='ui_failure' else 'PASS')+'\nINSTRUMENTATION_CODE: -1')
elif a[:2]==['shell','pidof']:
 if len(a)>3:sys.exit(1)
 if case in ['live','birth_drift'] and not s['stopped']:print('4321')
 else:sys.exit(1)
elif a[:3]==['shell','run-as',proof] and a[3:]==['id','-u']:print('10332')
elif a[:3]==['shell','run-as',main]:
 c=a[3:]
 if c==['id','-u']:print('10246')
 elif c==['pwd']:print('/data/user/0/'+main)
 elif c==['ls','-A','.']:print('files\nv15-a')
 elif c==['ls','-A','v15-a']:print('.v15-a.lock\nv15-a-fresh.receipt.json\nv15-a-synthetic.db'+('\nunknown-journal' if case=='sidecar' else ''))
 elif c[:1]==['sha256sum']:print('e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  v15-a/.v15-a.lock\n1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1  v15-a/v15-a-fresh.receipt.json\n'+('0'*64 if case=='db_drift' else 'c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f')+'  v15-a/v15-a-synthetic.db')
 elif c[:1]==['stat']:print('65082,767033,10246,10246,700,9,3452,directory,.\n65082,896869,10246,10246,700,2,3452,directory,v15-a\n65082,'+('1' if case=='inode_drift' else '872191')+',10246,10246,600,1,0,regular empty file,v15-a/.v15-a.lock\n65082,509347,10246,10246,600,1,522,regular file,v15-a/v15-a-fresh.receipt.json\n65082,897004,10246,10246,600,1,430080,regular file,v15-a/v15-a-synthetic.db')
 elif c==['tar','--help']:print('inert tar help')
 elif c[:1]==['cat'] and c[1]=='/proc/4321/stat':
  s['stat_calls']=s.get('stat_calls',0)+1;state.write_text(json.dumps(s));print('4321 (lifeos-test) '+('0 '*19)+('2' if case=='birth_drift' and s['stat_calls']>1 else '1'))
 elif c[:1]==['cat'] and c[1]=='/proc/4321/status':print('Uid:\t10246\t10246\t10246\t10246')
 else:raise RuntimeError(('unexpected mock query',a))
elif a[:4]==['exec-out','run-as',main,'cat']:
 f={'v15-a/.v15-a.lock':'current-saved-export-lock.stdout','v15-a/v15-a-synthetic.db':'current-saved-export-db.stdout','v15-a/v15-a-fresh.receipt.json':'current-saved-export-receipt-json.stdout'}[a[4]];sys.stdout.buffer.write((pathlib.Path(os.environ['LIFEOS_CONTROLLER_TEST_FIXTURE'])/f).read_bytes())
elif a[:1]==['exec-out'] and a[3:6]==['tar','-cf','-']:sys.stdout.buffer.write(b'INERT_NOT_ANDROID_TAR'+b'\0'*2048)
else:raise RuntimeError(('forbidden/unexpected',a))
''');mock.chmod(0o700)
results=[]
available=['quiescent','live','no_draft','unauthorized','wrong_serial','source_drift','sidecar','db_drift','inode_drift','birth_drift','install_failure','zero_hit','ui_failure','actual_unauthorized_plus_other','mixed_ready','other_before_target','other_unauthorized','duplicate_target','target_offline','emulator_only']
selected=sys.argv[4].split(',') if len(sys.argv)>4 else available
assert selected and len(set(selected))==len(selected) and set(selected)<=set(available)
for case in selected:
 d=out/case;d.mkdir();calls=d/'calls.jsonl';state=d/'state.json'
 args=[str(pwsh),'-NoProfile','-NonInteractive','-File',str(root/'windows/Resume-B1B2.ps1'),'-AdbPath',str(mock),'-ApkDirectory',str(apks),'-EvidenceParent',str(d)]
 if case!='no_draft':args+=['-NoUnfinishedDraft']
 (d/'command.json').write_text(json.dumps({'argv':args,'scope':'inert executable; no Android device'},indent=2)+'\n')
 r=subprocess.run(args,env={**os.environ,'RESUME_CASE':case,'RESUME_STATE':str(state),'RESUME_CALLS':str(calls)},capture_output=True)
 (d/'stdout').write_bytes(r.stdout);(d/'stderr').write_bytes(r.stderr)
 commands=[json.loads(x) for x in calls.read_text().splitlines()] if calls.exists() else [];flat=[x[2:] if x[:1]==['-s'] else x for x in commands]
 installs=[x for x in flat if x[:1]==['install']];stops=[x for x in flat if 'force-stop' in x];instrument=[x for x in flat if 'instrument' in x];forbidden=[x for x in flat if any(v in x for v in ['clear','uninstall','kill-server','start-server','reboot','settings'])];summaries=list(d.glob('life-os-*/SUMMARY.json'));errors=list(d.glob('life-os-*/STOP.json'));error=json.loads(errors[0].read_text(encoding='utf-8-sig'))['error'] if errors else ''
 if case in ['quiescent','live','zero_hit','mixed_ready','other_before_target','other_unauthorized']:
  value=json.loads(summaries[0].read_text(encoding='utf-8-sig')) if summaries else {};ok=r.returncode==0 and len(installs)==3 and len(instrument)==2 and len(stops)==(1 if case=='live' else 0) and value.get('ui_instrumentation_passed') is True and value.get('platform_instrumentation_passed')==(case!='zero_hit')
 elif case=='ui_failure':ok=r.returncode==1 and len(installs)==3 and len(instrument)==2 and 'Candidate UI failed/unknown' in error and not summaries
 elif case=='install_failure':ok=r.returncode==1 and len(installs)==1 and not instrument and 'failed/unknown' in error
 else:
  expected={'no_draft':'NoUnfinishedDraft','unauthorized':'Authorized Zenfone 10 is not ready: unauthorized','wrong_serial':'Expected exactly one entry for the authorized Zenfone 10','source_drift':'Installed source differs','sidecar':'Unexpected A sidecar','db_drift':'Existing accepted data drifted','inode_drift':'Protected native identity changed','birth_drift':'Main process changed','actual_unauthorized_plus_other':'Authorized Zenfone 10 is not ready: unauthorized','duplicate_target':'Expected exactly one entry for the authorized Zenfone 10','target_offline':'Authorized Zenfone 10 is not ready: offline','emulator_only':'Expected exactly one entry for the authorized Zenfone 10'}[case]
  ok=r.returncode==1 and not installs and not stops and not instrument and expected in (error+r.stdout.decode(errors='replace')+r.stderr.decode(errors='replace'))
 bad_targets=[x for x in commands if x!=['devices','-l'] and x[:2]!=['-s',os.environ['LIFEOS_CONTROLLER_TEST_SERIAL']]]
 if case in ['actual_unauthorized_plus_other','duplicate_target','target_offline','emulator_only','unauthorized','wrong_serial']:
  ok=ok and commands==[['devices','-l']]
 ok=ok and not forbidden and not bad_targets
 results.append({'case':case,'actual_exit':r.returncode,'passed':ok,'mock_installs':len(installs),'mock_package_stops':len(stops),'mock_instrumentations':len(instrument),'error':error,'other_target_command_count':len(bad_targets),'actual_device_commands':0});print(case,ok,r.returncode,flush=True)
(out/'RESULTS.json').write_text(json.dumps({'scope':'Linux pinned PowerShell inert controller paths; not Windows canonical/Android PASS','cases':results},indent=2)+'\n')
raise SystemExit(0 if all(x['passed'] for x in results) else 1)
