# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 3be650eae202d33285f82cb041beec250d19c291
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-24T15:13:49.668593+00:00

## Implementation Summary

依 V15-FULL-13A-R4 回報調整多選標籤與匯出說明。產品 8a8a18509e3d50bec614abee5b4381b58000a6a4，證據 3be650eae202d33285f82cb041beec250d19c291。①已通過，②待新版體驗，③④工程代驗，⑤本人確認匯出操作 OK。

## Existing System Areas Inspected

檢視 V15-FULL-02 A 本機標籤契約、原生條件交集、手機選取、日期與略過狀態、完整匯出和 ADR-0014 第 11 項。

## Files Added

tests/android-full/phone_choice.py、docs/validation/v15-tag-choice。

## Files Modified

MomentTags.tsx、PrivateTools.tsx、手機 activity 與 phone、查核站、標籤與原生操作腳本。

## Files Deleted

無刪除既有產品檔案或封存證據。

## Behavior Changed

手機兩入口多選任一標籤，精確命中後依版本去重。顯示日期、文字與略過排除原因。匯出說明標明版本筆數、用途及還原限制，合成站先顯示現行片刻與理解節錄再展開 JSON。

## Data Model Impact

不改原生查詢、交易、寫入或匯出內容。保留 15003、R1、CAS、receipt。未實作匯入。

## Migration Impact

無遷移、舊裝置操作或正式環境寫入。

## Provenance Impact

標籤依精確類別、詞及價值配對核對，未命中不補猜。匯出節錄只用本人確認後文件的現行有正文版本，完整歷史在 JSON。

## Historical Context Impact

本人指定多選顯示任一相符片刻。原生仍取交集，前端各查一項後取聯集。部分失敗保留原結果。放寬條件不改變勾選，不自行顯示略過項目。

## Consent Impact

本人明確勾選，僅按要求放寬日期及關鍵字。匯出需逐次核對，未取得匯入、正式遷移或還原權限。

## Provider Transmission Impact

離線合成查核，不提供憑證、不呼叫真實模型、無新增費用。版本頁不讀取金鑰。

## Tests Added

--choice 核對 AA 與 AAA、四類單選、聯集、日期與略過、取消及部分失敗。核對查核站的節錄和原始 JSON。

## Tests Executed

TypeScript、Vitest、Full Vite、原生 core_local_filter 兩項、Chromium 查核、HTML 直接比對、ARM64 dev 嵌入驗證。

## Verification Results

前版兩入口多選漏找和日期說明缺失可重現，單一主題或情緒在同條件下未重現漏找。最終各項 exit 0。68 檔 634 項、原生兩項、單項兩入口八次命中、多選兩筆、19 頁走讀、32 區段、18 項前輪回歸、10 對寫片刻圖片、17 個嵌入檔案。

## Manual Verification Required

請就②新版回報。①本人第三輪通過，③④工程代驗，⑤本人第四輪確認匯出操作 OK，不推論已驗證正式還原或實機寫檔。保留架構 12 第 37 行。

## Documentation Updates

記錄第四輪本人回報、可重現與未重現項目、測試和換機建議。詳見 docs/validation/v15-tag-choice。

## ADR Impact

無 ADR 變動。保留 13A、11B、14B、ADR-0013、R3、M2-D／036。

## Deviations From Plan

依本輪本人指示，手機標籤從全部符合改為任一符合。查核站閱讀節錄保留原文件。換機為評估，未更動還原禁令。

## Known Limitations

先前單項漏找原因未能確定。多選逐項查詢，未量測大量標籤實機延遲。無新 Windows canonical、APK、正式檔案寫入或換機導入。

## Remaining Risks

Android ARM64 dev 編譯產生 122 則警告。合成環境不能確認實機輸入、Keystore、系統選檔或模型品質。匯出副本風險及 R1 限制仍在。

## Git State

僅 codex/v15-android-full-experience。產品和證據分別固定。舊 Windows PASS 僅屬原來源。

## Engineer Completion Status

工程進行中。V15-FULL-13A-R5 保留本人查核。未進 11B 或 Phase 4，未宣告驗收、結案、封存、合併或發布。
