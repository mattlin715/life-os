# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: e7e86d72f93c2489ae9e3a105bf6a3b774ec2333
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-22T09:56:04.620481+00:00

## Implementation Summary

在 V15-FULL-01 A 明示授權內推進 Full。產品來源 40487ddd7799210dae64d77fb6a027bcfc605fbd，V15-FULL-02 提案 a95f1fa70d26c5d8e9e37fc493f5790f0e64684c。本批是工程檢查點，完整候選尚未成立。

## Existing System Areas Inspected

重核原型 91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96、原走讀 166 筆、Exact02、架構 11／12／16、ADR-0009 至 0014、原生准入、交易、匯出及既有 Gemini 技術。

## Files Added

Full 獨立設定與入口、schema_core_15002.sql、full_local、full_portability、full_mobile、full_reflection、full_review、full_answers、F/Settings、PrivateTools、Lineage、Companion、Android Java 橋接與隔離測試。

## Files Modified

A host、transactions、API、AndroidAApp、client、Results、CSS、Gradle 前置、ARM64 身分與資產檢查，詳見 git diff 672815a..40487dd。

## Files Deleted

本批未刪除產品檔案，舊證據與正式事件鏈保留。

## Behavior Changed

獨立包名、名稱與設定、邀請、暫放、略過、小提醒、問答保存更正及刪除、理解及 AI 作者區分、審閱後保留與匯出。取消時清除選擇。觸控區域不再因 hover 移動。

## Data Model Impact

僅全新 15002。SQL 739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845。限定 R1、Tx P、唯一 Tx E 與 core_ack。15003 提案只在記憶體內試算，未接入產品。

## Migration Impact

不升級、不搬移、不探查其他身分。舊 15001、R3、M2-D／036 與 ADR-0013 狀態保持原樣。

## Provenance Impact

片刻、問答、理解與 AI 參考各自綁定版本及作者。檢查 model、purpose、輸入順序、循環、修改前後依賴及內容清除。拒絕歷史及敏感分類需 V15-FULL-02。

## Historical Context Impact

只允許讀取明選項。沒有歷史傳輸、跨經驗推論、假設接受或將理解當事件。保留 3B、6A 的限定方向。

## Consent Impact

逐次揭露目的、目的地、作者、版本、實際請求及處理說明。保留偏好僅展開選擇。取消、未知、逾期、背景與錯誤情境不得推定同意。

## Provider Transmission Impact

原生 BYOK 只限設定。技術基準 Gemini gemini-3.1-flash-lite／core.single.zh-Hant.1。未使用真實憑證、沒有正式外送，資格、費用、版本、裝置與品質仍待驗。

## Tests Added

新增完整性拒絕、舊回答修正與清除、重開、授權及取消、選擇收合、位置穩定、出處與匯出重算、APK 內嵌 Brotli 檢查。

## Tests Executed

見 docs/validation/v15-full-a/README.md、tests/exits.json 和逐筆證據。前端、隔離 Rust、Chromium、Java 注入後端與 Android ARM64 debug。

## Verification Results

前端 67 檔 630 項，原生 287 通過、6 個輔助入口略過，瀏覽器 CORE 14 項、匯出 29 區段、Java 26 個檢查。錯誤重現與修正前後結果另列。未登記 Windows 或實機 PASS。

## Manual Verification Required

保留 13A 五項 Founder 本人手動操作。需獲准 Android 環境驗證輸入法、系統返回、Keystore、SAF 與真實 S1–S3、新案例及 14B。不得安裝中間包要求產品驗收。

## Documentation Updates

docs/validation/v15-full-a 的對照、已核定記錄、實作、錯誤、證據與 V15-FULL-02。保留原 v15-full 走讀。

## ADR Impact

未自行改動任何 ADR 狀態。依已核定範圍執行 ADR-0014 描述的本機與單片刻工程，新增精確資料決策待核。

## Deviations From Plan

工程來源與證據分開提交。因主機缺 WebKitGTK 以鎖定的測試抽取執行 Linux 測試，另建真正 ARM64 lib。增量壓縮包有多餘空間，已用新輸出重包及重驗。

## Known Limitations

13A 仍有缺口。未完成 AI 全流程、所有畫面、完整一層關聯、跨時比較、真實模型、實機及新 Windows canonical。沒有 Founder 交付。

## Remaining Risks

資料標籤可能敏感，摘要仍有比對風險。R1 在最終准入前可能進行 pager 寫入。外部副本無法撤回。保留 11B 與 14B。

## Git State

只用 codex/v15-android-full-experience。舊 Windows bd58c627524b31d335f64c6166c695018a1f98a3 只綁 6fc57e41281085cf963bebb74cb249d7012aee12。完整交接 09811c8252ca55bfa82fbdcd01fd80756aadd7ec。

## Engineer Completion Status

工程進行中。下一個決策是 V15-FULL-02。未進 validation，未宣告 Founder 接受、Theory Alignment Review、completed、archive、merge 或 release。
