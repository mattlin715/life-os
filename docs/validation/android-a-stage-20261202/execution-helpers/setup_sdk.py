from pathlib import Path
import json,subprocess,hashlib
b=Path('/workspace/a-android-stage-20261202');e=b/'environment';tools=b/'tools';sel=json.loads((e/'JDK_PACKAGE_SELECTION.json').read_text());root=tools/'jdk-21.0.13.1';root.mkdir(exist_ok=False)
for name,p in sel.items():
 archive=e/(name+'_'+p['Version']+'.deb');assert hashlib.sha256(archive.read_bytes()).hexdigest()==p['SHA256']
 subprocess.run(['dpkg-deb','-x',str(archive),str(root)],check=True)
jdk=root/'usr/lib/jvm/java-21-openjdk-amd64'
for n in ['java','javac','jar']:
 a=[str(jdk/'bin'/n),'-version' if n!='jar' else '--version'];print('JDK_COMMAND',json.dumps(a),flush=True);subprocess.run(a,check=True)
pkgs=json.loads((e/'PACKAGE_AVAILABILITY.json').read_text());selected={p:pkgs[p] for p in ['cmdline-tools;23.0','platforms;android-36','build-tools;36.0.0']}
(e/'SDK_SELECTED_PACKAGES.json').write_text(json.dumps(selected,indent=2)+'\n')
for key,p in selected.items():
 a=p['archives'][0];file=e/a['url']
 subprocess.run(['python3',str(b/'run_logged.py'),'download-'+key.replace(';','-'),'--','curl','--fail','--location','--connect-timeout','15','--max-time','240','--output',str(file),'https://dl.google.com/android/repository/'+a['url']],check=True)
 h=hashlib.sha1(file.read_bytes()).hexdigest();assert file.stat().st_size==int(a['size']) and h==a['checksum'],key
 print('SDK_ARCHIVE_VERIFIED',key,h,hashlib.sha256(file.read_bytes()).hexdigest(),flush=True)
sdk=tools/'android-sdk';sdk.mkdir()
# Only the pinned command-line tool is extracted here. sdkmanager installs exact
# platform/build-tools packages (and handles their ordinary license prompt).
raw=tools/'cmdline-unpack';raw.mkdir();subprocess.run(['unzip','-q',str(e/selected['cmdline-tools;23.0']['archives'][0]['url']),'-d',str(raw)],check=True)
(sdk/'cmdline-tools').mkdir();(raw/'cmdline-tools').rename(sdk/'cmdline-tools/23.0')
print('JAVA_HOME='+str(jdk));print('ANDROID_HOME='+str(sdk))
