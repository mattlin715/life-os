from pathlib import Path
import subprocess,json
b=Path('/workspace/a-android-root-diagnostic-20261204');tool='/workspace/a-android-stage-20261202/tools/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-nm';paths=[Path('/workspace/a-android-startup-diagnostic-20261204/native-symbols/liblife_os_lib.so'),b/'native-symbols/liblife_os_lib.so'];rows=[];names=[]
for p in paths:
 args=[tool,'--dynamic','--defined-only',str(p)];r=subprocess.run(args,capture_output=True,text=True);assert r.returncode==0;selected=sorted(x.split()[-1] for x in r.stdout.splitlines() if x.split() and (x.split()[-1].startswith('Java_') or x.split()[-1]=='JNI_OnLoad'));rows.append({'argv':args,'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr,'JNI_exports':selected});names.append(selected)
assert names[0] and names[0]==names[1]
result={'status':'passed','JNI_export_count_each':len(names[0]),'same_exported_JNI_names':True,'commands':rows,'limit':'ABI symbol names only; no device runtime claim'};(b/'evidence/JNI_ABI.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items() if k!='commands'},indent=2))
