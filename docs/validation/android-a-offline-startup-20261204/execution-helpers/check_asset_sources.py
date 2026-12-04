from pathlib import Path
import hashlib,json,sys
b=Path('/workspace/a-android-offline-20261204');old=Path('/workspace/a-android-f1-20261203/apk-source/dist');new=b/'apk-source/dist';h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
expected={str(p.relative_to(old)):h(p) for p in old.rglob('*') if p.is_file()}
mismatch=[{'path':f,'expected':v,'actual':h(new/f) if(new/f).exists() else None} for f,v in expected.items() if not(new/f).exists() or h(new/f)!=v]
print(json.dumps({'expected_reviewed_web_candidate':'783edbe009944ff079a944ac4be8b52456629b4c','files':len(expected),'mismatches':mismatch,'status':'passed' if not mismatch else 'failed'},indent=2))
sys.exit(bool(mismatch))
