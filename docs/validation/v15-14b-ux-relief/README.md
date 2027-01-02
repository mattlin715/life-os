# Life OS v15 五項體驗改進（含方案 5-A）離線工程驗證紀錄

本目錄記錄依 [本人核定](FOUNDER_DECISION.md) 於 `codex/v15-android-full-experience` 完成的 5 項體驗改進實作與全套離線工程驗證證據。本輪僅完成來源實作、離線測試與非交付用 Android 編譯查核，尚未簽署交付新版 APK，亦未延長既有試驗期限、未增加 48 次額度、未更動 `15004` DDL 或 ADR 狀態。

## 來源對應

- **產品提交**：`a995efc4f2f80b5024eba923413201167f93c279`
- **前版交接起點**：`d962410d2029caaae7bc264a84bacaf7062924bb`
- **變更檔案與雜湊**：見 [PRODUCT.sha256](PRODUCT.sha256)（共 28 檔）
- **核心邊界不變量**：
  - `src-tauri/schema/schema_core_15004.sql` SHA-256：`374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2`（未變）
  - `src-tauri/tauri.android-full.conf.json`、`TrialPolicy.java`、`TrialUpdate.java`、`NativeTrial.java` 未變（維持 `0.4.8／vc27`、`2027-01-03 23:33` 台灣時間截止、48 次合計上限）
  - 對話協議由 `4` 升為 `5`，既有 `p4_attempt.harness IN (2, 3, 4, 5)` 向下相容可讀
  - 生產 Android UI 檔（`src/android-v15-full/`、`src/android-v15-a/` 非測試檔）已掃描確認 **0 處** 出現「鏡子／鏡像」

## 離線驗證摘要（詳見 [verification.txt](verification.txt)）

1. **TypeScript 與 Vitest**：`pnpm exec tsc --noEmit`（0 錯誤）；`pnpm exec vitest run src/android-v15-full src/android-v15-a --maxWorkers=1 --minWorkers=1`（12 檔／80 測試全部通過，含 `externalChat.test.ts`、`Results.test.tsx` 與 `reviewPacket.test.ts` 協議 5 與第 4／6 輪測試）。
2. **Vite 建置與純 JVM 試驗策略**：`pnpm exec vite build --mode android-v15-full` 通過；`TrialPolicyTest`（62 項負向檢查）與 `TrialUpdateTest`（350 項拒絕檢查）原檔未動且全部通過。
3. **隔離 Linux Native Rust 與 Schema／選取隔離**：
   - `tests/android-full/host.sh` 抽取並驗證 `Cargo.lock` SHA-256 一致。
   - `comparison_tests::*`（含 `u3_*`、`u4_*`、`u5_*` 及新增 `u5_soft_pause_receipt_cap_and_multi_source_draft` 實測連續 35 輪＝70 筆 `p4_consume`／`p4_settle` 超過 64 筆收據上限皆自動結案、多來源手動 `view_draft` 採用並自動結案、歷史 `harness=4` 紀錄重開相容）、`full_local_tests::*`、`full_disclosure::*`、`reflection::*`、`p2_*`、`p4_*` 全部通過。
   - `tests/android-full/u5_schema.py`（3 組來源各 4 輪＝12 次，協議 5、無 `note_quotes`）與 `tests/android-full/isolated_selection.py` 全部通過。
4. **Chromium 端對端流程（5/5 通過）**：
   - `--dialogue`、`--views`、`--draft`、`--thoughts`、`--verify` 全部通過（含第 3 輪軟性停頓、第 4 輪續聊、純口語外部討論文字開關切換、結構化作者與輪次時間軸、零 AI 帶入本人補充、把補充記成新片刻、安全退出草稿保護、F1 5 次遺失回執恢復與 40 區段匯出）。
   - **環境說明**：本 Linux VM（Ubuntu 24.04）無 `/usr/bin/chromium` deb 套件；未更動 repo `tests/android-full/review_station.py`，改於 `/tmp` 暫存複本僅將 `executable_path` 指向 Playwright 官方沙盒 Chromium（嚴格維持 `chromium_sandbox=True`）。
5. **非交付用 Android 編譯與 Manifest 查核（`unset LIFE_OS_FOUNDER_U5`）**：
   - `cargo check --offline --locked --target aarch64-linux-android --no-default-features --features android-v15-full --lib` 通過。
   - `./gradlew --offline :app:compileDebugJavaWithJavac`（33 tasks，含新增 `copySensitive` 之 `CorePlugin.java`）通過；`tests/android-full/manifest.py` 驗證 `0.4.8 vc27`、無新增權限、停用 debug/backup 通過。
   - **環境說明**：因本 VM 直連 Maven Central 遭遇 Cloudflare `HTTP 429`，`gradlew --offline` 搭配 `/tmp` 暫存 init script 使用 Google 官方 GCS Maven Central 鏡像快取（未寫入 repo）。
6. **治理與歷史查核**：`docs/handoffs/v15-antigravity/verify_handoff.py`（vc22–vc27 共 129 hashes）與 `node scripts/ai-workflow.mjs validate` 皆通過。

## 明確未執行與下一步簽章路徑

- **未執行項目**：未呼叫真實 Gemini、未連接實機、未建置或簽署交付 APK、未執行 Windows canonical `scripts/verify.ps1`、未執行需外部主機夾具之 `core_update_reopens_vc22..vc26`；非本次範圍之 Linux 檔案系統 `filesystem_safety`／`init_repair` 既有 4 項環境敏感測試於 VM 中未另行排除。
- **下一版實機驗證 APK 簽章路徑**：依 [ANDROID_SIGNING.md](../../handoffs/v15-antigravity/ANDROID_SIGNING.md)，本 Antigravity VM 不持有原簽署私鑰（憑證 SHA-256 `e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e`）。交付下一版前，須由 Founder 擇一核定：
  - **路徑 A（原地更新 `vc27 → vc28 / 0.4.9`，沿用原簽署端）**：由 Antigravity 準備並驗證 `0.4.9 / vc28` 升版提交，由原簽署環境（舊 Codex／原保管環境）審核該 commit 後以原憑證簽署交付，不匯出或移轉私鑰；並須明確確認 `2027-01-03 23:33`（台灣時間）試驗期限與 48 次額度邊界。
  - **路徑 B（獨立 App ID ＋ 長期非 production 簽署備援）**：原裝置上的 `com.lifeos.review.v15.core`（`0.4.8 / vc27`）與舊 `0.3.15 / vc16` 完整保留不動，另立全新獨立 App ID 與長期非 production 簽署服務（不繼承舊資料、用量與授權）。
