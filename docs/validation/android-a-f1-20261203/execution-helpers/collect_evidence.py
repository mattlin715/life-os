from pathlib import Path
import shutil,json,subprocess,hashlib,os
b=Path('/workspace/a-android-f1-20261203');s=Path('/workspace/r3-governance-source');p=Path('/workspace/a-android-publish-20261202');e=p/'docs/validation/android-a-f1-20261203';env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'};assert not e.exists();assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=p,text=True).strip()=='3ae23087ee3fd9f6d06117a52e34abcbe29a31bd';assert not subprocess.check_output(['git','status','--porcelain'],cwd=p,env=env).strip();e.mkdir(parents=True)
source=json.loads((b/'SOURCE_HASHES.json').read_text())
for f,h in source.items():
 assert hashlib.sha256((s/f).read_bytes()).hexdigest()==h;(p/f).parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(s/f,p/f)
subprocess.run(['git','add','--',*source],cwd=p,check=True);(e/'PRODUCT_DIFF.patch').write_bytes(subprocess.check_output(['git','diff','--cached','--binary'],cwd=p));(e/'PRODUCT_FILES.tsv').write_bytes(subprocess.check_output(['git','diff','--cached','--name-status'],cwd=p))
for folder in ['logs','evidence','before','after']:shutil.copytree(b/folder,e/folder)
for f in b.glob('*.json'):shutil.copyfile(f,e/f.name)
for f in ['AUTHORIZATION.md','commands.jsonl','VITE_PID.txt']:shutil.copyfile(b/f,e/f)
helpers=e/'execution-helpers';helpers.mkdir()
for f in b.glob('*.py'):shutil.copyfile(f,helpers/f.name)
for f in b.glob('*.mjs'):shutil.copyfile(f,helpers/f.name)
shutil.copyfile(b/'print-build-inputs.gradle',helpers/'print-build-inputs.gradle')
# Source inputs only, no generated .gitignore or APK/library/key binary copied.
proj=b/'apk-source/src-tauri/gen/android'
for f in ['build.gradle.kts','settings.gradle','gradle.properties','gradle/wrapper/gradle-wrapper.properties','app/build.gradle.kts','app/tauri.build.gradle.kts','tauri.settings.gradle','app/src/main/AndroidManifest.xml','app/src/main/java/com/lifeos/review/v15/a/MainActivity.kt','app/src/main/res/xml/backup_rules.xml','app/src/main/res/xml/data_extraction_rules.xml']:
 d=e/'android-build-inputs'/f;d.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(proj/f,d)
records=[]
for f in sorted((e/'logs').glob('*.json')):
 if '.source-' not in f.name:
  r=json.loads(f.read_text())
  if 'exit_code' in r:records.append(r)
(e/'COMMAND_RESULTS.json').write_text(json.dumps(records,indent=2)+'\n')
red=json.loads((b/'evidence/red-browser/RESULTS.json').read_text());green=json.loads((b/'evidence/green-browser/RESULTS.json').read_text());journey=json.loads((b/'evidence/journey-browser/RESULTS.json').read_text());apk=json.loads((b/'evidence/APK_INSPECTION.json').read_text());r={'base':'3ae23087ee3fd9f6d06117a52e34abcbe29a31bd','repair':'A-ANDROID-F1','red':{'command_exit':1,'native_fixture_exit':red['native_exit'],'scenario_failures':7,'success_scenarios_with_unsaved_edit_loss':sum(x.get('unsaved_edit_lost_on_success',False) for x in red['cases'])},'green':{'command_exit':0,'native_fixture_exit':green['native_exit'],'cases':len(green['cases']),'all_locked':all(not x['unlocked_controls'] and not x['draft_changed_while_saving'] for x in green['cases']),'all_sent_requests_exact':all(x['request_matches'] for x in green['cases'])},'frontend':{'flow':16,'draft':6,'view':2,'total':24,'exit':0},'journey_regression':{'cases':13,'exit':0,'native_fixture_exit':journey['native_exit']},'native_test_suite':'not_run; Rust/data-layer bytes unchanged, only existing stdin fixture used','native_build':{'initial_wrapper_exit':1,'reason':'incorrect packaging output path after successful Cargo build','corrected_wrapper_exit':0},'apk_build':{'initial_wrapper_exit':1,'reason':'copied gradlew lacked executable mode; no Gradle build ran','corrected_exit':0},'apk':{'sha256':apk['apk_sha256'],'native_sha256':apk['library_sha256'],'bytes':apk['apk_size_bytes'],'inspection_status':apk['status'],'sdk_inspection_commands_exits':[x['exit'] for x in apk['commands']]},'binding':json.loads((b/'ARTIFACT_SOURCE_BINDING.json').read_text()),'official_status':'implementation','official_sequence':23,'workflow_registered_again':False,'not_run':['Windows canonical','Android device/IPC/lifecycle','legacy unknown-journal recovery'],'not_authorized':['APK upload without a concrete destination','mission/phase mutation','ADR acceptance','merge/release']};assert r['green']['cases']==7 and r['green']['all_locked'] and r['green']['all_sent_requests_exact'];assert r['journey_regression']['cases']==13;(e/'RESULTS.json').write_text(json.dumps(r,indent=2)+'\n');print('new evidence files',sum(1 for f in e.rglob('*') if f.is_file()),'bytes',sum(f.stat().st_size for f in e.rglob('*') if f.is_file()))
