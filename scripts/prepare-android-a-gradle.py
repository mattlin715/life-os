#!/usr/bin/env python3
"""Harden a fresh Tauri-generated A or Core project outside the source checkout.

Does not build, install tools, touch workflow, or choose a device. Run after the
locked Tauri CLI's android init and before the explicit ARM64 Cargo build.
"""
from pathlib import Path
import argparse
import hashlib
import json
import re
import shutil

APP = 'com.lifeos.review.v15.a'
ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--project', type=Path, required=True)
p.add_argument('--preserve-original', type=Path, required=True)
p.add_argument('--full', action='store_true', help='Use only with the separate v15 Core scaffold')
p.add_argument('--founder-trial', action='store_true', help='Enable only the vc27 update of vc26 retaining the original vc22 grant')
p.add_argument('--lab', action='store_true', help='Use only with the isolated Life OS Lab (com.lifeos.review.v15.lab) scaffold')
p.add_argument('--lab-signer-sha256', default='', help='Lowercase 64-hex SHA-256 of the long-term non-production Lab signing certificate')
p.add_argument('--version-name', default='', help='Optional versionName override for --lab builds')
p.add_argument('--version-code', type=int, default=0, help='Optional versionCode override for --lab builds')
a = p.parse_args()
if a.founder_trial and not a.full:
    p.error('Founder checks require the isolated Core scaffold')
if a.lab and (a.full or a.founder_trial):
    p.error('--lab cannot be combined with --full or --founder-trial')
if a.lab_signer_sha256 and not a.lab:
    p.error('--lab-signer-sha256 requires --lab')
if a.lab_signer_sha256 and not re.fullmatch(r'[0-9a-f]{64}', a.lab_signer_sha256):
    p.error('--lab-signer-sha256 must be a lowercase 64-character hex SHA-256 digest')
if (a.version_name or a.version_code) and not a.lab:
    p.error('--version-name / --version-code overrides are only supported for --lab')
if a.full:
    APP = 'com.lifeos.review.v15.core'
elif a.lab:
    APP = 'com.lifeos.review.v15.lab'
is_core_family = a.full or a.lab
project, backup = a.project.resolve(), a.preserve_original.resolve()
if project.is_relative_to(ROOT) or backup.is_relative_to(ROOT) or backup.is_relative_to(project) or backup.exists():
    raise SystemExit('Use an isolated project and a new external preservation directory')
build = project / 'app/build.gradle.kts'
text = build.read_text()
if f'applicationId = "{APP}"' not in text or f'namespace = "{APP}"' not in text or 'ndkVersion' in text:
    raise SystemExit('Expected fresh, unmodified namespace scaffold')
shutil.copytree(project, backup)
# The A UI uses history.pushState/popstate. TauriActivity disables Wry's
# history-aware Back callback by default, which would finish the Activity.
# Bind only this isolated scaffold; other Android entry points stay intact.
activity = project / 'app/src/main/java' / APP.replace('.', '/') / 'MainActivity.kt'
activity.parent.mkdir(parents=True, exist_ok=True)
activity.write_text((ROOT / 'src-tauri/android-a/MainActivity.kt').read_text().replace(
    'package com.lifeos.review.v15.a', 'package ' + APP))
if a.full:
    dest = activity.parent / 'credentials'
    dest.mkdir()
    for filename in ['CredentialStore.java', 'AndroidCredentialBackend.java']:
        original = ROOT / 'src-tauri/android-pilot-online/java/com/lifeos/pilot/credentials' / filename
        source = (original.read_text()
                  .replace('com.lifeos.pilot.credentials', APP + '.credentials')
                  .replace('com.lifeos.review.pilot.model', APP)
                  .replace('lifeos-model-pilot-api-wrap-v1', 'lifeos-v15-core-api-wrap-v1')
                  .replace('model-api-key-v1.enc', 'v15-core-api-key-v1.enc'))
        if 'pilot' in source.lower():
            raise ValueError('Unbound credential identity')
        (dest / filename).write_text(source)
    # Distinct Keystore alias and AtomicFile. Clearing a Gemini key cannot reset the budget.
    backend = (dest / 'AndroidCredentialBackend.java').read_text()
    trial = (backend.replace('AndroidCredentialBackend', 'TrialBackend')
             .replace('lifeos-v15-core-api-wrap-v1', 'lifeos-v15-core-trial-vc22')
             .replace('v15-core-api-key-v1.enc', 'v15-core-trial-vc22.enc'))
    if 'lifeos-v15-core-trial-vc22' not in trial or 'v15-core-trial-vc22.enc' not in trial:
        raise ValueError('Missing trial isolation')
    (dest / 'TrialBackend.java').write_text(trial)
    (dest / 'TrialBuild.java').write_text(
        f'package {APP}.credentials; final class TrialBuild {{ static final boolean ENABLED = {str(a.founder_trial).lower()}; }}\n')
    for name in ('CorePlugin.java', 'NativeTrial.java', 'TrialPolicy.java', 'TrialUpdate.java'):
        shutil.copyfile(ROOT / 'src-tauri/android-full' / name, dest / name)
    (project / 'app/core.pro').write_text('-keep class ' + APP + '.credentials.CorePlugin { *; }\n')
