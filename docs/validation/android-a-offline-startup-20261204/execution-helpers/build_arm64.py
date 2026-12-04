from pathlib import Path
import os,shutil,subprocess,json,hashlib
b=Path('/workspace/a-android-offline-20261204');old=Path('/workspace/a-android-stage-20261202');s=Path('/workspace/a-android-publish-20261202');m=b/'apk-source';t=old/'tools'
# Refresh only product inputs, never overwrite the isolated generated project.
for folder in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities']:
 shutil.copytree(s/folder,m/folder,dirs_exist_ok=True)
for f in ['package.json','pnpm-lock.yaml','vite.config.ts','tsconfig.json','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/tauri.conf.json','src-tauri/tauri.android-a.conf.json']:
 shutil.copyfile(s/f,m/f)
if (m/'dist').exists():shutil.rmtree(m/'dist')
shutil.copytree(Path('/workspace/a-android-f1-20261203/apk-source/dist'),m/'dist') # Exact reviewed 783edbe A-F1 assets
expected_assets=json.loads((b/'ASSET_SOURCE_HASHES.json').read_text())
assert all(hashlib.sha256((m/'dist'/f).read_bytes()).hexdigest()==v for f,v in expected_assets.items()), 'Refuse wrong frontend asset source'
project=m/'src-tauri/gen/android';kotlin=project/'app/src/main/java/com/lifeos/review/v15/a';kotlin.mkdir(parents=True,exist_ok=True)
ndk=t/'android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin';rust=t/'rust-1.96.1/bin'
env={**os.environ,'PATH':str(rust)+':'+os.environ['PATH'],'CARGO_HOME':'/workspace/a-f1-native-baseline-20261129/cargo-home','CARGO_TARGET_DIR':str(old/'android-target'),'RUSTC':str(rust/'rustc'),'RUSTDOC':str(rust/'rustdoc'),'CARGO_NET_OFFLINE':'true','CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER':str(ndk/'aarch64-linux-android24-clang'),'CC_aarch64_linux_android':str(ndk/'aarch64-linux-android24-clang'),'AR_aarch64_linux_android':str(ndk/'llvm-ar'),'TAURI_CONFIG':(m/'src-tauri/tauri.android-a.conf.json').read_text(),'TAURI_ANDROID_PROJECT_PATH':str(project),'WRY_ANDROID_PACKAGE':'com.lifeos.review.v15.a','WRY_ANDROID_LIBRARY':'life_os_lib','WRY_ANDROID_KOTLIN_FILES_OUT_DIR':str(kotlin),'TAURI_ANDROID_PACKAGE_UNESCAPED':'com.lifeos.review.v15.a'}
paths=[p for f in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','dist'] for p in (m/f).rglob('*') if p.is_file()]+[m/f for f in ['package.json','pnpm-lock.yaml','vite.config.ts','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/tauri.android-a.conf.json']]
(b/'APK_BUILD_SOURCE_HASHES.json').write_text(json.dumps({str(p.relative_to(m)):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},indent=2)+'\n')
args=[str(rust/'cargo'),'build','--locked','--jobs','2','--manifest-path','src-tauri/Cargo.toml','--target','aarch64-linux-android','--no-default-features','--features','android-v15-understanding-a','--lib'];print(json.dumps({'argv':args,'cwd':str(m),'explicit_env':{k:v for k,v in env.items() if k not in os.environ or v!=os.environ[k]}},indent=2),flush=True)
r=subprocess.run(args,cwd=m,env=env)
if r.returncode==0:
 so=old/'android-target/aarch64-linux-android/debug/liblife_os_lib.so';dest=project/'app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so';dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(so,dest);print('packaged native bytes SHA256',hashlib.sha256(so.read_bytes()).hexdigest(),flush=True)
raise SystemExit(r.returncode)
