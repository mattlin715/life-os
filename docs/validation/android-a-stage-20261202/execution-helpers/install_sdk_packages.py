from pathlib import Path
import os,subprocess,json
b=Path('/workspace/a-android-stage-20261202');jdk=b/'tools/jdk-21.0.13.1/usr/lib/jvm/java-21-openjdk-amd64';sdk=b/'tools/android-sdk';env={**os.environ,'JAVA_HOME':str(jdk),'ANDROID_HOME':str(sdk),'ANDROID_SDK_ROOT':str(sdk),'ANDROID_USER_HOME':str(b/'android-user-home')}
a=[str(sdk/'cmdline-tools/23.0/bin/sdkmanager'),'--sdk_root='+str(sdk),'platforms;android-36','build-tools;36.0.0'];print(json.dumps({'argv':a,'env_overrides':{k:env[k] for k in ['JAVA_HOME','ANDROID_HOME','ANDROID_SDK_ROOT','ANDROID_USER_HOME']},'stdin':'y newline for the selected SDK license only'},indent=2),flush=True)
r=subprocess.run(a,input='y\ny\ny\n',text=True,env=env);raise SystemExit(r.returncode)
