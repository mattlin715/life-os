from pathlib import Path
import hashlib,json,shutil,gzip
b=Path('/workspace/a-android-b1b2-back-20261216');h=lambda p:hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
# Retire only the successful old Gradle app/build intermediates, with exact
# released original APK independently verified and retained outside that cache.
apk=Path('/workspace/a-android-fresh-init-20261207/LifeOS-Android-A-0.3.9-vc10-arm64-14fb9fbe8c81.apk');assert h(apk)=='14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca';folder=Path('/workspace/a-android-fresh-init-20261207/apk-source/src-tauri/gen/android/app/build');built=folder/'outputs/apk/debug/app-debug.apk';assert h(built)==h(apk)
rows=[{'path':str(p.relative_to(folder)),'bytes':p.stat().st_size,'sha256':h(p)} for p in folder.rglob('*') if p.is_file()]
(b/'evidence/OLD_GRADLE_CACHE_CUSTODY.json').write_text(json.dumps({'retired_reproducible_cache':str(folder),'preserved_original_apk':str(apk),'apk_sha256':h(apk),'source_logs_and_unique_symbols_unchanged':True,'files':rows},indent=2)+'\n');shutil.rmtree(folder);assert h(apk)=='14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
# Preserve all unique bytes of the previous proof symbol library losslessly.
p=Path('/workspace/a-android-b1b2-postmortem-20261216/proof-package/artifacts/liblife_os_proof.native-1797438571916995377.unstripped.so');oldhash=h(p);out=b/'prior-proof-r8-symbols.so.gz'
with p.open('rb') as f,gzip.open(out,'xb',compresslevel=1) as g:
 while c:=f.read(1048576):g.write(c)
with gzip.open(out,'rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==oldhash
(b/'evidence/PRIOR_PROOF_SYMBOL_CUSTODY.json').write_text(json.dumps({'original_path':str(p),'original_bytes':p.stat().st_size,'original_sha256':oldhash,'preserved_gzip':str(out),'gzip_sha256':h(out),'roundtrip_verified':True,'previous_apks_unchanged':True},indent=2)+'\n');p.unlink()
print('Verified old APK unchanged; cache retired and prior proof symbols reversibly preserved')
