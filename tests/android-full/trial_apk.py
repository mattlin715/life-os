"""Static checks of the signed 14B package. Run after manifest.py, apksigner and assets.mjs."""
from pathlib import Path
import hashlib
import re
import sys
from zipfile import ZipFile

project = Path(sys.argv[1])
root = Path(__file__).resolve().parents[2]
src = root / 'src-tauri/android-full'
generated = project / 'app/src/main/java/com/lifeos/review/v15/core/credentials'
for name in ('TrialPolicy.java', 'TrialUpdate.java', 'NativeTrial.java', 'CorePlugin.java'):
    assert (src / name).read_bytes() == (generated / name).read_bytes(), name
assert 'static final boolean ENABLED = true;' in (generated / 'TrialBuild.java').read_text()
assert 'isDebuggable = false' in (project / 'app/build.gradle.kts').read_text()
assert 'isJniDebuggable = false' in (project / 'app/build.gradle.kts').read_text()
policy = (src / 'TrialPolicy.java').read_text()
issuer = re.search(r'String ISSUER = "([^"]+)";', policy)[1].encode()
with ZipFile(project / 'app/build/outputs/apk/debug/app-debug.apk') as apk:
    assert not apk.testzip()
    assert len(apk.namelist()) == len(set(apk.namelist()))
    assert not any(n.lower().endswith(('.pem','.jks','.key','.keystore','.p12','.db')) for n in apk.namelist())
    assert [n for n in apk.namelist() if n.endswith('.so')] == ['lib/arm64-v8a/liblife_os_lib.so']
    dex = b''.join(apk.read(n) for n in apk.namelist() if n.endswith('.dex'))
    for value in [issuer, b'lifeos-v15-core-trial-vc22', b'v15-core-trial-vc22.enc',
                  b'lifeos-v15-core-api-wrap-v1', b'v15-core-api-key-v1.enc',
                  b'NativeTrial;', b'TrialUpdate;', b'lifeos-14b-vc22-15004|', b'0.4.8', b'TrialPolicy;', b'nativeLease', b'readiness', b'exhausted', b'pending', b'expired', b'reserve', b'success',
                  b'e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e']:
        assert value in dex, value
    so = apk.read('lib/arm64-v8a/liblife_os_lib.so')
    assert b'note_quotes' not in so and b'core_dialogue_notes' not in so
    for marker in [b'core_trial_closed', b'core_comparison_disabled', b'v15-core-15004-synthetic.db',
                   b'gemini-3.1-flash-lite:generateContent', b'0.4.8', b'core_output_capacity', b'core_dialogue_sources', b'core_dialogue_format', b'core_reply_citation', b'core_reply_format', b'core_reply_envelope', b'core.single.zh-Hant.3', b'suggestions', b'responseJsonSchema']:
        assert marker in so, marker
    print('Trial APK: ZIP integrity, ARM64 only, distinct credential and trial stores, issuer and signer pins, native gates and model endpoint present')
    print('SO SHA-256', hashlib.sha256(so).hexdigest())
