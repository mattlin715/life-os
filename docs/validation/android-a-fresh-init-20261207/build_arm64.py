from pathlib import Path
import os,shutil,subprocess,json,hashlib
b=Path('/workspace/a-android-fresh-init-20261207');old=Path('/workspace/a-android-stage-20261202');s=Path('/workspace/a-android-publish-20261202');m=b/'apk-source';t=old/'tools'
# Refresh only product inputs, never overwrite the isolated generated project.
for folder in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','src-tauri/build_support','src-tauri/icons']:
 shutil.copytree(s/folder,m/folder,dirs_exist_ok=True)
for f in ['package.json','pnpm-lock.yaml','vite.config.ts','tsconfig.json','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/build.rs','src-tauri/tauri.conf.json','src-tauri/tauri.android-a.conf.json']:
 shutil.copyfile(s/f,m/f)
# frontend.py produced these exact fresh diagnostic assets; never replace with an older dist
expected_assets=json.loads((b/'ASSET_SOURCE_HASHES.json').read_text())
assert all(hashlib.sha256((m/'dist'/f).read_bytes()).hexdigest()==v for f,v in expected_assets.items()), 'Refuse wrong frontend asset source'
project=m/'src-tauri/gen/android';kotlin=project/'app/src/main/java/com/lifeos/review/v15/a';kotlin.mkdir(parents=True,exist_ok=True)
ndk=t/'android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin';rust=t/'rust-1.96.1/bin'
env={**os.environ,'PATH':str(rust)+':'+os.environ['PATH'],'CARGO_HOME':'/workspace/a-f1-native-baseline-20261129/cargo-home','CARGO_TARGET_DIR':str(old/'android-target'),'RUSTC':str(rust/'rustc'),'RUSTDOC':str(rust/'rustdoc'),'CARGO_NET_OFFLINE':'true','CARGO_INCREMENTAL':'0','CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER':str(ndk/'aarch64-linux-android24-clang'),'CC_aarch64_linux_android':str(ndk/'aarch64-linux-android24-clang'),'AR_aarch64_linux_android':str(ndk/'llvm-ar'),'TAURI_CONFIG':(m/'src-tauri/tauri.android-a.conf.json').read_text(),'TAURI_ANDROID_PROJECT_PATH':str(project),'WRY_ANDROID_PACKAGE':'com.lifeos.review.v15.a','WRY_ANDROID_LIBRARY':'life_os_lib','WRY_ANDROID_KOTLIN_FILES_OUT_DIR':str(kotlin),'TAURI_ANDROID_PACKAGE_UNESCAPED':'com.lifeos.review.v15.a'}
paths=[p for f in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','src-tauri/build_support','src-tauri/icons','dist'] for p in (m/f).rglob('*') if p.is_file()]+[m/f for f in ['package.json','pnpm-lock.yaml','vite.config.ts','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/build.rs','src-tauri/tauri.conf.json','src-tauri/tauri.android-a.conf.json']]
(b/'APK_BUILD_SOURCE_HASHES.json').write_text(json.dumps({str(p.relative_to(m)):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},indent=2)+'\n')
args=[str(rust/'cargo'),'rustc','--crate-type','cdylib','--locked','--jobs','2','--manifest-path','src-tauri/Cargo.toml','--target','aarch64-linux-android','--no-default-features','--features','android-v15-understanding-a','--lib'];print(json.dumps({'argv':args,'cwd':str(m),'explicit_env':{k:v for k,v in env.items() if k not in os.environ or v!=os.environ[k]}},indent=2),flush=True)
r=subprocess.run(args,cwd=m,env=env)
if r.returncode==0:
 so=old/'android-target/aarch64-linux-android/debug/liblife_os_lib.so';symbols=b/'native-symbols/liblife_os_lib.so';symbols.parent.mkdir();digest=hashlib.file_digest(so.open('rb'),'sha256').hexdigest();paths=[p for p in [so,so.parent/'deps/liblife_os_lib.so'] if p.exists()]
 assert len(paths)==so.stat().st_nlink and all((p.stat().st_dev,p.stat().st_ino)==(so.stat().st_dev,so.stat().st_ino) for p in paths)
 os.link(so,symbols);assert hashlib.file_digest(symbols.open('rb'),'sha256').hexdigest()==digest
 rows=[{'path':str(p),'bytes':p.stat().st_size,'sha256':digest,'inode':p.stat().st_ino} for p in paths]
 for p in paths:p.unlink()
 assert symbols.stat().st_nlink==1
 (b/'evidence/NATIVE_ARTIFACT_CUSTODY.json').write_text(json.dumps({'preserved_symbols':str(symbols),'sha256':digest,'method':'link verified owned build output to preserved symbols then unlink all known build-cache aliases; final link count1 prevents later build mutation','retired_build_cache_aliases':rows,'unique_evidence_removed':False},indent=2)+'\n')
 print('preserved native sole-inode custody SHA256',digest,flush=True)
raise SystemExit(r.returncode)
