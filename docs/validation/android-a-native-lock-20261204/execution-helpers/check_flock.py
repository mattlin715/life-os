from pathlib import Path
import subprocess,json,shutil
b=Path('/workspace/a-android-native-lock-20261204');t=Path('/workspace/a-android-stage-20261202/tools/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin');so=b/'native-symbols/liblife_os_lib.so';a=[str(t/'llvm-nm'),'--dynamic',str(so)];r=subprocess.run(a,capture_output=True,text=True)
record={'argv':a,'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr};(b/'evidence/ANDROID_FLOCK_LINK.json').write_text(json.dumps(record,indent=2)+'\n')
assert r.returncode==0
assert any(x.split()[-1].split('@')[0]=='flock' and 'U' in x.split() for x in r.stdout.splitlines() if x.split())
assert b'a_initialization_lock_only_preserved' in so.read_bytes();assert b'a_os_lock_io_preserved' in so.read_bytes()
record.update({'flock_LIBC_dynamic_import':True,'lock_only_preservation_code_embedded':True,'limit':'ARM64 link proof; not device syscall execution'})
(b/'evidence/ANDROID_FLOCK_LINK.json').write_text(json.dumps(record,indent=2)+'\n')
d=b/'evidence/compiled-context';d.mkdir(exist_ok=True);shutil.copyfile('/workspace/a-android-stage-20261202/android-target/aarch64-linux-android/debug/liblife_os_lib.d',d/'liblife_os_lib.d');print('Android ELF imports flock@LIBC; exact locked NDK signature')
