"""U2: compare signed vc24 to pinned vc23 evidence and regenerated sources.

The prior binary is not assumed available. Its Drive SHA-256 must be
independently checked against the original signed delivery record.
"""
from pathlib import Path
import re
import subprocess
import sys

old, new = map(Path, sys.argv[1:])
root = Path(__file__).resolve().parents[2]
evidence = (root / 'docs/validation/v15-14b-u1/apk.txt').read_text().splitlines()
assert evidence[0].split()[0] == '540ecb8cb57221bab51c96bae514520c3cf7792c91c1ffa29b02bec1151aeb0b'
assert evidence[1] == '52881636'
credentials = Path('app/src/main/java/com/lifeos/review/v15/core/credentials')
for name in ('TrialBackend', 'TrialPolicy', 'CorePlugin', 'NativeTrial', 'TrialBuild',
             'AndroidCredentialBackend', 'CredentialStore'):
    source = credentials / (name + '.java')
    assert (old/source).read_bytes() == (new/source).read_bytes(), name
for name in ('build.gradle.kts', 'app/build.gradle.kts', 'app/src/main/AndroidManifest.xml',
             'app/src/main/res/xml/backup_rules.xml', 'app/src/main/res/xml/data_extraction_rules.xml'):
    assert (old/name).read_bytes() == (new/name).read_bytes(), name
for project, version, code in ((old, '0.4.4', 23), (new, '0.4.5', 24)):
    assert (project/'app/tauri.properties').read_text().splitlines() == [
        f'tauri.android.versionCode={code}', f'tauri.android.versionName={version}']
trial = (new/credentials/'NativeTrial.java').read_text()
assert all(word in trial for word in ['TrialUpdate.requireUpdate', 'TrialUpdate.restore',
    'verify(state, state.grant)', 'TrialUpdate.resume', 'require(blob != null)'])
assert all(word not in trial for word in ['new TrialPolicy(', 'EditText', 'grant =', 'read(true)'])
apk = new/'app/build/outputs/apk/debug/app-debug.apk'
cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',apk], text=True)
assert re.findall(r'certificate SHA-256 digest: (\w+)', cert) == [evidence[8].split()[-1]]
assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
assert 'Number of signers: 1' in cert
info = subprocess.check_output(['aapt','dump','badging',apk], text=True)
expected = evidence[9].replace("versionCode='23'", "versionCode='24'").replace(
    "versionName='0.4.4'", "versionName='0.4.5'")
assert info.splitlines()[0] == expected
assert [line for line in info.splitlines() if line.startswith(
    ('uses-permission', 'application-label:', 'native-code:'))] == evidence[10:14]
tree = subprocess.check_output(['aapt','dump','xmltree',apk,'AndroidManifest.xml'], text=True)
for key in ['allowBackup','usesCleartextTraffic']:
    assert re.search(r'android:'+key+r'.*0x0$',tree,re.M)
assert not re.search(r'android:(debuggable|testOnly).*0xffffffff|E: profileable|android:sharedUserId',tree)
print('PASS signed vc24 vs vc23 delivery evidence and regenerated sources. Same signer, package, ABI, permissions, storage, backup rules, trial and credential backends.')