elif a.lab:
    dest = activity.parent / 'credentials'
    dest.mkdir()
    for filename in ['CredentialStore.java', 'AndroidCredentialBackend.java']:
        original = ROOT / 'src-tauri/android-pilot-online/java/com/lifeos/pilot/credentials' / filename
        source = (original.read_text()
                  .replace('com.lifeos.pilot.credentials', APP + '.credentials')
                  .replace('com.lifeos.review.pilot.model', APP)
                  .replace('lifeos-model-pilot-api-wrap-v1', 'lifeos-v15-lab-api-wrap-v1')
                  .replace('model-api-key-v1.enc', 'v15-lab-api-key-v1.enc'))
        if 'pilot' in source.lower() or 'v15-core' in source.lower():
            raise ValueError('Unbound Lab credential identity')
        (dest / filename).write_text(source)
    backend = (dest / 'AndroidCredentialBackend.java').read_text()
    lab_backend = (backend.replace('AndroidCredentialBackend', 'LabBackend')
                   .replace('lifeos-v15-lab-api-wrap-v1', 'lifeos-v15-lab-usage-v1')
                   .replace('v15-lab-api-key-v1.enc', 'v15-lab-usage-v1.enc'))
    if 'lifeos-v15-lab-usage-v1' not in lab_backend or 'v15-lab-usage-v1.enc' not in lab_backend:
        raise ValueError('Missing Lab usage isolation')
    (dest / 'LabBackend.java').write_text(lab_backend)
    lab_enabled = bool(a.lab_signer_sha256)
    (dest / 'LabBuild.java').write_text(
        f'package {APP}.credentials;\n'
        f'final class LabBuild {{\n'
        f'    static final boolean ENABLED = {str(lab_enabled).lower()};\n'
        f'    static final String SIGNER_SHA256 = "{a.lab_signer_sha256}";\n'
        f'}}\n'
    )
    for name in ('LabPolicy.java', 'NativeLab.java'):
        shutil.copyfile(ROOT / 'src-tauri/android-lab' / name, dest / name)
    plugin_src = ((ROOT / 'src-tauri/android-full/CorePlugin.java').read_text()
                  .replace('package com.lifeos.review.v15.core.credentials;', f'package {APP}.credentials;')
                  .replace('"com.lifeos.review.v15.core"', f'"{APP}"')
                  .replace('NativeTrial', 'NativeLab')
                  .replace('"Life-OS-Core.json"', '"Life-OS-Lab.json"'))
    if 'com.lifeos.review.v15.core' in plugin_src or 'NativeTrial' in plugin_src:
        raise ValueError('Incomplete Lab CorePlugin rebinding')
    (dest / 'CorePlugin.java').write_text(plugin_src)
    (project / 'app/core.pro').write_text('-keep class ' + APP + '.credentials.CorePlugin { *; }\n')
# Keep the repository foundation; no dependency/lockfile upgrades.
base = ROOT / 'src-tauri/gen/android'
for name in ['build.gradle.kts', 'gradle/wrapper/gradle-wrapper.properties',
             'gradle/wrapper/gradle-wrapper.jar', 'gradlew']:
    shutil.copyfile(base / name, project / name)
(project / 'gradlew').chmod(0o755)
root_build = project / 'build.gradle.kts'
root_build.write_text(root_build.read_text() + '''
// Use the plan's installed build-tools for the Tauri Android library as well.
subprojects {
    plugins.withId("com.android.library") {
        extensions.configure<com.android.build.gradle.LibraryExtension> {
            buildToolsVersion("36.0.0")
        }
    }
}
''')
text = text.replace('    id("rust")\n', '')
text = re.sub(r'\nrust \{\n.*?\n\}\n', '\n', text, flags=re.S)
text = text.replace('android {', 'android {\n    ndkVersion = "30.0.16248370"\n    buildToolsVersion = "36.0.0"', 1)
text = text.replace('    defaultConfig {', '    defaultConfig {\n        ndk { abiFilters.add("arm64-v8a") }', 1)
text = text.replace('manifestPlaceholders["usesCleartextTraffic"] = "true"',
                    'manifestPlaceholders["usesCleartextTraffic"] = "false"')
