"""Normal-only controller regression. Uses a local inert program and synthetic file exports."""
from pathlib import Path
import os,json,sys,subprocess
pwsh,apks,out=map(Path,sys.argv[1:4])
out.mkdir()
mock=out/'inert-adb'
mock.write_text(r'''#!/usr/bin/env python3
import sys,os,hashlib,json
from pathlib import Path
a=sys.argv[1:];case=os.environ['CASE'];serial=os.environ['TARGET_SERIAL']
d=Path(os.environ['CASE_DIR']);fx=Path(os.environ['FIXTURE'])
import socket,time
if a[:1]==['-L']:
 assert a[1].startswith('tcp:localhost:') and a[2:]==['--one-device',serial,'server','nodaemon']
 port=int(a[1].split(':')[-1])
 assert port!=5037 and os.getenv('ADB_LOCAL_TRANSPORT_MAX_PORT')=='5553' and os.getenv('ADB_MDNS_AUTO_CONNECT')=='0'
 assert not os.getenv('ADB_SERVER_SOCKET')
 if case=='dead':sys.exit(8)
 sock=socket.socket();sock.bind(('127.0.0.1',port));sock.listen()
 (d/'private').write_text(str(port))
 for _ in range(1200):
  if (d/'disconnect').exists():sys.exit(9)
  time.sleep(.05)
 sys.exit(1)
assert a[:4]==['-H','127.0.0.1','-P',(d/'private').read_text()]
a=a[4:]
main='com.lifeos.review.v15.a'
proof=main+'.b1b2'
runner=proof+'.runner'
apk={main:'5ea69528e5d4242c3063bf00d68f0da134cf814efdcd816f630f5be43057d0d6',runner:'91c795f3b936a2992cdfb4e76affff4d492d55f60a4d9ecff66ebc618cc1e9d5',proof:'19b9e93f9be29a68c25c396d6beddc4b0a6143f31ad0e9a4932b5ecca25434de'}
normal='659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83'
if a==['devices','-l']:
 if case=='mismatch':print("adb server version (36) doesn't match this client (41); killing...",file=sys.stderr)
 if case=='disconnect':
  (d/'disconnect').touch();time.sleep(.3)
 print('List of devices attached\nemulator-5554 device\n'+serial+(' unauthorized' if case=='unauthorized' else ' device'))
 sys.exit()
assert a[:2]==['-s',serial]
a=a[2:]
with (d/'calls').open('a') as f:print(json.dumps(a),file=f)
updated=(d/'updated').exists()
started=(d/'started').exists()
if a[:2]==['shell','getprop']:print({'ro.product.model':'ASUS_AI2302','ro.build.version.sdk':'35','ro.product.cpu.abi':'arm64-v8a'}[a[2]])
elif a==['shell','am','get-current-user']:print(0)
elif a==['shell','pm','list','users']:print('Users:\n UserInfo{0:Test:123} running'+('\n UserInfo{9:test:1}' if case=='profile' else ''))
elif a[:3]==['shell','pm','path']:print('package:/data/app/'+a[-1]+'/base.apk')
elif a[:2]==['shell','sha256sum']:
 pkg=a[-1].split('/')[3]
 print(('0'*64 if pkg==main and (case=='baseline' or case=='apkchange' and updated) else normal if updated and pkg==main else apk[pkg])+'  '+a[-1])
elif a==['shell','pidof',main]:
 if not started and case!='live':sys.exit(1)
 print('4321')
elif a[:4]==['exec-out','run-as',main,'cat']:
 data=(fx/Path(a[-1]).name).read_bytes()
 sys.stdout.buffer.write(data+(b'x' if case=='corrupt' else b''))
elif a[:3]==['shell','run-as',proof]:assert a[3:]==['id','-u'];print('10332')
elif a[:3]==['shell','run-as',main]:
 c=a[3:]
 if c==['id','-u']:print(10246)
 elif c==['pwd']:print('/data/user/0/'+main)
 elif c==['ls','-A','.']:print('files\nv15-a')
 elif c==['ls','-A','v15-a']:print('.v15-a.lock\nv15-a-fresh.receipt.json\nv15-a-synthetic.db'+('\nunknown' if case=='unknown' else ''))
 elif c[0]=='stat':
  print('65082,767033,10246,10246,700,9,3452,directory,.\n65082,896869,10246,10246,700,2,3452,directory,v15-a\n65082,872191,10246,10246,600,1,0,regular empty file,v15-a/.v15-a.lock\n65082,509347,10246,10246,600,1,522,regular file,v15-a/v15-a-fresh.receipt.json\n65082,897004,10246,10246,600,1,438272,regular file,v15-a/v15-a-synthetic.db')
 elif c[0]=='sha256sum':
  for name in c[1:]:
   digest=hashlib.sha256((fx/Path(name).name).read_bytes()).hexdigest()
   print(('0'*64 if name.endswith('.db') and (case=='db' or case=='postdb' and updated) else digest)+'  '+name)
 elif c==['cat','/proc/4321/stat']: print('4321 (mock) '+'0 '*19+'555')
 elif c==['cat','/proc/4321/status']:print('Uid: 10246 10246 10246 10246')
 elif c==['ls','-lan','/proc/4321/fd']:print('lrwx 1 10246 10246 261 -> /data/data/'+main+'/v15-a/.v15-a.lock')
 elif c==['cat','/proc/4321/fdinfo/261']:print('ino: 872191\nlock: 1: FLOCK ADVISORY WRITE '+('1234' if case=='wrong_lock' else '4321')+' fe:3a:872191 0 EOF')
 else:raise ValueError(c)
elif a[:1]==['install']:
 assert not updated and a[1:-1]==['-r','--user','0'] and hashlib.sha256(Path(a[-1]).read_bytes()).hexdigest()==normal
 if case=='install':sys.exit(255)
 (d/'updated').touch();print('Success')
elif a==['shell','dumpsys','package',main]:print(' versionCode=16 minSdk=24 targetSdk=36\n versionName=0.3.15')
elif a==['shell','am','start','-W','--user','0','-n',main+'/.MainActivity']:
 assert updated and not started
 (d/'started').touch();print('Status: '+('timeout' if case=='timeout' else 'ok'))
elif a==['shell','dumpsys','activity','exit-info',main]: print('exit mock')
elif a[0]=='logcat':assert '--uid=10246' in a and '-d' in a
else:raise ValueError(a)
''')
mock.chmod(0o700)
expected={'bad_binding':(0,0,'Prior target record'),'mismatch':(0,0,'transport changed'),'dead':(0,0,'Private server exited early'),'disconnect':(0,0,'Private ADB owner lost'),'valid':(1,1,''),'unauthorized':(0,0,'not ready'),'profile':(0,0,'inventory'),'baseline':(0,0,'Installed source differs'),'live':(0,0,'Expected absent'),'unknown':(0,0,'sidecar'),'db':(0,0,'drifted'),'corrupt':(0,0,'export'),'install':(1,0,'failed/unknown'),'apkchange':(1,0,'Updated APK mismatch'),'postdb':(1,0,'drifted'),'timeout':(1,1,'Ambiguous launch'),'wrong_lock':(1,1,'lock not observed')}
if len(sys.argv)>4:
    expected={name:expected[name] for name in sys.argv[4:]}
