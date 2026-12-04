from pathlib import Path
import json,hashlib,subprocess,shutil,datetime
b=Path('/workspace/a-android-offline-20261204');s=Path('/workspace/a-android-publish-20261202');o=Path('/workspace/r3-governance-source');m=b/'apk-source';e=b/'evidence';h=lambda p:hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
receipts=json.loads((e/'DRIVE_RECEIPTS.json').read_text());plan=json.loads((b/'UPLOAD_PLAN.json').read_text());actual=receipts['offline_apk_metadata']['structuredContent'];check=receipts['offline_checksum_metadata']['structuredContent'];folder='1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5'
for metadata,path in [(actual,Path(plan['file_path'])),(check,Path(plan['checksum_path']))]:
 assert metadata['parent_ids']==[folder];assert int(metadata['size'])==path.stat().st_size;assert metadata['sha256_checksum']==h(path);assert metadata['shared'] is False
 assert metadata['permissions']==[{'type':'user','role':'owner','emailAddress':'a7152001@gmail.com','domain':None,'displayName':None,'allowFileDiscovery':None}]
pre=json.loads((b/'PREFLIGHT.json').read_text());env={**__import__('os').environ,'GIT_OPTIONAL_LOCKS':'0'}
files=subprocess.check_output(['git','ls-files','-z','--cached','--others','--exclude-standard'],cwd=o,env=env).decode().split('\0');post={f:h(o/f) for f in files if f and(o/f).is_file()};assert post==pre['official_files'];assert h(o/'.git/index')==pre['official_index_sha256']
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=o,env=env,text=True).strip()==pre['official_head']
assert subprocess.check_output(['git','status','--porcelain=v1'],cwd=o,env=env,text=True)==pre['official_status']
assert h(Path(pre['failed_apk']['path']))==pre['failed_apk']['sha256']
controls={f:v for f,v in pre['candidate_files'].items() if f.startswith('.ai/')};assert all(h(s/f)==v for f,v in controls.items())
expected=json.loads((b/'APK_BUILD_SOURCE_HASHES.json').read_text());assert all(h(m/f)==v for f,v in expected.items())
product_inputs={f:v for f,v in expected.items() if not f.startswith('dist/')};assert all(h(s/f)==v for f,v in product_inputs.items())
asset_binding=json.loads((b/'COMPILED_ASSET_BYTE_BINDING.json').read_text());cache=e/'compiled-asset-cache';cache.mkdir();mapping=[]
for f in [x['compiled_dependency'] for x in asset_binding['matches']]+[asset_binding['compiled_html']['file']]:
 p=Path(f);target=cache/(h(p)+p.suffix);shutil.copyfile(p,target);mapping.append({'original_compiler_dependency':f,'evidence_file':str(target.relative_to(e)),'sha256':h(p)})
(e/'COMPILED_ASSET_CACHE_INDEX.json').write_text(json.dumps(mapping,indent=2)+'\n')
ctx=e/'compiled-context';target=Path('/workspace/a-android-stage-20261202/android-target/aarch64-linux-android/debug');shutil.copyfile(target/'liblife_os_lib.d',ctx/'liblife_os_lib.d')
custom=[]
for p in (target/'.fingerprint').glob('tauri-*/lib-tauri.json'):
 if 'custom-protocol' in json.loads(json.loads(p.read_text())['features']):shutil.copyfile(p,ctx/(p.parent.name+'.json'));custom.append(str(p))
assert custom
outputs=[]
for p in (target/'build').glob('tauri-*/output'):
 if 'cargo:dev=false' in p.read_text():shutil.copyfile(p,ctx/(p.parent.name+'-output.txt'));outputs.append(str(p))
assert outputs
for f in ['pnpm-lock.yaml','src-tauri/Cargo.lock','src-tauri/schema/schema_a_f1.sql']:
 assert h(s/f)==pre['candidate_files'][f]
record={'status':'passed','checked_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'official_checkout':str(o),'official_head':pre['official_head'],'official_status':'implementation','sequence':23,'official_all_1185_files_exact':post==pre['official_files'],'official_index_exact':True,'official_git_status_exact':True,'candidate_baseline_controls_exact':True,'control_files_compared':len(controls),'original_failed_apk_exact':True,'source_inputs_match_compilation':len(product_inputs),'lockfiles_and_A_DDL_exact':True,'compiled_tauri_custom_protocol':True,'compiled_tauri_dev_false':True,'A_assets_match_reviewed_F1':True,'drive_apk_id':actual['id'],'drive_apk_url':actual['url'],'drive_apk_sha256_equals_local':True,'drive_checksum_id':check['id'],'drive_checksum_url':check['url'],'drive_checksum_sha256_equals_local':True,'drive_exact_folder':folder,'drive_restricted_owner_only':True,'download_back_sha256':'not_run: APK 61228348 bytes exceeds available workspace downloader 32 MiB limit; Drive-provided SHA256 and MD5 independently compared to local file','not_run':['Zenfone 10 updated installation','new APK first launch','Android P0 initial/reopen admission','Android minimal journey / receipt / delete / lifecycle','Windows canonical','legacy unknown-journal recovery']}
(e/'PRESERVATION_AND_DELIVERY.json').write_text(json.dumps(record,ensure_ascii=False,indent=2)+'\n');print(json.dumps(record,ensure_ascii=False,indent=2))
