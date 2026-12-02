from pathlib import Path
import subprocess,hashlib,json
b=Path('/workspace/a-android-stage-20261202');tool=b/'tools/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin';so=b/'android-target/aarch64-linux-android/debug/liblife_os_lib.so';dest=b/'apk-source/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so';rows=[]
for a in [[str(tool/'llvm-readelf'),'-h',str(so)],[str(tool/'llvm-readelf'),'-lW',str(so)],[str(tool/'llvm-readelf'),'-d',str(so)],[str(tool/'llvm-nm'),'-D','--defined-only',str(so)]]:
 r=subprocess.run(a,stdout=subprocess.PIPE,stderr=subprocess.PIPE);rows.append({'argv':a,'exit':r.returncode,'stdout':r.stdout.decode(),'stderr':r.stderr.decode()})
h=lambda p:hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
result={'source_sha256':h(so),'packaging_input_sha256':h(dest),'size_bytes':so.stat().st_size,'commands':rows,'assertions':{'same_packaging_bytes':h(so)==h(dest),'aarch64':'AArch64' in rows[0]['stdout'],'a_jni_entry':'Java_com_lifeos_review_v15_a_Rust_create' in rows[3]['stdout'],'no_pilot_jni_entry':'Java_com_lifeos_pilot' not in rows[3]['stdout']},'scope':'ELF/build inspection only, not Android load/runtime'}
(b/'evidence/NATIVE_ELF_INSPECTION.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items() if k!='commands'},indent=2));assert all(result['assertions'].values())
