from pathlib import Path
import os,shutil,subprocess,json,hashlib,time
b=Path(os.environ['LIFEOS_PROOF_WORK']);s=Path(__file__).resolve().parents[2];old=Path(os.environ['LIFEOS_ANDROID_STAGE']);t=old/'tools';m=b/'proof-source'
for d in ['logs','artifacts']: (b/d).mkdir(parents=True,exist_ok=True)
if not m.exists():
 m.mkdir()
 for folder in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','src-tauri/build_support','src-tauri/icons']:
  shutil.copytree(s/folder,m/folder)
 for f in ['package.json','pnpm-lock.yaml','vite.config.ts','tsconfig.json','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/build.rs','src-tauri/tauri.conf.json','src-tauri/tauri.android-a.conf.json']:
  shutil.copyfile(s/f,m/f)
 shutil.copytree(os.environ['LIFEOS_FROZEN_DIST'],m/'dist')
 shutil.copytree(os.environ['LIFEOS_FROZEN_ANDROID_PROJECT'],m/'src-tauri/gen/android',ignore=shutil.ignore_patterns('build','.gradle','jniLibs'))
else:
 for folder in ['src-tauri/src']:
  shutil.copytree(s/folder,m/folder,dirs_exist_ok=True)
 for f in ['src-tauri/Cargo.toml','src-tauri/Cargo.lock']:shutil.copyfile(s/f,m/f)
project=m/'src-tauri/gen/android';kotlin=project/'app/src/main/java/com/lifeos/review/v15/a';kotlin.mkdir(parents=True,exist_ok=True)
ndk=t/'android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin';rust=t/'rust-1.96.1/bin'
env={**os.environ,'PATH':str(rust)+':'+os.environ['PATH'],'CARGO_HOME':os.environ['LIFEOS_LOCKED_CARGO_HOME'],'CARGO_TARGET_DIR':str(old/'android-target'),'RUSTC':str(rust/'rustc'),'RUSTDOC':str(rust/'rustdoc'),'CARGO_NET_OFFLINE':'true','CARGO_INCREMENTAL':'0','CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER':str(ndk/'aarch64-linux-android24-clang'),'CC_aarch64_linux_android':str(ndk/'aarch64-linux-android24-clang'),'AR_aarch64_linux_android':str(ndk/'llvm-ar'),'TAURI_CONFIG':(m/'src-tauri/tauri.android-a.conf.json').read_text(),'TAURI_ANDROID_PROJECT_PATH':str(project),'WRY_ANDROID_PACKAGE':'com.lifeos.review.v15.a','WRY_ANDROID_LIBRARY':'life_os_lib','WRY_ANDROID_KOTLIN_FILES_OUT_DIR':str(kotlin),'TAURI_ANDROID_PACKAGE_UNESCAPED':'com.lifeos.review.v15.a'}
argv=[str(rust/'cargo'),'rustc','--crate-type','cdylib','--locked','--jobs','2','--manifest-path','src-tauri/Cargo.toml','--target','aarch64-linux-android','--no-default-features','--features','android-v15-understanding-a,android-a-platform-proof','--lib','--','-C','debuginfo=0']
label='native-'+str(time.time_ns());out=b/'logs'/label
hashes={str(p.relative_to(m)):hashlib.sha256(p.read_bytes()).hexdigest() for d in ['src-tauri/src','src-tauri/schema','dist'] for p in (m/d).rglob('*') if p.is_file()}
out.with_suffix('.source.json').write_text(json.dumps(hashes,indent=2)+'\n')
record={'argv':argv,'cwd':str(m),'explicit_env':{k:v for k,v in env.items() if os.environ.get(k)!=v},'scope':'Isolated test facade non-test ARM64 library; original APK not rebuilt','started':time.time()}
out.with_suffix('.command.json').write_text(json.dumps(record,indent=2)+'\n')
print('LOG',out.with_suffix('.stdout'),flush=True)
with out.with_suffix('.stdout').open('wb') as log, out.with_suffix('.stderr').open('wb') as err:
 r=subprocess.run(argv,cwd=m,env=env,stdout=log,stderr=err)
record['exit']=r.returncode;record['finished']=time.time();out.with_suffix('.result.json').write_text(json.dumps(record,indent=2)+'\n')
print('EXIT',r.returncode,flush=True);print(out.with_suffix('.stderr').read_text(errors='replace')[-7000:],flush=True)
if r.returncode==0:
 src=old/'android-target/aarch64-linux-android/debug/liblife_os_lib.so';dest=b/'artifacts'/('liblife_os_proof.'+label+'.unstripped.so')
 if dest.exists():dest=b/'artifacts'/('liblife_os_proof.'+label+'.unstripped.so')
 # Preserve a sole immutable artifact inode without an extra full-size copy.
 # Only retire known Cargo cache aliases after hashing/linking the result.
 digest=hashlib.file_digest(src.open('rb'),'sha256').hexdigest()
 aliases=[p for p in [src,src.parent/'deps/liblife_os_lib.so'] if p.exists()]
 st=src.stat();assert st.st_nlink==len(aliases)
 assert all((p.stat().st_dev,p.stat().st_ino)==(st.st_dev,st.st_ino) for p in aliases)
 os.link(src,dest);assert hashlib.file_digest(dest.open('rb'),'sha256').hexdigest()==digest
 custody={'preserved':str(dest),'bytes':st.st_size,'sha256':digest,'retired_verified_cargo_cache_aliases':[str(p) for p in aliases],'unique_artifact_deleted':False}
 for p in aliases:p.unlink()
 assert dest.stat().st_nlink==1
 (b/(label+'-CUSTODY.json')).write_text(json.dumps(custody,indent=2)+'\n')
 (b/(label+'-LIBRARY.txt')).write_text(str(dest)+'\n');print('PRESERVED',dest,dest.stat().st_size,digest)
raise SystemExit(r.returncode)
