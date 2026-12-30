"""Compare final vc25 with vc24's pinned signed-package report and generated projects.

This is a second, independent check after the original binary comparison.
It does not claim to open the previous binary or inspect a phone.
"""
from pathlib import Path
import re
import subprocess
import sys

before, after = map(Path, sys.argv[1:])
root = Path(__file__).resolve().parents[3]
report = subprocess.check_output([
    'git', '-C', root, 'show',
    'ed70fc61318c5027237e52400e04b11adb29c805:docs/validation/v15-14b-u2/apk.txt'
], text=True).splitlines()
assert report[0].split()[0] == '39ed35247fef394c7914e634a1527104f60d25fbd5e4e93ba981a1e55c5d2b6d'
assert report[1] == '52931160'
assert report[8].split()[-1] == 'e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e'
base = Path('app/src/main')
java = base/'java/com/lifeos/review/v15/core/credentials'
files = [Path('build.gradle.kts'), Path('app/build.gradle.kts'), base/'AndroidManifest.xml',
         base/'res/xml/backup_rules.xml', base/'res/xml/data_extraction_rules.xml']
files.extend(java/(name+'.java') for name in (
    'TrialBackend', 'TrialPolicy', 'TrialBuild', 'AndroidCredentialBackend', 'CredentialStore'))
for path in files:
    assert (before/path).read_bytes() == (after/path).read_bytes(), path
for path in ('NativeTrial.java', 'CorePlugin.java', 'TrialUpdate.java'):
    assert (after/java/path).read_bytes() == (root/'src-tauri/android-full'/path).read_bytes()
for path, first, last in (
    ('NativeTrial.java', '    synchronized String readiness()', '    synchronized void check('),
    ('CorePlugin.java', '                if ("readiness".equals(action))', '                if ("status".equals(action))')
):
    newer = (after/java/path).read_text()
    if path == 'NativeTrial.java':
        newer = newer.replace('        TrialUpdate.settle(s, activeId, reservation);',
            '        require(s.installation.equals(activeId) && s.pending && s.used == reservation);\n        s.pending = false;')
    assert newer[:newer.index(first)] + newer[newer.index(last):] == (before/java/path).read_text()
for project, code, name in ((before,24,'0.4.5'), (after,25,'0.4.6')):
    assert (project/'app/tauri.properties').read_text().splitlines() == [
        f'tauri.android.versionCode={code}',f'tauri.android.versionName={name}']
print('PASS generated continuity, including grant, credential and backup stores')
apk = after/'app/build/outputs/apk/debug/app-debug.apk'
cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',apk],text=True)
assert re.findall(r'certificate SHA-256 digest: (\w+)',cert) == [report[8].split()[-1]]
assert 'Number of signers: 1' in cert
assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
package = subprocess.check_output(['aapt','dump','badging',apk],text=True).splitlines()
assert package[0] == report[9].replace("versionCode='24'", "versionCode='25'").replace(
    "versionName='0.4.5'", "versionName='0.4.6'")
assert [x for x in package if x.startswith(('uses-permission','application-label:','native-code:'))] == report[10:14]
tree = subprocess.check_output(['aapt','dump','xmltree',apk,'AndroidManifest.xml'],text=True)
for key in ['allowBackup','usesCleartextTraffic']:
    assert re.search(r'android:'+key+r'.*0x0$',tree,re.M)
assert not re.search(r'android:(debuggable|testOnly).*0xffffffff|E: profileable|android:sharedUserId',tree)
print('PASS final signed vc25 vs pinned vc24 report, same certificate, ID, ARM64 and permissions')
