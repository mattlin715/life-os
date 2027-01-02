"""Verify merged AndroidManifest.xml and Tauri config for Life OS Lab."""
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = '{http://schemas.android.com/apk/res/android}'
root_dir = Path(__file__).resolve().parents[2]
manifest_path = Path(sys.argv[1])
expected_version_name = sys.argv[2] if len(sys.argv) > 2 else '0.5.0'
expected_version_code = sys.argv[3] if len(sys.argv) > 3 else '1'

app_id = 'com.lifeos.review.v15.lab'
tree = ET.parse(manifest_path).getroot()
assert tree.attrib['package'] == app_id, tree.attrib['package']
assert tree.attrib[NS + 'versionName'] == expected_version_name, tree.attrib[NS + 'versionName']
assert tree.attrib[NS + 'versionCode'] == expected_version_code, tree.attrib[NS + 'versionCode']
assert (NS + 'sharedUserId') not in tree.attrib

perms = {el.attrib[NS + 'name'] for el in tree.findall('uses-permission')}
assert 'android.permission.INTERNET' in perms, perms
assert perms <= {'android.permission.INTERNET', app_id + '.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'}, perms

app = tree.find('application')
assert app is not None
assert app.attrib.get(NS + 'allowBackup') == 'false', app.attrib
assert app.attrib.get(NS + 'usesCleartextTraffic') == 'false', app.attrib
assert app.attrib.get(NS + 'debuggable', 'false') == 'false', app.attrib
assert app.attrib.get(NS + 'testOnly', 'false') == 'false', app.attrib
for provider in app.findall('provider'):
    assert provider.attrib.get(NS + 'exported') == 'false', provider.attrib
    assert provider.attrib.get(NS + 'name') == 'androidx.startup.InitializationProvider', provider.attrib
    assert provider.attrib.get(NS + 'authorities') == app_id + '.androidx-startup', provider.attrib
for node in app:
    if node.attrib.get(NS + 'exported') == 'true':
        assert node.attrib.get(NS + 'name') == app_id + '.MainActivity' or node.attrib.get(NS + 'permission') == 'android.permission.DUMP', node.attrib
        assert not node.findall('intent-filter/data'), node.attrib

cfg = json.loads((root_dir / 'src-tauri/tauri.android-lab.conf.json').read_text(encoding='utf-8'))
assert cfg['identifier'] == app_id
assert cfg['productName'] == 'Life OS Lab'
assert all(w.get('devtools') is False for w in cfg['app']['windows'])
assert cfg['app']['security']['capabilities'] == ['v15-lab']
cap = json.loads((root_dir / 'src-tauri/capabilities/v15-lab.json').read_text(encoding='utf-8'))
assert cap['permissions'] == []

print(f'Lab {expected_version_name} vc{expected_version_code} merged manifest, non-debuggable, no-backup, INTERNET-only (+ signature-level dynamic receiver perm), providers, exported components, and zero WebView permissions verified')
