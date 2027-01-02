# Life OS Lab（`com.lifeos.review.v15.lab`）隔離建置與離線驗證紀錄

本目錄記錄依 [本人核定](FOUNDER_DECISION.md) 於 `codex/v15-android-full-experience` 新增之獨立合成測試目標 **Life OS Lab**（`com.lifeos.review.v15.lab`，首版 `0.5.0 / vc1`）與離線驗證證據。本輪未於 Antigravity VM 產生或接觸長期簽署私鑰、未簽署交付 APK、未呼叫真實 Gemini、未操作實機裝置，亦未更動原 Core（`0.4.8／vc27`）身分、試驗期限、48 次上限或 `schema_core_15004.sql`。

## 來源對應

- **產品提交**：`8778c25a6e55f32018a07a4f211482bab73022c6`
- **前版登記起點**：`731f8124b1cb16d6acd86502716efb32b126301f`（Sequence 106）
- **變更檔案與雜湊**：見 [PRODUCT.sha256](PRODUCT.sha256)（共 19 檔）
- **核心不變量**：
  - `src-tauri/schema/schema_core_15004.sql` SHA-256：`374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2`（未變）
  - `src-tauri/schema/schema_lab_15004.sql` SHA-256：`9f46182b0fa3f46e0bb06601fd3189c6ff9c8d1094aee9881fe704d6f4268d04`（`OBJECT_HASH`: `03a744e68ef0d9b7ab2d7feac9a3becf31598818382bbae6ad41fe5f98ac31ef`）
  - 受保護 Core 檔案（`schema_core_15004.sql`、`tauri.android-full.conf.json`、`TrialPolicy.java`、`TrialUpdate.java`、`NativeTrial.java`）零更動
  - 生產 Android UI 檔（`src/android-v15-full/`、`src/android-v15-a/` 非測試檔）**0 處** 出現「鏡子／鏡像」

## 離線驗證摘要（詳見 [verification.txt](verification.txt)）

1. **TypeScript、Vitest 與 Vite**：`pnpm exec tsc --noEmit`（0 錯誤）；`pnpm exec vitest run src/android-v15-full src/android-v15-a --maxWorkers=1 --minWorkers=1`（12 檔／80 測試通過）；`pnpm exec vite build --mode android-v15-full`（131 modules）通過。
2. **三套純 JVM 測試**：`TrialPolicyTest`（62 項負向檢查）、`TrialUpdateTest`（350 項拒絕檢查）與新增 `LabPolicyTest`（新初始化、超過 48 次累計送出、崩潰安全 `pending`／手動 `resume`、簽章 SHA-256 格式驗證、82 項負向檢查）全部通過。
3. **隔離 Linux Native Rust（Core 與 Lab 雙模式）**：
   - `android-v15-full`（Core）：4/4 聚焦測試通過（含 `core_real_database_identity_generation_cas_and_reopen`、`core_update_never_initializes_a_missing_or_empty_profile`、`u5_three_moments_wire_and_clarification`、`full_portability_pins_revisions_across_reopen_and_excludes_retired_content`）。
   - `android-v15-lab`（Lab）：4/4 聚焦測試通過（含驗證 `schema_lab_15004.sql` 與 `DDL_HASH`/`OBJECT_HASH`、`com.lifeos.review.v15.lab`、`life-os/android-v15-lab/schema-3`、與 Core 跨 App 隔離、35 輪超過 64 筆收據上限自動結案＋多來源手動 `view_draft`＋舊協議 4 相容、匯出隔離）。
4. **非交付用 Android 編譯與 Manifest 查核（Lab 與 Core 雙模式）**：
   - Lab `0.5.0 / vc1`：`cargo check --offline --locked --target aarch64-linux-android --no-default-features --features android-v15-lab --lib`、`prepare-android-a-gradle.py --lab --lab-signer-sha256 <64-zero-test-hex>`（確認 `isMinifyEnabled = false` 與 `usesCleartextTraffic = "false"`）、`./gradlew --offline :app:compileReleaseJavaWithJavac`（33 tasks）與 `tests/android-full/manifest_lab.py` 全數通過。
   - Core `0.4.8 / vc27`：`cargo check --offline --locked --target aarch64-linux-android --no-default-features --features android-v15-full --lib`、`prepare-android-a-gradle.py --full`、`:app:processDebugManifest`（8 tasks）與 `tests/android-full/manifest.py` 全數通過。
   - **環境說明**：因本 GCE VM 直連 Maven Central 遭遇 Cloudflare `HTTP 429`，`gradlew --offline` 搭配 `/tmp` 暫存 init script 使用 Google 官方 GCS Maven Central 鏡像快取（未寫入 repo）。
5. **靜態 APK 驗證工具**：新增 `tests/android-full/lab_apk.py`，將於 Private 簽署 Repo `mattlin715/life-os-lab-signer` 產出已簽 Release APK 後執行完整 ZIP、DEX、`.so` 與簽章指紋驗證。

## 明確未執行與後續步驟

- **未執行項目**：未呼叫真實 Gemini、未連接實機、未於本 VM 建置或簽署交付 APK、未執行 Windows canonical `scripts/verify.ps1`、未執行需外部主機夾具之 `core_update_reopens_vc22..vc26`。
- **下一步**：由本人在本機電腦產生長期非 production keystore，將 5 項機密與公開憑證指紋填入 Private Repo `mattlin715/life-os-lab-signer` 的 GitHub Actions Secrets，手動觸發 `workflow_dispatch` 建置並下載安裝 `Life OS Lab`（與原 `Life OS Core 0.4.8 / vc27` 並存）。
