"""U5: compare signed vc27 to pinned vc26 evidence and regenerated sources.

Compare the previous generated project, pinned signed receipt and verified
Drive digest. When the original binary is present verify it independently.
--sources-only cannot establish the update identity of the new APK.
"""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys

old, new = map(Path, sys.argv[1:3])
assert sys.argv[3:] in ([],["--sources-only"])
root = Path(__file__).resolve().parents[2]
evidence = (root / 'docs/validation/v15-14b-u4/apk.txt').read_text().splitlines()
assert evidence[0].split()[0] == 'bfd79ad66f7a4e719a4f30e21a4ff64fc47e94a072c3a858eeb86d4fe8147dc5'
assert evidence[1] == '53350192'
credentials = Path('app/src/main/java/com/lifeos/review/v15/core/credentials')
for name in ('TrialBackend', 'TrialPolicy', 'TrialBuild',
             'AndroidCredentialBackend', 'CredentialStore'):
    source = credentials / (name + '.java')
    assert (old/source).read_bytes() == (new/source).read_bytes(), name
for name in ('build.gradle.kts', 'app/build.gradle.kts', 'app/src/main/AndroidManifest.xml',
             'app/src/main/res/xml/backup_rules.xml', 'app/src/main/res/xml/data_extraction_rules.xml'):
    assert (old/name).read_bytes() == (new/name).read_bytes(), name
for project, version, code in ((old, '0.4.7', 26), (new, '0.4.8', 27)):
    assert (project/'app/tauri.properties').read_text().splitlines() == [
        f'tauri.android.versionCode={code}', f'tauri.android.versionName={version}']
trial = (new/credentials/'NativeTrial.java').read_text()
assert all(word in trial for word in ['TrialUpdate.requireUpdate', 'TrialUpdate.restore',
    'verify(state, state.grant)', 'TrialUpdate.resume', 'require(blob != null)'])
assert all(word not in trial for word in ['new TrialPolicy(', 'EditText', 'grant =', 'read(true)'])
prior = old/'app/build/outputs/apk/debug/app-debug.apk'
assert evidence[8].endswith("e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e")
assert evidence[3].endswith("true") and evidence[7] == "Number of signers: 1"
metadata = json.loads((root / "docs/validation/v15-14b-u5/vc26-metadata.json").read_text())
assert metadata["sha256"] == evidence[0].split()[0]
assert int(metadata["size"]) == int(evidence[1])
assert metadata["file"] == (root / "docs/validation/v15-14b-u4/delivery.txt").read_text().splitlines()[0]
assert metadata["role"] == "owner" and metadata["shared"] is False
if prior.exists():
    assert prior.stat().st_size == int(evidence[1])
    assert hashlib.sha256(prior.read_bytes()).hexdigest() == evidence[0].split()[0]
    cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',prior], text=True)
    assert re.findall(r'certificate SHA-256 digest: (\w+)', cert) == [evidence[8].split()[-1]]
    print('PASS actual vc26 signed binary')
else:
    print('vc26 verified by Drive digest and pinned signer report. No fresh binary inspection.')
for name in ('NativeTrial.java', 'CorePlugin.java', 'TrialUpdate.java'):
    assert (new/credentials/name).read_bytes() == (root/'src-tauri/android-full'/name).read_bytes()
for name in ('NativeTrial.java', 'CorePlugin.java'):
    assert (old/credentials/name).read_bytes() == (new/credentials/name).read_bytes()
prior_update = (old/credentials/'TrialUpdate.java').read_text()
assert prior_update.replace('U4 resumes','U5 resumes').replace('by vc25','by vc26').replace(
    'version == 26','version == 27').replace('0.4.7','0.4.8') == (new/credentials/'TrialUpdate.java').read_text()
if sys.argv[3:]:
    print('PASS pinned vc26 APK evidence. Generated vc27 sources only, no vc27 package verified.')
    sys.exit(0)
apk = new/'app/build/outputs/apk/debug/app-debug.apk'
cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',apk], text=True)
assert re.findall(r'certificate SHA-256 digest: (\w+)', cert) == [evidence[8].split()[-1]]
assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
assert 'Number of signers: 1' in cert
info = subprocess.check_output(['aapt','dump','badging',apk], text=True)
expected = evidence[9].replace("versionCode='26'", "versionCode='27'").replace(
    "versionName='0.4.7'", "versionName='0.4.8'")
assert info.splitlines()[0] == expected
assert [line for line in info.splitlines() if line.startswith(
    ('uses-permission', 'application-label:', 'native-code:'))] == evidence[10:14]
tree = subprocess.check_output(['aapt','dump','xmltree',apk,'AndroidManifest.xml'], text=True)
for key in ['allowBackup','usesCleartextTraffic']:
    assert re.search(r'android:'+key+r'.*0x0$',tree,re.M)
assert not re.search(r'android:(debuggable|testOnly).*0xffffffff|E: profileable|android:sharedUserId',tree)
print('PASS signed vc27 vs vc26 delivery evidence and regenerated sources. Same signer, package, ABI, permissions, storage, backup rules, trial and credential backends.')
