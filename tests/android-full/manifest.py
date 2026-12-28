"""Check merged Android identity and permission surface. Does not inspect a device."""
from pathlib import Path
import json
import sys
from xml.etree import ElementTree

app_id='com.lifeos.review.v15.core'
root=Path(__file__).resolve().parents[2]
config=json.loads((root/'src-tauri/tauri.android-full.conf.json').read_text())
assert ('json!("'+config["version"]+'")') in (root/"src-tauri/src/full_portability.rs").read_text(), "export version drift"
acl=json.loads((root/'src-tauri/capabilities/v15-core.json').read_text())
assert acl['permissions']==[] and acl['windows']==['main'] and 'remote' not in acl
assert config['app']['security']['capabilities']==[acl['identifier']]
a='{http://schemas.android.com/apk/res/android}'
tree=ElementTree.parse(sys.argv[1]).getroot()
assert tree.get('package')==config['identifier']==app_id and a+'sharedUserId' not in tree.attrib
assert tree.get(a+'versionName')==config['version']=='0.4.3'
assert int(tree.get(a+'versionCode'))==config['bundle']['android']['versionCode']==22
application=tree.find('application')
assert all(application.get(a+key)=='false' for key in ('allowBackup','usesCleartextTraffic'))
assert application.get(a+'debuggable','false')=='false', 'debuggable Android application'
assert [(w['label'], w.get('devtools')) for w in config['app']['windows']]==[('main',False)], 'WebView debugging not explicitly disabled'
permissions={node.get(a+'name') for node in tree if node.tag.startswith('uses-permission')}
assert 'android.permission.INTERNET' in permissions
assert permissions<={'android.permission.INTERNET',app_id+'.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'}
for provider in application.findall('provider'):
    assert provider.get(a+'exported')=='false' and provider.get(a+'name')=='androidx.startup.InitializationProvider'
    assert provider.get(a+'authorities')==app_id+'.androidx-startup'
for node in application:
    if node.get(a+'exported')=='true':
        assert node.get(a+'name')==app_id+'.MainActivity' or node.get(a+'permission')=='android.permission.DUMP'
        assert not node.findall('intent-filter/data')
print('Core 0.4.3 vc22 merged manifest, debugging disabled in manifest and Tauri config, app permissions, backup and local WebView ACL verified')
