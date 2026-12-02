from pathlib import Path
import shutil,re,json,hashlib
b=Path('/workspace/a-android-stage-20261202');source=Path('/workspace/r3-governance-source');project=b/'apk-source/src-tauri/gen/android';before=b/'generated-android-original';assert not before.exists();shutil.copytree(project,before)
# Preserve the repository's approved build versions. Rust is built explicitly,
# then its hash-verified .so is packaged by ordinary Gradle (historical ARM64 path).
for n in ['build.gradle.kts','gradle/wrapper/gradle-wrapper.properties','gradle/wrapper/gradle-wrapper.jar','gradlew']:
 shutil.copyfile(source/'src-tauri/gen/android'/n,project/n)
(project/'gradlew').chmod(0o755)
s=(project/'app/build.gradle.kts').read_text();s=s.replace('    id("rust")\n','');s=re.sub(r'\nrust \{\n.*?\n\}\n','\n',s,flags=re.S);s=s.replace('android {','android {\n    ndkVersion = "30.0.16248370"',1);s=s.replace('manifestPlaceholders["usesCleartextTraffic"] = "true"','manifestPlaceholders["usesCleartextTraffic"] = "false"');s=s.replace('    defaultConfig {','    defaultConfig {\n        ndk { abiFilters.add("arm64-v8a") }',1);(project/'app/build.gradle.kts').write_text(s)
# New generated Rust Gradle plugin is unused by this explicit-Cargo recipe.
# Its original bytes remain above, not deleted from the repository or evidence.
if (project/'buildSrc').exists():shutil.rmtree(project/'buildSrc')
for n in ['AndroidManifest.xml','res/xml/backup_rules.xml','res/xml/data_extraction_rules.xml']:
 dest=project/'app/src/main'/n;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source/'src-tauri/gen/android/app/src/main'/n,dest)
# The baseline manifest has no INTERNET, FileProvider or TV/transfer entry and
# explicitly disables backup/transfer. MainActivity resolves to the A namespace.
assert 'INTERNET' not in (project/'app/src/main/AndroidManifest.xml').read_text()
assert 'com.lifeos.review.v15.a' in s
(b/'APK_PROJECT_PREPARED_HASHES.json').write_text(json.dumps({str(p.relative_to(project)):hashlib.sha256(p.read_bytes()).hexdigest() for p in project.rglob('*') if p.is_file()},indent=2)+'\n')
print('isolated standalone Gradle project prepared; source baseline project untouched')
