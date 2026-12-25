# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 01ad7f78b9d4708dc7467b85355a3a60fcc3c704
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-25T15:08:50.444133+00:00

## Implementation Summary

V15-FULL-11B A 依本人原話登記。限全新合成 15004。實作兩片刻差異、明選本人觀點提問與未啟用的原生通道。依後續本人要求調整單片刻參考的保留預設。

## Existing System Areas Inspected

核對 11B 核定原件、原始 HTML、Full 手機流程、原生准入、來源、回答與依賴、匯出、收據、架構 11 及單次授權。

## Files Added

新增 schema_core_15004.sql、full_compare.rs、full_compare_store.rs、full_compare_tests.rs、compare.jsx、phone_comparison.py 和 docs/validation/v15-15004。

## Files Modified

修改 Full 手機選取、問答、保存、出處、審閱和匯出，固定身分、Android IPC、交易驗證、清理、測試與流程文件。

## Files Deleted

無。

## Behavior Changed

成功取得單片刻回饋或補充後的新回應才勾選保留。明確取消後返回不重設。收合顯示本次狀態。保存理解才按勾選寫入。理解單獨回看不自動加入母片刻。本人明選兩事件才能申請比較，提問不會產生可接受的假設。

## Data Model Impact

依核定 DDL SHA-256 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2，八張新表、七種 core_ack 命令、完整匯出格式 4 共 40 區段。選項預設變動不新增持久欄位。

## Migration Impact

只允許全空隔離合成環境。保持原有 15001 至 15003 身分拒絕及限定 R1。未執行遷移或舊庫更新。

## Provenance Impact

片刻版本、本人說法、採用、AI 原文與引文分離。失效只保留現行已接受文字和非內容出處。未接受無正文。已存資料不追補 AI 回應。

## Historical Context Impact

本人明選、直接一層、過時出處不得替換。觀點不算事件。對未證實資格拒絕，未提供重複、變化或多來源起草。

## Consent Impact

保留 AI 參考的預設值不授權傳輸、採用、起草或接受。新的比較和提問有各自的 120 秒預覽和單次消耗。保留 14B。

## Provider Transmission Impact

本次無真實模型、金鑰、外送或費用。僅 Linux 測試程式提供標明離線的合成示例。Android 跨經驗服務維持關閉。

## Tests Added

新增來源資格、重送、時限、大小、角色、斷線、交錯刪除、失效、封存、30 天清理重啟、單獨觀點與連結片刻。回歸預設勾選、收合、取消、返回、保存與不外送。

## Tests Executed

使用 TypeScript、Vitest、Vite、Rust 隔離原生測試、SQLite DDL、Chromium 及 ARM64 編譯和逐檔比對。分版結果與早期失敗詳見證據。

## Verification Results

前端 68 檔 634 項通過。相同原生來源 302 過、6 工具用例忽略，10 項專測均過。最新版手機問答 52 項、多來源 6 組、ARM64 函式庫嵌入 17 項均過。未主張完整產品通過。

## Manual Verification Required

保留 14B 三語本人矩陣、合格裝置、Keystore、SAF、實際 Gemini 合成故事與逐次同意。13A R6 A 僅適用已核定的③④。

## Documentation Updates

docs/validation/v15-15004/README.md、核定原件、合成畫面、分版驗證與 SHA256SUMS。

## ADR Impact

未改 ADR。11B A 限新合成 15004。維持 14B、15B、16B、ADR-0013、R3 和 M2-D／036 的限制。

## Deviations From Plan

依本人要求變更保留選項初始值。既有單片刻保留及拒絕交易未改。維持明選、明示保存與傳送分離。

## Known Limitations

跨經驗比較只有限定的離線工程驗證。未試用真實模型、三語完整體驗、最終 Windows canonical、簽章安裝包或實機。

## Remaining Risks

語意判斷與獨立性不能由固定示例證實。實機生命週期、時鐘及傳輸風險待驗。保存假設會保留精確分享副本，匯出外部檔案無法撤回。

## Git State

專用 codex/v15-android-full-experience，產品 b93e88f072b341c950e34446d8ec5f58cbfafb12，證據 01ad7f78b9d4708dc7467b85355a3a60fcc3c704。未改 develop 或 main。

## Engineer Completion Status

工程進行中。持續收斂剩餘資格、用途與驗證。14B 未開始，未宣告驗收、合併或發布。
