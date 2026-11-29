# 固定來源 Linux native 基線結果

日期：2026-11-29（Asia/Taipei）；原始命令起訖時間保留 UTC。
狀態：native 基線結果待獨立審閱。工程計畫仍 pending。

## 結論及邊界

已完成授權所列的適用 native 測試矩陣：**12 次 cargo test 命令全部 exit 0，146 次測試執行全部通過**。146 是跨 feature 組合的執行次數，含 Founder/default 重複驗證，不稱為 146 個不同案例。每次命令的實際執行數均大於零。

本輪是固定未修改程式的 Linux 基線；未抽取 writer、建立 A 契約、執行新增 A-X/W/R 案例，亦未登記工程計畫 approved。這不是抽取後等價性驗收、完整 W-04、Windows canonical 或 Android/device PASS。沒有重跑既有 Node 檢查。

## 來源及原工程隔離

- Repository: https://github.com/mattlin715/life-os
- 唯一程式基準：`0e8e464c2a6057ec557f315571f3e9e0c80f550f`。
- 使用 `GIT_OPTIONAL_LOCKS=0 git archive` 從原 object store 取得精確 commit，沒有 checkout、fetch、index 或 branch mutation。
- tar PAX commit 另核對為同一完整 SHA；archive SHA-256：`2e4c37f4e837d71b4ebe2094d4c9c0ca56cdb45de9bf5bf694dd122d2e45cf95`。
- 新來源為本目錄 `source/` 的無 .git 快照，**1,146 檔**，以 read-only 掛至容器 `/source`。詳見 SOURCE_BINDING.json 及 before/after/source-hashes.json。
- 原工程 `/workspace/r3-governance-source` 沒有掛入容器；未將其活動 workflow 回填或接管到新來源。
- 新快照內 `.ai/workflow` 只是固定 commit 的歷史來源內容，不能當作目前 intake；沒有執行任何 workflow 命令。
- 原 intake 證據：`8f77fa0ba4bdd20dc3fc928fd768505046530d5f`；R3 處置證據：`5df116fc8327c184bed057ba0ac54c45d7a5d751`。

## 實際驗證環境

本輪在既有 Cloud 內建立隔離的 **rootless Docker Linux runtime**，沒有另發布或切換 managed Cloud saved configuration。

- Cloud instance：`ccarenv_b64_Y2NhcmVudl80YzFjNjhlYjFjYWM4MTkxODY5ZWI5OTI2YmE3ZmIxYg`。
- Docker 29.9.2，linux x86_64，rootless／seccomp builtin。
- 原 repo devcontainer 的 Node Bookworm 方向，鎖定 base：`node:24.18.0-bookworm@sha256:5711a0d445a1af54af9589066c646df387d1831a608226f4cd694fc59e745059`。
- 本地 native image ID：`sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65`，未 push image。
- OS：Debian GNU/Linux 12 (bookworm)，amd64；測試使用 `uid=1000(node) gid=1000(node)`，未使用 privileged container 或裝置映射。
- Rust/Cargo **1.96.1**，Node **24.18.0**，pnpm **11.10.0** 均實際執行確認。
- 使用已核對的官方 Rust／pnpm 隔離安裝副本；固定 RUSTC／RUSTDOC 路徑及 RUSTUP_TOOLCHAIN=1.96.1，沒有使用浮動 stable。
- 只複製既有鎖定 crates cache 至新 cache；Cargo 命令均 `--locked`，環境設 `CARGO_NET_OFFLINE=true`。沒有改 lockfiles 或取得另一組 crate 版本。
- image 內安裝現有 CI 套件 build-essential、libayatana-appindicator3-dev、librsvg2-dev、libssl-dev、libwebkit2gtk-4.1-dev，以及 pkg-config／必要相依；沒有修改宿主機套件來源、sudo、sandbox、repo Dockerfile、CI 或 verifier。

| metadata／工具 | 實際版本 |
| --- | --- |
| GLib | 2.74.6 |
| GTK 3 | 3.24.38 |
| WebKitGTK 4.1 | 2.50.6 |
| JavaScriptCoreGTK 4.1 | 2.50.6 |
| libsoup 3 | 3.2.3 |
| GCC | Debian 12.2.0-14+deb12u1 |

精確 Debian package versions（含全部必要相依）保存在 logs/installed-package-versions.log；環境與掛載證據在 ENVIRONMENT.json、logs/native-environment-preflight-corrected.log、logs/native-session-facts.log。

## 編譯輸出及來源不可寫

Cargo target、cache 與工具副本在 source 外。原 Tauri build 會產生 schema metadata，因此 `src-tauri/gen/schemas` 掛入獨立的 generated-schemas 輸出目錄；未修改 build script 或 verifier，也未將生成檔回填 source。

產生的唯一內容差異是新 `linux-schema.json`：SHA-256 `ba770902ca0fb00bd7e63404c4e4a44d6224abb9d8599edc3de60dc094c8298f`。原有 schema metadata bytes 相同。完整輸出 hashes 見 GENERATED_SCHEMA_OUTPUTS.json；固定來源的 1,146 檔全數保持不變。

## 實際測試結果

