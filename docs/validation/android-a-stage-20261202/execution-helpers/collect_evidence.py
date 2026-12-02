from pathlib import Path
import shutil,json,hashlib,subprocess,datetime,os
b=Path('/workspace/a-android-stage-20261202');s=Path('/workspace/r3-governance-source');p=Path('/workspace/a-android-publish-20261202');e=p/'docs/validation/android-a-stage-20261202';assert not e.exists();e.mkdir(parents=True)
for folder in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','tests/android-a']:shutil.copytree(s/folder,p/folder,dirs_exist_ok=True)
for f in ['package.json','vite.config.ts','src-tauri/Cargo.toml','src-tauri/tauri.android-a.conf.json','docs/dev/30_Android_A_Synthetic_Candidate.md','scripts/prepare-android-a-gradle.py']:(p/f).parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(s/f,p/f)
product_paths=['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities','src-tauri/tauri.android-a.conf.json','src-tauri/Cargo.toml','package.json','vite.config.ts','tests/android-a','scripts/prepare-android-a-gradle.py','docs/dev/30_Android_A_Synthetic_Candidate.md'];subprocess.run(['git','add','--',*product_paths],cwd=p,check=True)
diff=subprocess.check_output(['git','diff','--cached','--binary'],cwd=p);(e/'PRODUCT_DIFF.patch').write_bytes(diff);names=subprocess.check_output(['git','diff','--cached','--name-status'],cwd=p).decode();(e/'PRODUCT_FILES.tsv').write_text(names)
files=subprocess.check_output(['git','diff','--cached','--name-only','-z'],cwd=p).decode().split('\0');h=lambda f:hashlib.sha256(f.read_bytes()).hexdigest();source={f:h(p/f) for f in files if f};(e/'SOURCE_HASHES.json').write_text(json.dumps(source,indent=2)+'\n')
# Copy raw evidence without rewriting it; original command paths remain literal.
for folder in ['logs','workflow-steps','linux-milestone-originals','official-final','prepared']:shutil.copytree(b/folder,e/folder)
for f in ['AUTHORIZATION.md','LINUX_ORIGINAL_HASHES.json','PREEXISTING_HASHES.json','AFTER_PREEXISTING_HASHES.json','R3_PROTECTED_HASHES.json','FINAL_PRESERVATION.json','FROZEN_SNAPSHOT.json','WORKFLOW_RESULT.json','APK_MIRROR_SOURCE_HASHES.json','APK_BUILD_SOURCE_HASHES.json','APK_PROJECT_PREPARED_HASHES.json','APK_FINAL_PROJECT_HASHES.json','APK_SOURCE_BINDING.json','PUBLICATION_CHECKOUT.json','START_ANDROID_COMMAND.json','START_ANDROID_RESULT.json','START_NATIVE_COMMAND.json','START_NATIVE_RESULT.json','DOWNLOAD_CACHE_REMOVAL.json','UNUSED_BUILD_CACHE_REMOVAL.json','VITE_COMMAND.json','VITE_PID.txt','VITE_EXIT.json','UI_CLEANUP.json','CONTAINER_CLEANUP.json','commands.jsonl','ENGINEERING_REPORT-before-results.md']:shutil.copyfile(b/f,e/f)
(e/'environment').mkdir()
for f in (b/'environment').iterdir():
 if f.is_file():shutil.copyfile(f,e/'environment'/f.name)
(e/'execution-helpers').mkdir()
for f in b.glob('*.py'):shutil.copyfile(f,e/'execution-helpers'/f.name)
for f in b.glob('BROWSER_NATIVE_COMMAND*.json'):shutil.copyfile(f,e/'execution-helpers'/f.name)
shutil.copyfile(b/'print-build-inputs.gradle',e/'execution-helpers/print-build-inputs.gradle')
# Keep complete final suite raw fixture bytes, new P0 red evidence and browser attempts.
(e/'evidence').mkdir()
for name in ['final-host','ack-busy','p0-red','p4-worker','browser-01','browser-02','browser-03','browser-04','browser-native','browser-native-02','browser-native-03','browser-native-04','compiled-context','final-a-web-assets','p5-initial-packaging']:
 if (b/'evidence'/name).exists():shutil.copytree(b/'evidence'/name,e/'evidence'/name)
