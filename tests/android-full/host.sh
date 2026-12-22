#!/usr/bin/env bash
# Isolated Linux test-only extraction for this commit where WebKitGTK headers are unavailable.
# From the checked product tree, pass an unused external folder and the locked Tauri source.
set -euo pipefail
export RUSTUP_TOOLCHAIN=1.96.1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
# No workflow operations in this isolated source-only fixture.
test "$(basename "$2")" = tauri-2.11.5
mkdir "$1"
cp -r src-tauri/{src,schema,tests,Cargo.lock} "$1/"
head -317 "$2/src/async_runtime.rs" >"$1/src/async_runtime.rs"
head -858 src-tauri/src/schema_v5_android_reflection.rs >"$1/src/schema_v5_android_reflection.rs"
cd "$1"
cat >Cargo.toml <<'MANIFEST'
[package]
name="life-os"
version="0.3.0"
edition="2021"
[dependencies]
tokio={version="1",features=["full"]}
serde={version="1",features=["derive"]}
serde_json="1"
sha2="0.10"
sqlx={version="0.8.6",features=["runtime-tokio","sqlite"]}
time={version="0.3",features=["formatting","macros","parsing"]}
tempfile="3"
[features]
android-v15-full=[]
MANIFEST
cat >src/lib.rs <<'ENTRY'
#![allow(dead_code,unexpected_cfgs)]
extern crate self as tauri;
pub type Result<T> = std::result::Result<T,Error>;
#[derive(Debug)]
pub enum Error {JoinError(tokio::task::JoinError)}
impl From<tokio::task::JoinError> for Error{fn from(e:tokio::task::JoinError)->Self{Self::JoinError(e)}}
pub mod async_runtime;
mod filesystem_safety;
mod schema_v5_fresh_base;
mod schema_v5_migration;
ENTRY
cargo metadata --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu >/dev/null
echo 'e6145add05f98275418855333189b9501387a8ed842295cde24822031892e880  Cargo.lock' | sha256sum -c -
cargo test --offline --locked --lib --features android-v15-full -- --test-threads=2
