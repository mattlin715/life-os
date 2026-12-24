# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 7ca0f828b863908155c979c588275ac3392f95a4
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-24T04:05:37.387649+00:00

## Implementation Summary

依 V15-FULL-13A-R3 本人回報調整片刻操作、標籤及設定。產品 48ed1a701db269dbcdcdcf256102ffc6c784160c，證據 7ca0f828b863908155c979c588275ac3392f95a4。本人已通過第三輪①，③④由工程代驗，②⑤待本人回報。

## Existing System Areas Inspected

原件 v15 HTML 第 400、406、516 行，Full 手機入口、問答版本與更正、日期與出處、標籤查找和原生有效版本限定。

## Files Added

MomentTags.tsx、tests/android-full/phone_tags.py、docs/validation/v15-tags。

## Files Modified

Full 的活動頁、查找、出處與問答、設定、樣式、記錄日期、Full IPC 和篩選唯讀查詢、合成查核站及回歸。未改治理工具。

## Files Deleted

無刪除既有產品檔案或封存證據。

## Behavior Changed

片刻管理回到略過與刪除。修改和標籤在正文旁，已留的問答在思考紀錄。單一提問入口依有無思考紀錄換名。手寫及選用 AI 起草分開。設定直接開版本頁。日期與出處切換明確標示作用範圍。

## Data Model Impact

沿用 15003、Tx P、Tx E、CAS、receipt、既有標籤及匯出格式。新增 Full 唯讀 list_tags 只列現行有效版本的詞，不回傳片刻 ID 或內容。

## Migration Impact

無遷移、舊裝置操作或正式環境寫入。

## Provenance Impact

出處顯示沿用原有版本與依賴邊。開啟問答不會啟動 AI 或清掉問答草稿。更正與移除依原版次與預覽操作，不重綁。

## Historical Context Impact

僅以本人留下的標籤查找，交集、日期及勾選各自保留原意。無推測、跨經驗送出或新持久化。

## Consent Impact

原有揭露與確認不變。取消更正或清除不寫入。整組清除需明確確認。選取標籤不代表同意分享。

## Provider Transmission Impact

離線合成查核，不提供憑證、不呼叫真實模型、無新增費用。版本頁不讀取金鑰。

## Tests Added

--tags 覆蓋入口、日期、標籤、兩版回答三語出處、取消、清舊版和整組移除。--verify 保留真實交集命中與未命中。

## Tests Executed

Full Vite、TypeScript、Vitest、Linux Rust 合成、Chromium、原件直接比對及 Android ARM64 dev 嵌入驗證。

## Verification Results

最終各項 exit 0。Linux Rust 292 通過、6 個輔助入口忽略，前端 68 檔 634 項。原生走讀 19 頁、32 區段匯出、37 項單一問答及 18 項前輪回歸、10 對寫片刻對照與 17 項嵌入相符。前版失敗與中途測試修正詳見 docs/validation/v15-tags/README.md。

## Manual Verification Required

本人第三輪①已通過。②新版體驗與⑤匯出待回報。③④工程代驗通過，未登記本人手動通過。架構 12 第 37 行門檻持續有效。

## Documentation Updates

封存第三輪原話，更新第四輪說明、核對步驟、畫面、雜湊與結果。

## ADR Impact

無 ADR 變動。保留 13A、11B、14B、ADR-0013、R3、M2-D／036。

## Deviations From Plan

保留結構化檢索能力，依本人回報改用已存標籤。工程代驗與本人決定分開。

## Known Limitations

主介面繁中。出處有繁中、英、日說明。多份片刻或理解的共同 AI 分析未開放。無新 APK 或 Windows canonical。

## Remaining Risks

Android ARM64 dev 編譯產生 122 則警告。合成環境不能確認實機輸入、Keystore、系統選檔或模型品質。匯出副本風險及 R1 限制仍在。

## Git State

僅 codex/v15-android-full-experience。產品和證據分別固定。舊 Windows PASS 僅屬原來源。

## Engineer Completion Status

工程進行中。V15-FULL-13A-R4 保留本人查核。未進 11B 或 Phase 4，未宣告驗收、結案、封存、合併或發布。