rows=[]
for case,(installs,starts,error) in expected.items():
    d=out/case;d.mkdir()
    prior=d/'life-os-b1b2-normal-20261218T141330-5a51b79c'
    prior.mkdir()
    data=Path(os.environ['PRIOR_MODEL_RECORD']).read_bytes()
    (prior/'002-model.command.json').write_bytes(data if case!='bad_binding' else data+b'x')
    cmd=[str(pwsh),'-NoProfile','-NonInteractive','-File',str(Path(__file__).parent/'windows/Install-Normal.ps1'),'-ApkDirectory',str(apks),'-AdbPath',str(mock),'-EvidenceParent',str(d),'-NoUnfinishedDraft']
    res=subprocess.run(cmd,capture_output=True,env=dict(os.environ,CASE_DIR=str(d),CASE=case,ADB_SERVER_SOCKET='tcp:localhost:5037'))
    (d/'stdout').write_bytes(res.stdout);(d/'stderr').write_bytes(res.stderr)
    calls=[json.loads(v) for v in (d/'calls').read_text().splitlines()] if (d/'calls').exists() else []
    actual=(sum(v[0]=='install' for v in calls),sum(v[:3]==['shell','am','start'] for v in calls))
    ok=actual==(installs,starts) and not any(set(v)&{'instrument','force-stop','clear','uninstall','settings','kill','reboot'} for v in calls)
    ok=ok and res.returncode==int(bool(error)) and error in res.stdout.decode(errors='replace') and len(list(d.glob('life-os-*/SUMMARY.json')))==int(not error)
    if case in ('unauthorized','dead','mismatch','disconnect','bad_binding'):ok=ok and not calls
    if case=='bad_binding':ok=ok and not (d/'private').exists()
    if case not in ('bad_binding','dead','disconnect'):
        record,=d.glob('life-os-*/PRIVATE_EXIT.json')
        ok=ok and not json.loads(record.read_text())['already_exited']
    if case=='dead':
        stop,=d.glob('life-os-*/STOP.json')
        early,=d.glob('life-os-*/PRIVATE_EXIT.json')
        ok=ok and not (d/'private').exists() and json.loads(stop.read_text())['phase']=='isolated_adb' and json.loads(early.read_text())['already_exited']
    print(case,res.returncode,actual,ok,flush=True)
    rows.append(dict(case=case,mock_installs=actual[0],mock_starts=actual[1],exit=res.returncode,ok=ok,device_calls=0))
(out/'results.json').write_text(json.dumps(rows,indent=2))
assert all(row['ok'] for row in rows)
