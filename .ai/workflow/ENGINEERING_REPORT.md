# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 069fcc67a37485e76da8bc0fe1968b1d3477547a
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-22T15:30:42.070071+00:00

## Implementation Summary

執行 V15-FULL-02 A。工程產品 d36f3edd52af0091938d22d2d601312c582730b1，驗證證據 069fcc67a37485e76da8bc0fe1968b1d3477547a。僅推進全新隔離合成的 Phase 3 工程，完整產品尚未成立。

## Existing System Areas Inspected

沿用 V15-FULL-01 A、3B 及 6A 限定方向。核對架構 11／12／16、ADR-0010／0011、Exact02、15002 與核定 15003、准入、偏好、交易、決策、問答及匯出。

## Files Added

schema_core_15003.sql、full_filters.rs、full_ledger.rs、LocalTerms.tsx 與測試、phase3.py、phase3_contract.py、review_station.py 和 docs/validation/v15-full-02。

## Files Modified

原生 host、API、transactions、Full 檢閱與問答、匯出、Android 設定、編輯與查回、Companion、Lineage、Review、偏好與相關測試。完整差異見 878f98a..069fcc6。

## Files Deleted

未刪除產品檔案或舊證據。保留原工作流鏈與舊候選。

## Behavior Changed

明確拒絕或跳過精確版本，可讀歷史、更正、清除單一舊回答、移除問答。顯示偏好只決定是否展開。新選項不預勾。可用四種本人填寫的條件搭配日期。

## Data Model Impact

嚴限新合成 15003，SHA-256 5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b。限定 R1，Tx P、唯一業務 Tx E、core_ack 和 CAS。資料身分不符或混合時保全。

## Migration Impact

15001 和 15002 SQL 保留，禁止升降級及原地覆蓋。R3、M2-D／036 STOP 與 ADR-0013 不變。

## Provenance Impact

原生隨機版本綁定精確來源和內容摘要。按當事人動作分離技術結果與本人處置。拒絕不落原文，父項刪除同交易清除摘要與條件。完整匯出格式 3。

## Historical Context Impact

事件不作模型資料。本人填寫的條件限本機精確匹配，沒有推定欄位、背景建檔、跨經驗或自動重綁。舊版不作新脈絡。

## Consent Impact

關閉、取消及無動作不視為拒絕、跳過或同意。留存、清除和完整匯出需明確操作。未知只供查回。

## Provider Transmission Impact

本批無真實 Gemini、金鑰或費用。離線問題僅供測試。三份合成請求均不含條件標籤。真實 BYOK 只可日後於獲准裝置設定使用。

## Tests Added

新增混合身分、事件與內容竄改、條件交集與 CAS、失聯查回、單版清除、請求到期、父項隔離及瀏覽器連續操作。

## Tests Executed

見 docs/validation/v15-full-02/README.md 與 tests/exits.json。TypeScript、Vitest、兩模式 Vite、Linux Rust、SQL、Chromium、Java、Android ARM64 debug。

## Verification Results

最終 18 組 exit 0。前端 68 檔 634 通過。原生 292 通過、6 個輔助入口略過。CORE 14 例，匯出 32 區段，Java 注入 26 項，19 個畫面。五次測試假設或定位錯誤已修正及重測。

## Manual Verification Required

架構 12 第 37 行與核定 A 要求 13A 五項本人查核。請見 docs/validation/v15-full-02/MANUAL.md。後續實機鍵盤、返回、SAF、Keystore、真實 S1–S3 和 14B 尚待驗。

## Documentation Updates

在 docs/validation/v15-full-02 固定 V15-FULL-02 核定、合成查核說明、工程結果及 48 個檔案摘要。前次對照與所有 65 個舊摘要重驗。

## ADR Impact

未更動 ADR 或治理工具。保留 11B 於 13A 真正通過後才可提案，14B 保留。

## Deviations From Plan

主機缺 WebKitGTK，以 Linux 測試抽取和真 Android ARM64 建置分別驗證。內部工程包因全新契約遞增為 0.4.1 vc20，保留簽章，沒有分發。

## Known Limitations

實機與真實模型未驗，未完成原型全流程、一層關聯及跨時比較。無本批 Windows canonical。未進 Phase 4。

## Remaining Risks

摘要有比對風險。匯出副本無法收回。R1 仍有完整准入前 pager 寫入的既有限制。實際翻譯、可理解性及模型品質不能靠自動化決定。

## Git State

專用 codex/v15-android-full-experience。舊 Windows bd58c627524b31d335f64c6166c695018a1f98a3 僅對 6fc57e41281085cf963bebb74cb249d7012aee12 有效。

## Engineer Completion Status

工程進行中，V15-FULL-13A 待本人操作。未送整體 validation、未宣告 Founder 接受、Theory Alignment Review、completed、archive、merge 或 release。
