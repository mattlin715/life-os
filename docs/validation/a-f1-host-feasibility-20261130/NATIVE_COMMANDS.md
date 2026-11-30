# Linux caller 回歸：新差異的實際執行

下列為環境補足後、新程式差異的命令，不以舊基線抵算。每筆原始 Docker invocation、cwd、時間與 exit 在 `a-host/logs/<label>.json`，完整 stdout/stderr 在同名 `.log`。共同環境為既有固定 image、離線 lockfiles、唯讀 source、Rust/Cargo 1.96.1。default 已包含 desktop-schema-v5；Founder 是保留 default 再加 feature，不是 no-default Founder。

| log label | 實際 Cargo 命令 | 實際命中／通過 | exit |
| --- | --- | ---: | ---: |
| `native-writer-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::experience_write::tests -- --nocapture` | 22 | 0 |
| `native-migration-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::tests -- --nocapture` | 23 | 0 |
| `native-runtime-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::runtime::tests -- --nocapture` | 8 | 0 |
| `native-direct-init-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::direct_init::tests -- --nocapture` | 2 | 0 |
| `native-reflection-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::android_reflection::tests -- --nocapture` | 14 | 0 |
| `native-m1-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml android_m1::tests -- --nocapture` | 6 | 0 |
| `native-m2a-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml android_m2a::tests -- --nocapture` | 8 | 0 |
| `native-m2b-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml android_m2b::tests -- --nocapture` | 4 | 0 |
| `native-desktop-activation-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --features desktop-schema-v5 schema_v5_founder_activation -- --nocapture` | 9 | 0 |
| `native-founder-activation-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --features founder-schema-v5 schema_v5_founder_activation -- --nocapture` | 9 | 0 |
| `native-founder-runtime-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --features founder-schema-v5 schema_v5_migration::runtime::tests -- --nocapture` | 8 | 0 |
| `native-legacy-refusal-final` | `cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --no-default-features sqlite::tests -- --nocapture` | 33 | 0 |

合計 146 次執行，含 17 個跨 feature 重複名稱；不是 146 個不同案例。其他 binary 的 zero tests 不計 PASS。`MATRIX_RESULTS.json` 和 `MATRIX_RESULTS.parser-original.json` 保留外部計數器誤判最後一組為零的原始結果。該計數器父程序 exit 3；12 個 Cargo child exit 都是 0。最後一組的 stderr `Running ...` 插入 stdout summary 中，完整 raw log 中仍有 33 個逐名 `ok`。`MATRIX_RESULTS.corrected.json` 以逐名計數及去除該已知交錯行的記憶體 summary 交叉核對；不改 raw、不改 repo verifier、不重跑測試。

建立 A 前的相同 12 組結果另在 `v5-extraction/`（146 次，exit 0）；它們僅綁定當時純抽取 source。A 建立後的上述 caller 命令綁定六個 v5 修改檔；其後 A 專屬 metadata/read snapshot 改動由 final A attempt-08 覆蓋。詳見 `SOURCE_BINDING.json`，不聲稱又重跑 12 組。
