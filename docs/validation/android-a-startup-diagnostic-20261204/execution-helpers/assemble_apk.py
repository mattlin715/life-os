from pathlib import Path
import os,subprocess,json,xml.etree.ElementTree as ET
b=Path('/workspace/a-android-startup-diagnostic-20261204');old=Path('/workspace/a-android-stage-20261202');p=b/'apk-source/src-tauri/gen/android';t=old/'tools';jdk=t/'jdk-21.0.13.1/usr/lib/jvm/java-21-openjdk-amd64';sdk=t/'android-sdk'
assert (p/'app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so').is_file()
assert (p/'tauri.settings.gradle').is_file()
env={**os.environ,'JAVA_HOME':str(jdk),'PATH':str(jdk/'bin')+':'+os.environ['PATH'],'ANDROID_HOME':str(sdk),'ANDROID_SDK_ROOT':str(sdk),'NDK_HOME':str(t/'android-ndk-r30'),'ANDROID_NDK_HOME':str(t/'android-ndk-r30'),'ANDROID_USER_HOME':str(old/'android-user-home'),'GRADLE_USER_HOME':str(old/'gradle-user-home'),'JAVA_TOOL_OPTIONS':'-Djava.util.prefs.userRoot='+str(b/'java-prefs')}
a=[str(p/'gradlew'),':app:assembleDebug','--no-daemon','--max-workers=2','--offline','--init-script',str(b/'print-build-inputs.gradle')];print(json.dumps({'argv':a,'cwd':str(p),'JAVA_HOME':str(jdk),'ANDROID_HOME':str(sdk),'ANDROID_USER_HOME':env['ANDROID_USER_HOME'],'GRADLE_USER_HOME':env['GRADLE_USER_HOME']},indent=2),flush=True)
r=subprocess.run(a,cwd=p,env=env);raise SystemExit(r.returncode)
