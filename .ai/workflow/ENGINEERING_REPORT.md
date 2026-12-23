# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 1c53fd18b15e5f469c477de96592e5d65b623f24
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-23T03:12:39.721776+00:00

## Implementation Summary

依本人 13A 差距回報還原 v15 原件。產品 4c6d22c5f1c7d9d5de9beda21158c9776b74f61b，證據 1c53fd18b15e5f469c477de96592e5d65b623f24。屬 Full 工程修正，仍待本人查核。

## Existing System Areas Inspected

固定原件 91eb8d73、先前走讀、原生 15003、Exact02、ADR-0010／0011／0014 的限定方向、AndroidAApp、Full 與主入口。保留 V15-FULL-01 A 和 V15-FULL-02 A。

## Files Added

src/android-v15-full/v15 的手機畫面、原生連接、授權及本機字體，tests/android-full 的原件索引、逐步與直接比對、原生走讀，以及 docs/validation/v15-parity。

## Files Modified

src/main.tsx、vite.config.ts、src-tauri/src/full_ipc.rs 的測試組態及 tests/android-full/review_station.py。未改治理工具。

## Files Deleted

未刪除原件、歷史產品、測試、證據或既有資料。

## Behavior Changed

Full 從舊 Core 共用版面改走原始手機結構與樣式。原型有 21 頁，實際建置走讀 19 頁。真實操作透過原生版本、同意、保存及查回，查找依片刻版本判定。未將故事或示例答案納入產品。

## Data Model Impact

無資料模型變更。沿用限定 15003 合成 profile、現有 Tx P 與 Tx E，既有資料安全限制不變。

## Migration Impact

不執行遷移、覆蓋、正式環境寫入或舊裝置操作。

## Provenance Impact

保留版本、引用時的內容、移除標記、本人處置及原生核對。修訂遇漂移須重看，不自動重綁。

## Historical Context Impact

跨理解與多經驗語意未擴張。「一起看看」僅在本機閱讀及自寫，未開放跨經驗 AI。

## Consent Impact

保留精確預覽、拒絕、跳過、取消及結束。草稿放棄獨立確認，未知保存只查回，保留選擇不預勾。

## Provider Transmission Impact

未連真實 Gemini，未使用金鑰或增加費用。合成問題限 Linux 測試。後續 BYOK 須依正式環境與授權。

## Tests Added

固定原件條件索引、21 頁共用元件雙端比對、五寬獨立操作、實際建置與原生資料庫走讀、失聯後查回、條件交集、來源更正與移除、匯出及三語標示。

## Tests Executed

見 docs/validation/v15-parity/README.md 與 checks.json。TypeScript、Vitest、兩種 Vite 模式、Linux Rust、Chromium 原件與直接操作、原生走讀和 Android ARM64 資產核對。

## Verification Results

最終登記項目均 exit 0。前端 68 檔 634 通過，Linux 292 通過及 6 輔助入口忽略。原件主走讀 209 及補充 99 步相符，24,870 筆元素，84 項額外寬度。27 組同資料及 10 組直接操作 PNG 相同。核對 17 個嵌入資產，除錯與失敗紀錄見證據。

## Manual Verification Required

docs/validation/v15-parity/MANUAL.md。13A 五項必須由本人逐項查核。真實模型、Android 鍵盤、系統返回及選檔另待驗證。

## Documentation Updates

保留前次決策，固定 21 頁對照、使用情境、操作與分歧、逐元素量測及 110 個證據檔案摘要。

## ADR Impact

未變更 ADR。13A 未通過不得進入 11B 方案與 Phase 4。保留 14B、ADR-0013、R3、M2-D／036 原狀。

## Deviations From Plan

保留當次同意、放棄確認、實際清除後果及原生出處核對等必要差異。原型遠端字型改用授權本機字型。未包裝原始 HTML。

## Known Limitations

930 筆為靜態判準，不能推論分歧全覆蓋。AI 的觀察與回應未在本批原生走讀驗證。尚未完成整體跨時及跨理解路徑，無新版 Windows canonical 或 APK。

## Remaining Risks

合成走讀不代表實機、實際服務或本人判斷。不同裝置字體和鍵盤可能有差異。ARM64 122 則警告。R1 限制及匯出副本風險仍在。

## Git State

專用 codex/v15-android-full-experience。全部變更見 d70698c..1c53fd1。舊 Windows 只屬原來源。無主線變更。

## Engineer Completion Status

工程進行中。V15-FULL-13A-R1 待本人查核。未送整體 validation，未宣告 Founder 接受、Theory Alignment Review、完成、封存、合併或發布。
