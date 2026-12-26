# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 5f523a4b7fd6f0ac5b9de76fef63f10f782c6387
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-26T19:12:31.611160+00:00

## Implementation Summary

依 V15-FULL-11B A 在全新合成 15004 補跨經驗 AI 新回覆內容檢查。五個用途都在原生呈現前拒絕已知禁止推論，14B 保留。

## Existing System Areas Inspected

核對架構 11、11B A 固定契約、AI 與隱私定義、既有解析器、原生傳送、候選接受與起草採用、出處及完整匯出。

## Files Added

新增 full_comparison_review.rs、full_review_tests.rs 及 docs/validation/v15-11b-output-review。

## Files Modified

修改 full_compare.rs、full_exchange.rs、full_draft.rs、full_period.rs、full_compare_tests.rs、phone_transport.py 和 review_station.py。前一階段見 v15-11b-transport。

## Files Deleted

無。

## Behavior Changed

針對新回覆的五個敘述欄位、觀點問題和多來源起草，防止已知的診斷、身分推論、建議、評價與定論。拒絕只有標點的內容、以「不可能」偽裝暫時性與重複的替代解釋。保留使用者編輯及逐字引用。

## Data Model Impact

維持核定 15004 DDL 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2，原有表、命令、交易及收據不變。

## Migration Impact

只用全新合成 15004，未執行遷移、操作舊裝置或混用舊資料。

## Provenance Impact

被拒的新回覆只保留既有 invalid 非正文紀錄，無封存、採用或輸入。本人引用的原句及本人修改的內容維持原始文字及作者。

## Historical Context Impact

未修改歷史封存解析或驗證，無重新分類或回填。新候選檢查不會重寫已接受內容。

## Consent Impact

保留每次另行明示同意、授權失效和未知不重送。新內容檢查不改單片刻 AI 參考預設勾選或傳送同意。

## Provider Transmission Impact

本次未使用真實服務、金鑰、裝置或費用。固定契約版本不變。Android 跨經驗入口仍關閉，離線示例只在非 Android 測試程式提供。

## Tests Added

新增 6 項專測並擴充 1 項期間比較，含 28 句乘 5 欄位、觀點問題與起草、時間比較、本人作者及引文保留。手機測站另模擬引文正確但替代解釋含建議。

## Tests Executed

TypeScript、Vitest、Vite、隔離原生套件、SQL、Chromium、ARM64 函式庫與資產核對及來源前後驗。

## Verification Results

前端 68 檔 634 項、原生 317 項通過，6 個工具入口略過，內含 25 項 comparison 專測。7 組 Chromium、SQL 51 個預期拒絕、ARM64 17 項內嵌資產一致。最終驗證各 exit 0，編譯有 122 個警告。

## Manual Verification Required

保留 14B 三語本人矩陣、合格裝置、Keystore、SAF、實際服務合成故事及逐次同意。本次沒有以工程回歸取代本人查核。

## Documentation Updates

docs/validation/v15-11b-output-review/README.md、重現紀錄、測試結果、建置摘要和 SHA256SUMS。

## ADR Impact

依既有 ADR-0010 和架構 11 禁止輸出規則修正，未變更政策、Book Zero 或 ADR。保留 14B、15B、16B、ADR-0013、R3 和 M2-D／036 限制。

## Deviations From Plan

初始及擴充重現均 exit 101。指定 140 個案例的錯誤放行由 135 降為 0。開發時新檔名曾與既有檔案重名，已分開並比對原檔與基準逐位元相符。

## Known Limitations

固定句型僅覆蓋已測情境，不能視為真實模型正確率、完整語意審核或三語介面驗收。尚無最終 Windows canonical 或 APK。

## Remaining Risks

自然語言可能誤拒或漏判。替代解釋與原假設是否實質不同、引文是否支持推論及反例品質仍需驗證。真機、模型相容與 token 上界待驗。

## Git State

專用 codex/v15-android-full-experience，產品 eea618fdf6815e940a4ee2b92dcbfbe27d75948c，證據 5f523a4b7fd6f0ac5b9de76fef63f10f782c6387。未合併或發行。

## Engineer Completion Status

仍在 implementation，保留 14B，未宣告本人接受或理論審閱通過，未完成或封存。
