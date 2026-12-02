from pathlib import Path
import json,subprocess,hashlib
b=Path('/workspace/a-android-stage-20261202');e=b/'environment';m=json.loads((e/'JDK_PACKAGE_SELECTION.json').read_text())
# r1 pins Java major 21, not a Windows-only JDK distribution. Select these exact
# Debian package versions/hashes before obtaining them; never use a latest alias.
for name,p in m.items():
 assert p['Version']=='21.0.13.1+2-1~deb13u1'
 target=e/(name+'_'+p['Version']+'.deb')
 a=['python3',str(b/'run_logged.py'),'download-'+name,'--','curl','--fail','--location','--connect-timeout','15','--max-time','180','--output',str(target),'https://deb.debian.org/debian-security/'+p['Filename']]
 subprocess.run(a,check=True)
 assert target.stat().st_size==int(p['Size'])
 assert hashlib.sha256(target.read_bytes()).hexdigest()==p['SHA256']
 print('verified',name,p['Version'],p['SHA256'],flush=True)
