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
p.add_argument('--founder-trial', action='store_true', help='Enable only the vc25 update of vc24 retaining the original vc22 grant')
a = p.parse_args()
if a.founder_trial and not a.full:
    p.error('Founder checks require the isolated Core scaffold')
if a.full:
    APP = 'com.lifeos.review.v15.core'
project, backup = a.project.resolve(), a.preserve_original.resolve()
if project.is_relative_to(ROOT) or backup.is_relative_to(ROOT) or backup.is_relative_to(project) or backup.exists():
    raise SystemExit('Use an isolated project and a new external preservation directory')
build = project / 'app/build.gradle.kts'
text = build.read_text()
if f'applicationId = "{APP}"' not in text or f'namespace = "{APP}"' not in text or 'ndkVersion' in text:
    raise SystemExit('Expected fresh, unmodified A namespace scaffold')
shutil.copytree(project, backup)
# The A UI uses history.pushState/popstate. TauriActivity disables Wry's
# history-aware Back callback by default, which would finish the Activity.
# Bind only this isolated A scaffold; other Android entry points stay intact.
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
if a.full:
    # Use the existing non-production signing path without exposing a debugger
    # on an APK that can receive a founder-supplied credential.
    for setting in ('isDebuggable', 'isJniDebuggable'):
        original = f'{setting} = true'
        if text.count(original) != 1:
            raise SystemExit(f'Unexpected Core scaffold debugger setting: {setting}')
        text = text.replace(original, f'{setting} = false')
build.write_text(text)
# Standalone Gradle packaging must use the same version as the A config rather
# than the generated scaffold's fallback versionCode=1 / versionName=1.0.
config = json.loads((ROOT / 'src-tauri' / ('tauri.android-full.conf.json' if a.full else 'tauri.android-a.conf.json')).read_text())
assert config['identifier'] == APP
(project / 'app/tauri.properties').write_text(
    f'tauri.android.versionCode={config["bundle"]["android"]["versionCode"]}\n'
    f'tauri.android.versionName={config["version"]}\n'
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
if a.full:
    manifest = manifest.replace('    <application', '    <uses-permission android:name="android.permission.INTERNET"/>\n    <application')
(project / 'app/src/main/AndroidManifest.xml').write_text(manifest)
assert 'android:windowSoftInputMode="adjustResize"' in manifest
assert ('INTERNET' in manifest) == a.full and 'FileProvider' not in manifest
assert 'android:usesCleartextTraffic="false"' in manifest and 'sharedUserId' not in manifest
assert 'android:allowBackup="false"' in manifest
result = {'application_id': APP, 'original': str(backup),
          'original_sha256': {str(f.relative_to(backup)): hashlib.sha256(f.read_bytes()).hexdigest()
                              for f in backup.rglob('*') if f.is_file()},
          'instructions': 'Explicit locked ARM64 Cargo build must succeed before packaging its exact .so'}
(project / ('android-core-prepared.json' if a.full else 'android-a-prepared.json')).write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps({'project': str(project), 'preserved_original': str(backup), 'application_id': APP}))
