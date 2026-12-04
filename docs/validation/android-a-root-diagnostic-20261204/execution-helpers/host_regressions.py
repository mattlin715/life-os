from pathlib import Path
import subprocess,json,sys,shutil,hashlib
b=Path('/workspace/a-android-root-diagnostic-20261204');s=Path('/workspace/a-android-publish-20261202');old=Path('/workspace/a-f1-native-baseline-20261129');schemas=b/'generated-schemas';schemas.mkdir();out=b/'evidence/host';out.mkdir()
# Preserve the exact old fixture executable before using the shared compiler cache.
binpath=old/'cargo-target/debug/deps/life_os_lib-fe67727a8aa526a7';backup=b/'preserved-host-fixture';shutil.copyfile(binpath,backup);(out/'PREVIOUS_FIXTURE_BINARY.json').write_text(json.dumps({'source':str(binpath),'preserved':str(backup),'bytes':backup.stat().st_size,'sha256':hashlib.file_digest(backup.open('rb'),'sha256').hexdigest()},indent=2)+'\n')
prefix=['python3',str(old/'docker.py'),'run','--rm','--network','none','--user','1000:1000','--workdir','/source','--mount',f'type=bind,src={s},dst=/source,readonly','--mount',f'type=bind,src={schemas},dst=/source/src-tauri/gen/schemas','--mount',f'type=bind,src={b}/evidence,dst=/evidence','--mount',f'type=bind,src={old}/cargo-home,dst=/cache/cargo-home','--mount',f'type=bind,src={old}/cargo-target,dst=/cache/target','--mount',f'type=bind,src={old}/tools,dst=/opt/a-f1-tools,readonly','--env','CARGO_HOME=/cache/cargo-home','--env','CARGO_TARGET_DIR=/cache/target','--env','CARGO_NET_OFFLINE=true','--env','CARGO_INCREMENTAL=0','--env','AF1_EVIDENCE_DIR=/evidence/host/fixtures','sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65']
# One build, then exact known filters. Compilation/zero-test output is not PASS.
script='''set -eu
cargo --version
cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --lib --no-run --message-format=json > /evidence/host/build.jsonl
python3 - <<'INNER'
import json,subprocess,pathlib,sys
rows=[json.loads(x) for x in pathlib.Path('/evidence/host/build.jsonl').read_text().splitlines() if x.startswith('{')]
bins=[x['executable'] for x in rows if x.get('reason')=='compiler-artifact' and x.get('executable') and x['target']['name']=='life_os_lib']
assert len(bins)==1,bins
filters=['schema_v5_migration::a_f1_host::root_path::tests','schema_v5_migration::a_f1_host::tests::p0_native_package_binding_uses_os_data_dir_not_receipt_claim','schema_v5_migration::a_f1_host::tests::p0_new_process_clean_reopen_without_inherited_capability','schema_v5_migration::a_f1_host::tests::p0_new_process_unknown_sidecar_refuses_without_open_or_write','schema_v5_migration::a_f1_host::tests::p0_new_process_bad_bundle_and_busy_owner_refuse_without_sqlite']
results=[]
for i,f in enumerate(filters):
 argv=[bins[0],f,'--nocapture','--test-threads=1']
 if i:argv.append('--exact')
 r=subprocess.run(argv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT);p=pathlib.Path('/evidence/host')/('case-'+str(i)+'.log');p.write_bytes(r.stdout);print(r.stdout.decode(errors='replace'),flush=True)
 expected=4 if i==0 else 1
 assert r.returncode==0 and ('test result: ok. '+str(expected)+' passed;') in r.stdout.decode(),(f,r.returncode)
 results.append({'filter':f,'argv':argv,'exit':r.returncode,'actual_passed':expected,'raw_log':p.name})
pathlib.Path('/evidence/host/RESULTS.json').write_text(json.dumps(results,indent=2)+'\\n')
INNER
'''
argv=prefix+['bash','-c',script];(out/'COMMAND.json').write_text(json.dumps(argv,indent=2)+'\n');print(json.dumps({'argv':argv},indent=2),flush=True);r=subprocess.run(argv);sys.exit(r.returncode)
