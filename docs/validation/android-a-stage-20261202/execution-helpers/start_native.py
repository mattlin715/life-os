from pathlib import Path
import subprocess,json,shutil
b=Path('/workspace/a-android-stage-20261202');old=Path('/workspace/a-f1-native-baseline-20261129')
for n in ['generated-schemas','evidence','logs']:(b/n).mkdir(exist_ok=True)
for p in Path('/workspace/r3-governance-source/src-tauri/gen/schemas').glob('*'):
 if p.is_file():shutil.copyfile(p,b/'generated-schemas'/p.name)
a=['python3',str(old/'docker.py'),'run','--detach','--name','a-android-stage-20261202','--user','1000:1000','--network','none','--workdir','/source']
for src,dst,ro in [(Path('/workspace/r3-governance-source'),'/source',True),(old/'tools','/opt/a-f1-tools',True),(old/'cargo-home','/cache/cargo-home',False),(old/'cargo-target','/cache/target',False),(b/'generated-schemas','/source/src-tauri/gen/schemas',False),(b/'evidence','/evidence',False)]:a+=['--mount',f'type=bind,src={src},dst={dst}'+(',readonly' if ro else '')]
for e in ['PATH=/opt/a-f1-tools/rust-1.96.1/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin','CARGO_HOME=/cache/cargo-home','CARGO_TARGET_DIR=/cache/target','RUSTC=/opt/a-f1-tools/rust-1.96.1/bin/rustc','RUSTDOC=/opt/a-f1-tools/rust-1.96.1/bin/rustdoc','RUSTUP_TOOLCHAIN=1.96.1','CARGO_NET_OFFLINE=true']:a+=['--env',e]
a+=['sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65','sleep','infinity']
(b/'START_NATIVE_COMMAND.json').write_text(json.dumps(a,indent=2)+'\n')
r=subprocess.run(a,stdout=subprocess.PIPE,stderr=subprocess.PIPE);(b/'logs/start-native.stdout.log').write_bytes(r.stdout);(b/'logs/start-native.stderr.log').write_bytes(r.stderr);(b/'START_NATIVE_RESULT.json').write_text(json.dumps({'exit_code':r.returncode,'stdout':r.stdout.decode(),'stderr':r.stderr.decode()},indent=2)+'\n');print(r.returncode,r.stdout.decode(),r.stderr.decode());assert r.returncode==0