所有 Cargo 實際 working directory 為容器 `/source`；宿主機命令 wrapper cwd 為 `/workspace`。命令陣列、開始／結束時間、exits 與完整輸出路徑見 logs/*.json、commands.jsonl、BASELINE_RESULTS.json。run_matrix.py 只循序呼叫既有 cargo test，沒有更改測試內容或放寬驗證。

| 命令組 | 實際通過／執行 | exit | feature 組合 |
| --- | ---: | ---: | --- |
| writer-after-environment | 22 | 0 | desktop-schema-v5 default |
| native-migration | 23 | 0 | desktop-schema-v5 default |
| native-runtime | 8 | 0 | desktop-schema-v5 default |
| native-direct-init | 2 | 0 | desktop-schema-v5 default |
| native-reflection | 14 | 0 | desktop-schema-v5 default |
| native-m1 | 6 | 0 | desktop-schema-v5 default |
| native-m2a | 8 | 0 | desktop-schema-v5 default |
| native-m2b | 4 | 0 | desktop-schema-v5 default |
| native-desktop-activation | 9 | 0 | desktop-schema-v5 default |
| native-founder-activation | 9 | 0 | default + founder-schema-v5 |
| native-founder-runtime | 8 | 0 | default + founder-schema-v5 |
| native-legacy-refusal | 33 | 0 | no-default-features |

Founder 組合沿用原 canonical 的 `--features founder-schema-v5`，保留 default desktop feature；沒有錯稱為 founder-only。desktop activation 明示 `--features desktop-schema-v5`；legacy 使用原有 `--no-default-features`，未修改 feature 定義。

原 writer 命令保持為：

```text
cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml schema_v5_migration::experience_write::tests -- --nocapture
```

補足環境後 writer：exit **0**、**22** 項通過。完整新 log SHA-256：`d728cbb76418bd5cbb9e618888f672f60f626e6b9fe7518c6211e0966327560f`。Rust harness 的其他 test binaries 因 filter 顯示 0 tests，其零數沒有當成另一組 PASS，也沒有計入命中數。統計逐個完整 `test result` 彙整實際 passed/failed，零命中不通過。

其餘組合的精確原命令在 NATIVE_COMMANDS.json；已保存完整結果在 MATRIX_RESULTS.json。現有 M2-C 沒有獨立 tests module，沒有使用 `android_m2c::tests` 製造零命中 PASS；相關 native 覆蓋依既有共用 writer、DirectFresh/profile、Reflection suites，沒有因此宣稱 Android IPC／裝置全部完成。

## 原始失敗及本輪診斷更正

- 原環境 writer exit **101** 保留原位置；另以 byte-identical 副本保存於 prior-attempt/。原 log 4,185 bytes，SHA-256：`bb24c3b017eefe59528850aafb5c61dce71e6cd65c09d3235170b45c624e00eb`。
- 原失敗在 glib-sys 缺 `glib-2.0 >= 2.70` 開發 metadata，未達 test discovery；不能改寫成先前已 PASS。
- 新 writer 紀錄另名 `writer-after-environment`；沒有覆寫、刪除或替換舊結果。
- 首次新環境盤點命令 exit **2**：dpkg-query format 的 shell quoting 錯誤。完整原 log 保留；僅修正盤點命令，後續 preflight exit **0**。詳見 DIAGNOSTIC_NOTES.md。
- writer 結束後一次 docker top 指向已自動移除的臨時容器，回 exit **1**；既有工具回應轉錄於 DIAGNOSTIC_NOTES.md，未補造原始 shell log。
- Linux 編譯原有 unreachable/unused 等 warnings 全留在 logs，沒有修改程式或 compiler flags 消除。
- 最終 resource events 的 oom／oom_kill 均 **0**。

## 保全及停止點

PRESERVATION.json 證明：

- 原工程 **1,163** 個受保護檔案 hashes 相同，包含 **655** 個 HISTORY／governance receipt 檔案。
- 原工程 HEAD、status、tracked binary diff、index diff 均維持；Git index SHA-256 `d2ceef7b81c0ba078a450407125cfd575afa01e71e73c4de2bf4bf9ae69e08c7`。
- 前輪 **78** 份交付證據 bytes 未變；原 exit 101 log hash 相同。
- 新固定來源 **1,146** 檔沒有新增、刪除或內容變更；features、CI、verifier、toolchain 檔、Cargo／pnpm lockfiles 未改。
- 原活動 mission 仍 `a-f1-host-feasibility-20261128`，intake／draft，sequence **1**；Product Review／Engineering Plan **pending**，state/event hash 保持。
- 未 stage／commit／push、接受 ADR、操作裝置、重做 R3 處置、啟動 mission、推進 phase 或開始 A-F1 實作。ADR-0013 仍 Proposed，R3 schema 未解。
- 自建 persistent 容器在測試完成後已停止；本地 image、工具、cache、target 及所有證據保留，沒有停止其他容器。

## 未驗項

- 本輪使用上述指定 test filters，並非宣稱完整 cargo test 全套或原 verify.ps1 已跑遍；被 filter 排除的其他 unit/integration cases 不計 PASS。
- Windows canonical、Windows-only lock／activation 分支、Android OS lock／SQLx／VFS／裝置及跨平台斷電耐久性、人工 UI／AI 品質均 **not_run**。
- A writer 抽取後的等價性、A 15001、單一 Tx E、A receipts、新 W/A-X/R1 案例仍 **not_run**。本輪只建立未修改程式的 Linux 基線，不構成工程計畫或產品核准。

停止於「native 基線結果待獨立審閱」。
