"""U1 checks against the actual signed vc22 APK and prepared Gradle projects."""
from pathlib import Path
import hashlib
import re
import subprocess
import sys

old, new = map(Path,sys.argv[1:])
path = Path('app/build/outputs/apk/debug/app-debug.apk')
sources = Path('app/src/main/java/com/lifeos/review/v15/core/credentials')
signer = 'e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e'
assert hashlib.sha256((old/path).read_bytes()).hexdigest() == 'd7dbc90bf4e947fdba861e7917e1a95412f235285ed9728890f08a770a4de7e1'
for name in ['TrialBackend.java','TrialPolicy.java','CorePlugin.java','AndroidCredentialBackend.java','CredentialStore.java']:
    assert (old/sources/name).read_bytes()==(new/sources/name).read_bytes(),name
trial = (new/sources/'NativeTrial.java').read_text()
assert all(word in trial for word in ['TrialUpdate.requireUpdate','TrialUpdate.restore','verify(state, state.grant)','TrialUpdate.resume','require(blob != null)'])
assert all(word not in trial for word in ['new TrialPolicy(', 'EditText', 'grant =', 'read(true)'])
def package_info(project, version, code):
    apk = project/path
    cert = subprocess.check_output(['apksigner','verify','--verbose','--print-certs',apk],text=True)
    assert re.findall(r'certificate SHA-256 digest: (\w+)',cert)==[signer]
    assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
    info = subprocess.check_output(['aapt','dump','badging',apk],text=True)
    assert info.startswith(f"package: name='com.lifeos.review.v15.core' versionCode='{code}' versionName='{version}' ")
    assert "native-code: 'arm64-v8a'\n" in info
    tree = subprocess.check_output(['aapt','dump','xmltree',apk,'AndroidManifest.xml'],text=True)
    for key in ['allowBackup','usesCleartextTraffic']:
        assert re.search(r'android:'+key+r'.*0x0$',tree,re.M)
    assert not re.search(r'android:(debuggable|testOnly).*0xffffffff|E: profileable|android:sharedUserId',tree)
    return sorted(line for line in info.splitlines() if line.startswith(('uses-permission','sdkVersion','targetSdkVersion','native-code')))
assert package_info(old,'0.4.3',22) == package_info(new,'0.4.4',23)
print('PASS signed vc22 -> vc23 package, original signer, ABI, SDK, permissions, unchanged credential and trial backends, original policy, no fresh grant UI')
