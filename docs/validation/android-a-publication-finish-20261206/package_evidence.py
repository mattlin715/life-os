import pathlib,json,subprocess,hashlib,shutil,datetime,re,os
b=pathlib.Path('/workspace/a-android-publish-finish-20261206');r=pathlib.Path('/workspace/a-android-publish-20261202');off=pathlib.Path('/workspace/r3-governance-source');h=pathlib.Path('/workspace/a-android-stage-20261202/evidence/publish-finish-20261206');dest=r/'docs/validation/android-a-publication-finish-20261206';dest.mkdir(parents=True,exist_ok=True)
def sha(p):
 d=hashlib.sha256()
 with open(p,'rb') as f:
  for x in iter(lambda:f.read(1024*1024),b''): d.update(x)
 return d.hexdigest()
def git(p,*a):return subprocess.check_output(['git',*a],cwd=p).decode()
def out(p,d):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
def copy(p,t):t.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,t)
pre=json.loads((b/'PRESERVED_OFFICIAL_REFERENCE.json').read_text()); checks={}
current_names=set(git(off,'ls-files','--cached','--others','--exclude-standard','-z').rstrip('\0').split('\0'))
checks['official_inventory_equal']=current_names==set(pre['official_files'])
checks['official_1185_bytes_equal']=len(pre['official_files'])==1185 and all(sha(off/p)==v for p,v in pre['official_files'].items())
checks['official_head_equal']=git(off,'rev-parse','HEAD').strip()==pre['official_head']
checks['official_status_equal']=git(off,'status','--porcelain=v1')==pre['official_status']
checks['official_index_equal']=sha(off/'.git/index')==pre['official_index_sha256'] if (off/'.git').is_dir() else sha(pathlib.Path(git(off,'rev-parse','--git-path','index').strip()))==pre['official_index_sha256']
checks['candidate_baseline_controls_equal']=all(sha(r/p)==v for p,v in pre['candidate_files'].items() if p.startswith('.ai/'))
checks['candidate_head_parent_equal']=git(r,'rev-parse','HEAD').strip()=='e6635981324a7ccca4264e8d2c8a4446c3604a16'
prior=[]
p=pre['failed_apk'];prior.append({'path':p['path'],'expected':p['sha256'],'actual':sha(p['path'])})
for folder in ['a-android-offline-20261204','a-android-startup-diagnostic-20261204','a-android-root-diagnostic-20261204','a-android-system-alias-20261204','a-android-native-lock-20261204','a-android-init-repair-20261205','a-android-io-probe-20261205']:
 d=json.loads((pathlib.Path('/workspace')/folder/'UPLOAD_PLAN.json').read_text());path=d.get('path') or d.get('file_path');assert path,(folder,d);prior.append({'path':path,'expected':d['sha256'],'actual':sha(path)})