for f in (b/'evidence').iterdir():
 if f.is_file():shutil.copyfile(f,e/'evidence'/f.name)
shutil.copytree(b/'generated-android-original',e/'android-project-original')
proj=b/'apk-source/src-tauri/gen/android';dest=e/'android-project-final'
for f in proj.rglob('*'):
 rel=f.relative_to(proj)
 if f.is_file() and not any(x in ['build','.gradle','jniLibs'] for x in rel.parts) and f.suffix not in ['.apk','.keystore','.jks']:
  (dest/rel).parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(f,dest/rel)
# Package build source has an independent hash binding; binary and key stay local.
writers=[]
for d in Path('/proc').iterdir():
 if d.name.isdigit():
  try:a=(d/'cmdline').read_bytes().split(b'\0')
  except (FileNotFoundError,PermissionError,ProcessLookupError):continue
  if any(x in [b'scripts/ai-workflow.mjs',b'/workspace/r3-governance-source/scripts/ai-workflow.mjs'] for x in a):writers.append({'pid':int(d.name),'argv':[x.decode(errors='replace') for x in a if x]})
(e/'SINGLE_WRITER_OBSERVATION.json').write_text(json.dumps({'observed_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'observed_workflow_processes':writers,'scope':'Current Cloud host observation only; no cross-machine lease claim','publication_checkout_distinct':True},indent=2)+'\n');assert not writers
r={'base_candidate':'82e8b46765042856818f84db20437b0c6af8460d','official_head':'0e8e464c2a6057ec557f315571f3e9e0c80f550f','official_phase':'implementation','official_sequence':23,'counts':{'a_host_suite':{'passed':41,'ignored_helpers':3,'exit':0},'additional_new_cfg_test_ack_busy':{'passed':1,'exit':0},'unique_a_host_cases':42,'native_m2a_m2b_callers':{'passed':12,'exit':0},'frontend':{'passed':23,'exit':0},'linux_browser_real_api_fixture_cases':{'passed':13,'native_fixture_exit':0,'command_exit':0}},'builds':{'arm64_native':0,'a_web_tsc_vite':0,'initial_gradle_tools35':0,'final_gradle_app_library_tools36':0},'negative_feature_mixture':{'actual_exit':101,'expected_compile_guard':True},'apk_inspection':{'four_sdk_tool_actual_exits':[0,0,0,0],'initial_aggregate_exit':1,'correction_from_saved_raw_exit':0,'reason':'minSdkVersion field parse error; raw XML and badging both24'},'deduplication':'P0/P2/P4 partial runs repeat cases in 41-case suite; do not sum them. Native child helpers are not additional independent acceptance cases. 13 browser cases are Linux fixture scenarios, not Android tests. Gradle tasks are not tests.','not_run':['Windows canonical','official repository_verify','official manual_ui','Android device and WebView IPC','Android P0 paths/UID/SELinux/VFS and journal','Android background/back/Activity/process-death journey','cross-platform power-loss durability','legacy unknown-journal recovery'],'not_implemented':['A-specific question adapter','production/real data/import/migration/backup/restore'],'apk':json.loads((b/'evidence/APK_INSPECTION_CORRECTED.json').read_text())|{'commands':'see raw APK_INSPECTION_CORRECTED.json'},'no_apk_upload':True,'workflow_after23_unchanged':True}
(e/'RESULTS.json').write_text(json.dumps(r,indent=2)+'\n');print('evidence path',e,'source files changed',len(source),'bytes',sum(f.stat().st_size for f in e.rglob('*') if f.is_file()))