if is_core_family:
    # Never expose a debugger on an APK that can receive a founder-supplied credential.
    for setting in ('isDebuggable', 'isJniDebuggable'):
        original = f'{setting} = true'
        if text.count(original) != 1:
            raise SystemExit(f'Unexpected scaffold debugger setting: {setting}')
        text = text.replace(original, f'{setting} = false')
if a.lab:
    # Env-driven release signingConfig for GitHub Actions Encrypted Secrets (no key paths in repo).
    signing_block = '''
    signingConfigs {
        create("labRelease") {
            val ks = System.getenv("LIFEOS_LAB_KEYSTORE_PATH")
            if (!ks.isNullOrBlank()) {
                storeFile = file(ks)
                storePassword = System.getenv("LIFEOS_LAB_KEYSTORE_PASS")
                keyAlias = System.getenv("LIFEOS_LAB_KEY_ALIAS")
                keyPassword = System.getenv("LIFEOS_LAB_KEY_PASS")
            }
        }
    }
    buildTypes {'''
    if '    buildTypes {' not in text:
        raise SystemExit('Unexpected Gradle buildTypes block in Lab scaffold')
    if text.count('isMinifyEnabled = true') != 1:
        raise SystemExit('Unexpected Lab scaffold minification setting')
    text = text.replace('isMinifyEnabled = true', 'isMinifyEnabled = false', 1)
    text = text.replace('    buildTypes {', signing_block, 1)
    text = text.replace(
        '        getByName("release") {',
        '        getByName("release") {\n            manifestPlaceholders["usesCleartextTraffic"] = "false"\n            isDebuggable = false\n            isJniDebuggable = false\n            if (!System.getenv("LIFEOS_LAB_KEYSTORE_PATH").isNullOrBlank()) {\n                signingConfig = signingConfigs.getByName("labRelease")\n            }',
        1,
    )
build.write_text(text)
# Standalone Gradle packaging must use the exact version from the target config.
conf_name = 'tauri.android-lab.conf.json' if a.lab else ('tauri.android-full.conf.json' if a.full else 'tauri.android-a.conf.json')
config = json.loads((ROOT / 'src-tauri' / conf_name).read_text())
assert config['identifier'] == APP
version_code = a.version_code if a.lab and a.version_code > 0 else config['bundle']['android']['versionCode']
version_name = a.version_name if a.lab and a.version_name else config['version']
(project / 'app/tauri.properties').write_text(
    f'tauri.android.versionCode={version_code}\n'
    f'tauri.android.versionName={version_name}\n'
)
# Rust is a mandatory explicit build with hash-verified .so copy, not skipped.
if (project / 'buildSrc').exists():
    shutil.rmtree(project / 'buildSrc')
for name in ['AndroidManifest.xml', 'res/xml/backup_rules.xml', 'res/xml/data_extraction_rules.xml']:
    target = project / 'app/src/main' / name
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(base / 'app/src/main' / name, target)
# Prevent implicit SDK-manager selection/installation during Gradle execution.
props = project / 'gradle.properties'
props.write_text(props.read_text() + '\nandroid.builder.sdkDownload=false\n')
manifest = (project / 'app/src/main/AndroidManifest.xml').read_text()
manifest = manifest.replace('android:launchMode="singleTask"', 'android:launchMode="singleTask"\n            android:windowSoftInputMode="adjustResize"')
if is_core_family:
    manifest = manifest.replace('    <application', '    <uses-permission android:name="android.permission.INTERNET"/>\n    <application')
(project / 'app/src/main/AndroidManifest.xml').write_text(manifest)
assert 'android:windowSoftInputMode="adjustResize"' in manifest
assert ('INTERNET' in manifest) == is_core_family and 'FileProvider' not in manifest
assert 'android:usesCleartextTraffic="false"' in manifest and 'sharedUserId' not in manifest
assert 'android:allowBackup="false"' in manifest
result = {'application_id': APP, 'version_name': version_name, 'version_code': version_code, 'original': str(backup),
          'original_sha256': {str(f.relative_to(backup)): hashlib.sha256(f.read_bytes()).hexdigest()
                              for f in backup.rglob('*') if f.is_file()},
          'instructions': 'Explicit locked ARM64 Cargo build must succeed before packaging its exact .so'}
prepared_file = 'android-lab-prepared.json' if a.lab else ('android-core-prepared.json' if a.full else 'android-a-prepared.json')
(project / prepared_file).write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps({'project': str(project), 'preserved_original': str(backup), 'application_id': APP, 'version_name': version_name, 'version_code': version_code}))
