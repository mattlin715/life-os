from pathlib import Path
import subprocess,json
b=Path(__file__).resolve().parent;t=Path('/workspace/a-android-stage-20261202/tools');rows=[]
for a in [[str(t/'rust-1.96.1/bin/rustc'),'--version'],[str(t/'rust-1.96.1/bin/cargo'),'--version'],[str(t/'node-24.18.0/bin/node'),'--version'],[str(t/'jdk-21.0.13.1/usr/lib/jvm/java-21-openjdk-amd64/bin/java'),'-version'],['uname','-a'],['python3','/workspace/a-f1-native-baseline-20261129/docker.py','exec','--user','1000:1000','a-android-stage-20261202','bash','-c','cat /etc/os-release; pkg-config --modversion glib-2.0 gtk+-3.0 webkit2gtk-4.1 libsoup-3.0']]:
 r=subprocess.run(a,capture_output=True,text=True);rows.append({'argv':a,'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr})
assert all(x['exit']==0 for x in rows)
properties={str(p):p.read_text() for p in [t/'android-sdk/build-tools/36.0.0/source.properties',t/'android-ndk-r30/source.properties',b/'apk-source/src-tauri/gen/android/gradle/wrapper/gradle-wrapper.properties']}
(b/'evidence/ENVIRONMENT.json').write_text(json.dumps({'commands':rows,'properties':properties,'pnpm':'11.10.0 retained environment; not invoked this round because frontend unchanged/frozen assets byte-bound','network':'Host native tests use existing container network none/offline; cargo and Gradle locked/offline; no package or tool installation','limits':'Linux host/native cross compilation only; no Windows canonical or Android fresh device run'},indent=2)+'\n');print('versions and existing native metadata captured')
