#!/usr/bin/env bash
# Isolated compilation checks only. No signing, device selection, SDK install or account.
set -euo pipefail
root=$(pwd -P)
out=$(realpath -m "$1")
[[ $out != "$root" && $out != "$root/"* && ! -e $out ]]
: "${JAVA_HOME:?}" "${ANDROID_HOME:?}" "${NDK_HOME:?}"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/36.0.0:$PATH"
mkdir "$out"
mkdir "$out/src-tauri"
cp -r src-tauri/{src,tests,schema,build_support,build.rs,tauri*.json,icons,capabilities,Cargo.toml,Cargo.lock} "$out/src-tauri/"
cp package.json "$out/"
pnpm exec vite build --mode android-v15-full --outDir "$out/dist-full"
cd "$out"
config=src-tauri/tauri.android-full.conf.json
node "$root/node_modules/@tauri-apps/cli/tauri.js" android init --ci --skip-targets-install --config "$config"
export TAURI_ANDROID_PROJECT_PATH="$out/src-tauri/gen/android"
export TAURI_CONFIG="$(cat "$config")"
export WRY_ANDROID_PACKAGE=com.lifeos.review.v15.core WRY_ANDROID_LIBRARY=life_os_lib TAURI_ANDROID_PACKAGE_UNESCAPED=com.lifeos.review.v15.core
export WRY_ANDROID_KOTLIN_FILES_OUT_DIR="$TAURI_ANDROID_PROJECT_PATH/app/src/main/java/com/lifeos/review/v15/core"
ndk="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android24-clang" CC_aarch64_linux_android="$ndk/aarch64-linux-android24-clang" AR_aarch64_linux_android="$ndk/llvm-ar"
cargo check --locked -j 2 --manifest-path src-tauri/Cargo.toml --target aarch64-linux-android --no-default-features --features android-v15-full --lib
cp -r "$TAURI_ANDROID_PROJECT_PATH" "$out/project"
python "$root/scripts/prepare-android-a-gradle.py" --full --project "$out/project" --preserve-original "$out/original"
cd "$out/project"
./gradlew --offline --no-daemon --max-workers=2 -Pkotlin.compiler.execution.strategy=in-process :app:compileDebugJavaWithJavac
python "$root/tests/android-full/manifest.py" app/build/intermediates/merged_manifests/debug/processDebugManifest/AndroidManifest.xml
