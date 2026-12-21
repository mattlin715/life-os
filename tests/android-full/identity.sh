#!/usr/bin/env bash
# Identity and Java source proof only. No APK, account, device or key input.
set -euo pipefail
export PATH="${JAVA_HOME:?}/bin:$PATH"
root=$(pwd -P)
test -f "$root/src-tauri/tauri.conf.json"
out=$(realpath -m "$1")
[[ $out != "$root" && $out != "$root/"* && ! -e $out ]]
mkdir "$out"
mkdir "$out/src-tauri" "$out/classes"
cp -r src-tauri/{src,icons,schema,build.rs,build_support,Cargo.toml,Cargo.lock,tauri.conf.json} "$out/src-tauri/"
cp package.json pnpm-lock.yaml "$out/"
cd "$out"
cat >src-tauri/identity.json <<'JSON'
{
 "productName":"Life OS Core","identifier":"com.lifeos.review.v15.core",
 "build":{"devUrl":null,"beforeBuildCommand":null,"frontendDist":"../absent"},
 "app":{"security":{"capabilities":[]}},"bundle":{"active":false}
}
JSON
node "$root/node_modules/@tauri-apps/cli/tauri.js" android init --ci --skip-targets-install --config src-tauri/identity.json
app=src-tauri/gen/android/app
grep -F 'namespace = "com.lifeos.review.v15.core"' "$app/build.gradle.kts"
grep -F 'applicationId = "com.lifeos.review.v15.core"' "$app/build.gradle.kts"
grep -F 'Life OS Core' "$app/src/main/res/values/strings.xml"
dest="$app/src/main/java/com/lifeos/review/v15/core"
test -f "$dest/MainActivity.kt"
sed 's/^package com.lifeos.review.v15.a$/package com.lifeos.review.v15.core/' "$root/src-tauri/android-a/MainActivity.kt" >"$dest/MainActivity.kt"
cp "$root/src-tauri/gen/android/app/src/main/AndroidManifest.xml" "$app/src/main/"
cp -r "$root/src-tauri/gen/android/app/src/main/res/xml" "$app/src/main/res/"
sed -i 's/android:launchMode="singleTask"/android:launchMode="singleTask" android:windowSoftInputMode="adjustResize"/' "$app/src/main/AndroidManifest.xml"
grep 'allowBackup="false"' "$app/src/main/AndroidManifest.xml"
grep 'usesCleartextTraffic="false"' "$app/src/main/AndroidManifest.xml"
if grep -Eq 'INTERNET|FileProvider|sharedUserId' "$app/src/main/AndroidManifest.xml";then exit 1;fi
mkdir "$dest/credentials"
for file in "$root"/src-tauri/android-pilot-online/java/com/lifeos/pilot/credentials/{CredentialStore,AndroidCredentialBackend}.java "$root/src-tauri/tests/android_credentials/CredentialStoreHostTest.java"; do
  sed -e 's/com\.lifeos\.pilot\.credentials/com.lifeos.review.v15.core.credentials/g' \
      -e 's/com\.lifeos\.review\.pilot\.model/com.lifeos.review.v15.core/g' \
      -e 's/lifeos-model-pilot-api-wrap-v1/lifeos-v15-core-api-wrap-v1/g' \
      -e 's/model-api-key-v1.enc/v15-core-api-key-v1.enc/g' "$file" >"$dest/credentials/$(basename "$file")"
done
grep -F '!"com.lifeos.review.v15.core".equals(context.getPackageName())' "$dest/credentials/AndroidCredentialBackend.java"
grep -F '"lifeos-v15-core-api-wrap-v1"' "$dest/credentials/AndroidCredentialBackend.java"
javac -encoding UTF-8 -cp "${ANDROID_HOME:?}/platforms/android-36/android.jar" -d classes "$dest"/credentials/*.java
java -cp classes com.lifeos.review.v15.core.credentials.CredentialStoreHostTest
