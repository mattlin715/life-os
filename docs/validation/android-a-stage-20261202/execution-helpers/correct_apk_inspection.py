from pathlib import Path
import json,hashlib
b=Path('/workspace/a-android-stage-20261202');p=b/'evidence/APK_INSPECTION_ORIGINAL_MINSDK_PARSE_ERROR.json';r=json.loads(p.read_bytes())
assert r['assertions']['all_inspection_commands_exit0']
assert "minSdkVersion:'24'" in r['commands'][0]['stdout'].splitlines()
assert 'minSdkVersion(0x0101020c)=24' in r['commands'][1]['stdout']
r['assertions']['actual_min24']=True;r['status']='passed';r['correction']={'original_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'reason':'aapt2 emits minSdkVersion rather than sdkVersion; original aggregate inspection exit1 was parser error. Both saved badging and xmltree prove24. SDK commands were all exit0. No rebuild or inspection rerun.','performed_from_saved_raw_only':True}
assert all(r['assertions'].values());(b/'evidence/APK_INSPECTION_CORRECTED.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps({'apk_sha256':r['apk_sha256'],'assertions':r['assertions'],'correction':r['correction']},indent=2))
