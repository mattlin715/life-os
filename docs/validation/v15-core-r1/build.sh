#!/usr/bin/env bash
# Run from the exact product checkout. The argument must be a NEW external directory.
set -euo pipefail
: "${ANDROID_HOME:?}" "${NDK_HOME:?}" "${JAVA_HOME:?}"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/36.0.0:$PATH"
export RUSTUP_TOOLCHAIN=1.96.1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
here=$(cd "$(dirname "$0")" && pwd -P)
root=$(pwd -P)
test "$(git rev-parse HEAD)" = 6fc57e41281085cf963bebb74cb249d7012aee12
test "$(node -v)" = v24.18.0
test "$(pnpm -v)" = 11.10.0
python "$here/check-handoff.py" "$root"
mkdir -- "$1"
work=$(cd "$1" && pwd -P)
case "$work/" in "$root/"*) echo "Use an external output directory" >&2; exit 1 ;; esac
m="$work/mirror"
mkdir -p "$m/src-tauri"
cp -r src-tauri/{src,schema,tests,capabilities,icons,build_support,build.rs,Cargo.toml,Cargo.lock,tauri*.json} "$m/src-tauri/"
cp -r src index.html package.json tsconfig.json pnpm-lock.yaml pnpm-workspace.yaml vite.config.ts "$m/"
cd "$m"
pnpm install --frozen-lockfile
pnpm run build:android:a:web
node node_modules/@tauri-apps/cli/tauri.js android init --ci --skip-targets-install --config src-tauri/tauri.android-a.conf.json
export TAURI_ANDROID_PROJECT_PATH="$m/src-tauri/gen/android"
python "$root/scripts/prepare-android-a-gradle.py" --project "$TAURI_ANDROID_PROJECT_PATH" --preserve-original "$work/original"
export TAURI_CONFIG="$(cat src-tauri/tauri.android-a.conf.json)"
export WRY_ANDROID_PACKAGE=com.lifeos.review.v15.a WRY_ANDROID_LIBRARY=life_os_lib TAURI_ANDROID_PACKAGE_UNESCAPED=com.lifeos.review.v15.a
export WRY_ANDROID_KOTLIN_FILES_OUT_DIR="$TAURI_ANDROID_PROJECT_PATH/app/src/main/java/com/lifeos/review/v15/a"
ndk="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android24-clang" CC_aarch64_linux_android="$ndk/aarch64-linux-android24-clang" AR_aarch64_linux_android="$ndk/llvm-ar"
cargo build --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --target aarch64-linux-android --no-default-features --features android-v15-understanding-a --lib
target="$m/src-tauri/target/aarch64-linux-android/debug"
so="$target/liblife_os_lib.so"
cache=("$target"/build/life-os-*/out/tauri-codegen-assets)
test "${#cache[@]}" = 1
cd "$TAURI_ANDROID_PROJECT_PATH"
mkdir -p app/src/main/jniLibs/arm64-v8a
cp "$so" app/src/main/jniLibs/arm64-v8a/
cmp "$so" app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so
./gradlew :app:assembleDebug --no-daemon --max-workers=2 -Pkotlin.compiler.execution.strategy=in-process
node "$here/inspect.mjs" app/build/outputs/apk/debug/app-debug.apk "$so" "${cache[0]}" "$m/dist" | tee "$work/inspection.json"
