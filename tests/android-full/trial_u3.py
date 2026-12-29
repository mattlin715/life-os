"""U3: compare signed vc25 to pinned vc24 evidence and regenerated sources.

Requires the actual prior package. --sources-only explicitly stops before
checking the new APK and is insufficient for delivery.
"""
from pathlib import Path
import hashlib
import re
import subprocess
import sys

old, new = map(Path, sys.argv[1:3])
assert sys.argv[3:] in ([],["--sources-only"])
root = Path(__file__).resolve().parents[2]
evidence = (root / 'docs/validation/v15-14b-u2/apk.txt').read_text().splitlines()
assert evidence[0].split()[0] == '39ed35247fef394c7914e634a1527104f60d25fbd5e4e93ba981a1e55c5d2b6d'
assert evidence[1] == '52931160'
credentials = Path('app/src/main/java/com/lifeos/review/v15/core/credentials')
for name in ('TrialBackend', 'TrialPolicy', 'TrialBuild',
             'AndroidCredentialBackend', 'CredentialStore'):
    source = credentials / (name + '.java')
    assert (old/source).read_bytes() == (new/source).read_bytes(), name
for name in ('build.gradle.kts', 'app/build.gradle.kts', 'app/src/main/AndroidManifest.xml',
             'app/src/main/res/xml/backup_rules.xml', 'app/src/main/res/xml/data_extraction_rules.xml'):
    assert (old/name).read_bytes() == (new/name).read_bytes(), name
for project, version, code in ((old, '0.4.5', 24), (new, '0.4.6', 25)):
    assert (project/'app/tauri.properties').read_text().splitlines() == [
        f'tauri.android.versionCode={code}', f'tauri.android.versionName={version}']
trial = (new/credentials/'NativeTrial.java').read_text()
assert all(word in trial for word in ['TrialUpdate.requireUpdate', 'TrialUpdate.restore',
    'verify(state, state.grant)', 'TrialUpdate.resume', 'require(blob != null)'])
assert all(word not in trial for word in ['new TrialPolicy(', 'EditText', 'grant =', 'read(true)'])
prior = old/'app/build/outputs/apk/debug/app-debug.apk'
assert prior.stat().st_size == int(evidence[1])
assert hashlib.sha256(prior.read_bytes()).hexdigest() == evidence[0].split()[0]
cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',prior], text=True)
assert re.findall(r'certificate SHA-256 digest: (\w+)', cert) == [evidence[8].split()[-1]]
for name in ('NativeTrial.java', 'CorePlugin.java', 'TrialUpdate.java'):
    assert (new/credentials/name).read_bytes() == (root/'src-tauri/android-full'/name).read_bytes()
for name, start, end in [('NativeTrial.java','    synchronized String readiness()', '    synchronized void check('),
                         ('CorePlugin.java','                if ("readiness".equals(action))', '                if ("status".equals(action))')]:
    updated = (new/credentials/name).read_text()
    if name == 'NativeTrial.java':
        updated = updated.replace('        TrialUpdate.settle(s, activeId, reservation);',
            '        require(s.installation.equals(activeId) && s.pending && s.used == reservation);\n        s.pending = false;')
    assert updated[:updated.index(start)] + updated[updated.index(end):] == (old/credentials/name).read_text()
if sys.argv[3:]:
    print('PASS original vc24 APK digest, size and signer. Generated vc25 sources only, no vc25 package verified.')
    sys.exit(0)
apk = new/'app/build/outputs/apk/debug/app-debug.apk'
cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',apk], text=True)
assert re.findall(r'certificate SHA-256 digest: (\w+)', cert) == [evidence[8].split()[-1]]
assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
assert 'Number of signers: 1' in cert
info = subprocess.check_output(['aapt','dump','badging',apk], text=True)
expected = evidence[9].replace("versionCode='24'", "versionCode='25'").replace(
    "versionName='0.4.5'", "versionName='0.4.6'")
assert info.splitlines()[0] == expected
assert [line for line in info.splitlines() if line.startswith(
    ('uses-permission', 'application-label:', 'native-code:'))] == evidence[10:14]
tree = subprocess.check_output(['aapt','dump','xmltree',apk,'AndroidManifest.xml'], text=True)
for key in ['allowBackup','usesCleartextTraffic']:
    assert re.search(r'android:'+key+r'.*0x0$',tree,re.M)
assert not re.search(r'android:(debuggable|testOnly).*0xffffffff|E: profileable|android:sharedUserId',tree)
print('PASS signed vc25 vs vc24 delivery evidence and regenerated sources. Same signer, package, ABI, permissions, storage, backup rules, trial and credential backends.')
