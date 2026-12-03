from pathlib import Path
import hashlib,json,shutil,subprocess,os
b=Path('/workspace/a-android-f1-20261203');old=Path('/workspace/a-android-stage-20261202');s=Path('/workspace/r3-governance-source');m=b/'apk-source';h=lambda p:hashlib.file_digest(p.open('rb'),'sha256').hexdigest();manifest=json.loads((b/'APK_BUILD_SOURCE_HASHES.json').read_bytes());mismatch=[f for f,v in manifest.items() if not (s/f).exists() or h(s/f)!=v];assert not mismatch,mismatch
catalog=json.loads((b/'MIRROR_SOURCE_HASHES.json').read_text())
generated={'src-tauri/gen/schemas/acl-manifests.json','src-tauri/gen/schemas/capabilities.json'}
assert all(h(s/f)==v for f,v in catalog.items())
assert {f for f,v in catalog.items() if h(m/f)!=v}==generated
assert all(h(m/f)==v for f,v in catalog.items() if f not in generated)
for label,root in [('generated-schemas-before',s),('generated-schemas-after',m)]:
    dest=b/'evidence'/label;dest.mkdir(exist_ok=True)
    for f in sorted(generated):shutil.copyfile(root/f,dest/Path(f).name)
cap=json.loads((m/'src-tauri/gen/schemas/capabilities.json').read_text());assert cap['v15-understanding-a']['permissions']==[]
config=json.loads((m/'src-tauri/tauri.android-a.conf.json').read_text());assert config['app']['security']['capabilities']==['v15-understanding-a']

old_inspect=json.loads((old/'evidence/APK_INSPECTION_CORRECTED.json').read_text());new_inspect=json.loads((b/'evidence/APK_INSPECTION.json').read_text());assert new_inspect['status']=='passed';assert h(Path(old_inspect['apk_path']))==old_inspect['apk_sha256'];assert h(old/'apk-source/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so')==old_inspect['library_sha256'];assert old_inspect['apk_sha256']!=new_inspect['apk_sha256'];assert old_inspect['library_sha256']!=new_inspect['library_sha256']
ctx=b/'evidence/compiled-context';ctx.mkdir();dep=old/'android-target/aarch64-linux-android/debug/liblife_os_lib.d';shutil.copyfile(dep,ctx/dep.name);assert str(m/'src-tauri/src/android_v15_a.rs') in dep.read_text();assert 'a_f1_host_tests.rs' not in dep.read_text();assert 'a_f1_api_tests.rs' not in dep.read_text()
for d in (old/'android-target/aarch64-linux-android/debug/build').glob('life-os-*/out/tauri-codegen-assets'):
 if str(d) in dep.read_text():shutil.copytree(d,ctx/'tauri-codegen-assets');break
for f in (old/'android-target/aarch64-linux-android/debug/.fingerprint').glob('life-os-*/lib-life_os_lib.json'):
 if json.loads(f.read_text())['features']=='["android-v15-understanding-a"]':shutil.copyfile(f,ctx/(f.parent.name+'.json'))
shutil.copytree(s/'dist',b/'evidence/web-assets');bundles={str(p.relative_to(s/'dist')):h(p) for p in (s/'dist').rglob('*') if p.is_file()};assert any('a-draft-controls' in p.read_text() for p in (s/'dist/assets').glob('AndroidAApp-*.js'));assert any('.a-draft-controls' in p.read_text() for p in (s/'dist/assets').glob('AndroidAApp-*.css'))
for text in ['fixture_shutdown','127.0.0.1:3012','A_BRIDGE_REPLY']:
 assert all(text not in p.read_text() for p in (s/'dist/assets').glob('*.js'))
record={'candidate_base':'3ae23087ee3fd9f6d06117a52e34abcbe29a31bd','build_manifest_all_match_official_and_mirror':True,'non_generated_catalog_all_match_official':True,'two_generated_metadata_outputs_recorded_separately':True,'new_web_assets':bundles,'old_apk_sha256':old_inspect['apk_sha256'],'new_apk_sha256':new_inspect['apk_sha256'],'old_native_sha256':old_inspect['library_sha256'],'new_native_sha256':new_inspect['library_sha256'],'old_original_apk_and_jni_library_preserved':True,'new_apk_contains_exact_new_native_bytes':True,'compiled_non_test_A_feature':True,'test_transport_absent_from_web_bundles':True,'device_and_upload':'not_run; no device or APK destination provided'};(b/'ARTIFACT_SOURCE_BINDING.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record,indent=2))
