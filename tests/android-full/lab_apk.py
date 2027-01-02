"""Static checks of a signed Life OS Lab release APK. Run after manifest_lab.py, apksigner and assets.mjs."""
from pathlib import Path
import hashlib
import sys
from zipfile import ZipFile

if len(sys.argv) != 5:
    raise SystemExit("Usage: lab_apk.py <project_dir> <apk_path> <signer_sha256> <version_name>")

project = Path(sys.argv[1])
apk_path = Path(sys.argv[2])
signer_sha256 = sys.argv[3]
version_name = sys.argv[4]

if len(signer_sha256) != 64 or not all(c in "0123456789abcdef" for c in signer_sha256):
    raise SystemExit("signer_sha256 must be lowercase 64-hex")

root = Path(__file__).resolve().parents[2]
src = root / 'src-tauri/android-lab'
generated = project / 'app/src/main/java/com/lifeos/review/v15/lab/credentials'
for name in ('LabPolicy.java', 'NativeLab.java'):
    assert (src / name).read_bytes() == (generated / name).read_bytes(), name

lab_build = (generated / 'LabBuild.java').read_text(encoding='utf-8')
assert 'static final boolean ENABLED = true;' in lab_build, 'LabBuild.ENABLED must be true'
assert f'static final String SIGNER_SHA256 = "{signer_sha256}";' in lab_build, 'LabBuild signer mismatch'

gradle_text = (project / 'app/build.gradle.kts').read_text(encoding='utf-8')
assert 'isDebuggable = false' in gradle_text, 'isDebuggable = false missing'
assert 'isJniDebuggable = false' in gradle_text, 'isJniDebuggable = false missing'
assert 'isMinifyEnabled = false' in gradle_text, 'isMinifyEnabled = false missing'

with ZipFile(apk_path) as apk:
    assert apk.testzip() is None, 'Corrupted APK zip entry'
    names = apk.namelist()
    assert len(names) == len(set(names)), 'Duplicate entries in APK'
    assert not any(n.lower().endswith(('.pem', '.jks', '.key', '.keystore', '.p12', '.db')) for n in names), 'Forbidden file in APK'
    assert [n for n in names if n.endswith('.so')] == ['lib/arm64-v8a/liblife_os_lib.so'], 'APK must contain only arm64-v8a liblife_os_lib.so'

    dex = b''.join(apk.read(n) for n in names if n.endswith('.dex'))
    for marker in [
        b'lifeos-v15-lab-usage-v1',
        b'v15-lab-usage-v1.enc',
        b'lifeos-v15-lab-api-wrap-v1',
        b'v15-lab-api-key-v1.enc',
        b'NativeLab;',
        b'LabPolicy;',
        b'LabBuild;',
        b'copySensitive',
        b'nativeLease',
        signer_sha256.encode('ascii'),
    ]:
        assert marker in dex, f'Missing DEX marker: {marker!r}'
    for forbidden in [
        b'v15-core-trial-vc22',
        b'v15-core-api-key-v1.enc',
        b'NativeTrial;',
    ]:
        assert forbidden not in dex, f'Forbidden Core DEX marker leaked: {forbidden!r}'

    so = apk.read('lib/arm64-v8a/liblife_os_lib.so')
    for marker in [
        b'v15-lab-15004-synthetic.db',
        b'com.lifeos.review.v15.lab',
        b'gemini-3.1-flash-lite:generateContent',
        b'responseJsonSchema',
        b'core_output_capacity',
        version_name.encode('utf-8'),
    ]:
        assert marker in so, f'Missing .so marker: {marker!r}'
    for forbidden in [
        b'note_quotes',
        b'core_dialogue_notes',
        b'v15-core-15004-synthetic.db',
    ]:
        assert forbidden not in so, f'Forbidden .so marker found: {forbidden!r}'

    print('SO SHA-256', hashlib.sha256(so).hexdigest())
    print('PASS Lab APK static verification')
