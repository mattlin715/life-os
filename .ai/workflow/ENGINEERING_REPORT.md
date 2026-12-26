# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: f19f7c637720edb6802730ea4669261abd9d4684
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-26T07:38:50.776768+00:00

## Implementation Summary

依 V15-FULL-11B A 實作全新合成 15004 的多片刻回看與理解起草。兩件差異、觀點提問、重複、變化與起草各用獨立同意。保留 14B，未啟用 Android 跨經驗傳送。

## Existing System Areas Inspected

核對 11B 核定原件、原始 HTML、Full 手機流程、原生准入、來源、回答與依賴、匯出、收據、架構 11 及單次授權。

## Files Added

新增 full_period.rs、full_draft.rs、phone_timeline.py、phone_draft.py、docs/validation/v15-11b-drafting。前次新增檔案與舊結果保留於 v15-15004。

## Files Modified

修改 Full 手機選取、問答、起草、保存、作者與出處、原生版本核對、u_create 和 u_revise 交易、解除採用、匯出查閱及測試。檔案差異見 4a82e7f 和 e26c28ebc4afe50d5e43b5b5278ae78ab1095391。

## Files Deleted

無。

## Behavior Changed

新回應的單片刻 AI 參考維持本人要求的預設勾選。多片刻另選用途和回答，逐項顯示引文及反例。起草另行揭露，關閉和拒絕分開。採用後可復原或修改，明確保存才提交。

## Data Model Impact

15004 核定 DDL 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2 不變，維持八表、七種 core_ack 及 40 區段匯出。起草只用原理解收據。

## Migration Impact

只允許全空隔離合成環境。保持原有 15001 至 15003 身分拒絕及限定 R1。未執行遷移或舊庫更新。

## Provenance Impact

每筆回看來源只綁明選版本。更正或刪除回答先列影響，提交時核對依賴並同筆清除舊封包。起草採用紀錄與理解同交易，不另存原稿或雙掛 core_assistance。

## Historical Context Impact

重複及變化至少三件獨立片刻、兩個所選範圍內的當地日期和兩件各有已存相關回答。觀點不是獨立事件。起草不送編輯文字、未選母片刻、AI 原文或過時出處。

## Consent Impact

單片刻預設保留不延伸至其他用途。回看回答預設未勾選，變更須重新確認。各次預覽有效 120 秒。拒絕、關閉、復原、採用、保存各自獨立。

## Provider Transmission Impact

本次無真實模型、金鑰、外送或費用。僅 Linux 測試程式提供標明離線的合成示例。Android 跨經驗服務維持關閉。

## Tests Added

跨日邊界、缺少有效回答、錯誤反例、來源過時、關閉與拒絕、採用與復原、原文及修改採用、來源次序和摘要替換、舊令牌、刪除與匯出。

## Tests Executed

使用 TypeScript、Vitest、Vite、Rust 隔離原生測試、SQLite DDL、Chromium 及 ARM64 編譯和逐檔比對。分版結果與早期失敗詳見證據。

## Verification Results

前端 68 檔 634 項、Linux 原生 305 過與 6 個工具用例略過，內含 13 項專測。6 組 Chromium 手機流程、51 項 DDL 預期拒絕及 17 份 ARM64 嵌入資產均通過。完整失敗與修正紀錄見證據。

## Manual Verification Required

保留 14B 三語本人矩陣、合格裝置、Keystore、SAF、實際 Gemini 合成故事與逐次同意。13A R6 A 僅適用已核定的③④。

## Documentation Updates

docs/validation/v15-11b-drafting/README.md、合成畫面、驗證結果與 SHA256SUMS。

## ADR Impact

未改 ADR。11B A 限新合成 15004。維持 14B、15B、16B、ADR-0013、R3 和 M2-D／036 的限制。

## Deviations From Plan

編譯和原生重啟測試曾共用路徑導致 17 項找不到程式。改以固定且前後核對雜湊的副本重測，未改門檻。

## Known Limitations

離線工程模式僅驗操作和資料契約。未完成完整三語、真實模型、合格裝置或最終 Windows canonical。未建置中間 APK。

## Remaining Risks

語意判斷與獨立性不能由固定示例證實。實機生命週期、時鐘及傳輸風險待驗。保存假設會保留精確分享副本，匯出外部檔案無法撤回。

## Git State

專用 codex/v15-android-full-experience，產品 e26c28ebc4afe50d5e43b5b5278ae78ab1095391，證據 f19f7c637720edb6802730ea4669261abd9d4684。未改 develop 或 main。

## Engineer Completion Status

工程仍在 implementation。保留 14B，實機、真實服務與最終整體驗證待辦，未宣告接受、合併或發布。
