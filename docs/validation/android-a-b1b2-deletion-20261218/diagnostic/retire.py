from pathlib import Path
import os,shutil,json,gzip,hashlib
w=Path(__file__).parent
h=lambda p:hashlib.file_digest(p.open("rb"),"sha256").hexdigest()
meta=json.loads((w/'evidence/APK_INSPECTION.json').read_text())
build=w/'apk-source/src-tauri/gen/android/app/build'
assert meta['status']=='passed' and any(h(x)==meta['apk_sha256'] for x in (w/'artifacts').glob('*.apk'))
rows={str(f.relative_to(build)):h(f) for f in build.rglob('*') if f.is_file()}
(w/'evidence/packaging-cache.json').write_text(json.dumps(rows,indent=2))
shutil.rmtree(build)
lib=w/'native-symbols/liblife_os_lib.so'
out=lib.with_suffix('.so.gz')
before=h(lib)
with gzip.open(out,'xb',compresslevel=2) as f,lib.open('rb') as src:shutil.copyfileobj(src,f)
with gzip.open(out,'rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==before
(w/'evidence/symbol-custody.json').write_text(json.dumps(dict(original=before,gzip=h(out),verified=True)))
lib.unlink()