checks['all_eight_prior_APKs_bytes_equal']=len(prior)==8 and all(x['actual']==x['expected'] for x in prior)
checks['original_host_fixture_equal']=sha('/workspace/a-f1-native-baseline-20261129/cargo-target/debug/deps/life_os_lib-fe67727a8aa526a7')=='d843d879d56f8dd003ec01fe780e7487c3e87bd701a4e6710b5af808b9ad089f'
inputs=json.loads((b/'APK_BUILD_SOURCE_HASHES.json').read_text());checks['all_apk_compiled_inputs_equal']=all(sha((b/'apk-source'/p) if p.startswith('dist/') else (r/p))==s for p,s in inputs.items())
old=git(r,'show','HEAD:src-tauri/src/a_f1_host.rs');new=(r/'src-tauri/src/a_f1_host.rs').read_text();body=lambda s:s[s.index('    hook("after_lock")?;'):s.index('#[derive(Clone, Copy, PartialEq, Eq)]\nenum Recovery')];checks['original_initializer_body_byte_equal']=body(old)==body(new)
protected=['src-tauri/Cargo.toml','src-tauri/Cargo.lock','pnpm-lock.yaml','src-tauri/src/a_f1_schema.sql','src-tauri/src/a_f1_root_path.rs','src-tauri/src/a_f1_file_lock.rs','src-tauri/src/a_f1_initialization_repair.rs','src-tauri/src/a_f1_initialization_repair_tests.rs','src-tauri/src/a_f1_io_probe.rs','src-tauri/src/a_f1_io_probe_tests.rs','src-tauri/src/a_f1_api.rs','src-tauri/src/a_f1_transactions.rs','src-tauri/src/android_v15_a.rs']
protected=[p for p in protected if (r/p).exists()];protected+=list(git(r,'ls-files','src/android-v15-a','src-tauri/capabilities','scripts/verify.ps1','.github/workflows').splitlines());protection={p:sha(r/p)==hashlib.sha256(subprocess.check_output(['git','show','HEAD:'+p],cwd=r)).hexdigest() for p in protected};checks['protected_source_bytes_equal']=all(protection.values())
assert all(checks.values()),checks
out(b/'evidence/PRESERVATION_AFTER.json',{'checked_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'checks':checks,'official_state':pre['official_status_state'],'official_index_sha256':pre['official_index_sha256'],'official_file_count':len(pre['official_files']),'prior_APKs':prior,'protected_files':protection,'note':'No workflow command, phone access, source sync into formal checkout, or control-plane write. Candidate .ai is historical baseline, not active status.'})
drive=json.loads((b/'evidence/DRIVE_RECEIPTS.json').read_text());plan=json.loads((b/'UPLOAD_PLAN.json').read_text());readbacks=[x['value']['structuredContent'] for x in drive['readbacks']]
for i,x in enumerate(readbacks):
 local=pathlib.Path(plan['path'] if i==0 else plan['checksum_path']);assert int(x['size'])==local.stat().st_size;assert x['sha256_checksum']==sha(local);assert x['parent_ids']==[plan['folder_id']];assert x['shared']==False;assert len(x['permissions'])==1 and x['permissions'][0]['emailAddress']=='a7152001@gmail.com'
out(b/'evidence/DRIVE_VERIFICATION.json',{'local_APK_sha256':sha(plan['path']),'checks':'both provider SHA256 and size match local APK/sidecar; exact authorized parent; owner-only','APK':readbacks[0],'sidecar':readbacks[1],'download_back':'not_run; APK34628482 exceeds33554432 workspace download cap; provider-reported SHA256 verified, not an independently rehashed download'})
for p in b.glob('*'):
 if p.is_file() and (p.suffix in ['.json','.jsonl','.py','.mjs','.gradle','.txt','.md'] or p.name.endswith('.sha256')):copy(p,dest/p.name)
shutil.copytree(b/'logs',dest/'logs',dirs_exist_ok=True);shutil.copytree(b/'evidence',dest/'evidence',dirs_exist_ok=True)
for group in ['red','green','final-guard','final-counts','retained-originals']:
 src=h/group;d=dest/'host'/group;d.mkdir(parents=True,exist_ok=True)
 inventory={}
 for p in src.rglob('*'):
  if not p.is_file():continue
  rel=p.relative_to(src);inventory[str(rel)]={'bytes':p.stat().st_size,'sha256':sha(p)}
  # Keep every textual raw log/record/hash snapshot; only one representative full DB preimage.
  if p.suffix in ['.json','.jsonl','.log'] or p.name in ['original-db.bytes','original-receipt.bytes','original-attempt.bytes'] and group=='retained-originals':copy(p,d/rel)
 out(d/'COMPLETE_FIXTURE_HASHES.json',{'all_files':inventory,'excluded_bytes_note':'Only nonrepresentative DB/preimage bytes are hash-indexed instead of copied; all textual originals and representative retained-originals preimages copied byte-exact.'})
changed=['src-tauri/src/a_f1_host.rs','src-tauri/src/a_f1_host_tests.rs','src-tauri/src/a_f1_android_publish.rs','src-tauri/src/a_f1_pending_finish.rs','src-tauri/src/a_f1_pending_finish_tests.rs','src-tauri/tauri.android-a.conf.json','docs/dev/30_Android_A_Synthetic_Candidate.md']
out(dest/'SOURCE_HASHES.json',{p:sha(r/p) for p in changed});(dest/'TRACKED_SOURCE_DIFF.patch').write_bytes(subprocess.check_output(['git','diff','HEAD','--',*changed],cwd=r));out(dest/'NEW_SOURCE_FILES.json',{p:{'bytes':(r/p).stat().st_size,'sha256':sha(r/p)} for p in changed if subprocess.run(['git','cat-file','-e','HEAD:'+p],cwd=r,stderr=subprocess.DEVNULL).returncode})
results={g:json.loads((h/g/'RESULTS.json').read_text()) for g in ['red','green','final-guard','final-counts','retained-originals']};out(dest/'TEST_RESULTS.json',{'groups':results,'unique_green_top_level_cases':19,'green_test_executions_including_repeats':41,'new_cases':11,'existing_lock_and_callers':8,'actual_SIGABRT_points_per_new_crash_test':13,'old_initializer_SIGABRT_points':10,'red_test_exit':101,'red_wrapper_exit':0,'initial_stopped_container_wrapper_exit':1,'device_publication_P0_and_journey':'not_run','Windows_canonical':'not_run','old_unknown_journal_recovery':'not_run preserved','frontend_v5_governance_full_baselines':'not_run unchanged sources; unnecessary for this scoped fix'})
print(json.dumps({'checks':checks,'evidence_files':sum(p.is_file() for p in dest.rglob('*')),'evidence_bytes':sum(p.stat().st_size for p in dest.rglob('*') if p.is_file())},indent=2))
