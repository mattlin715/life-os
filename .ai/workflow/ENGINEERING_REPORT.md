# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 7c67a0b7a9626dc7b6825b27b0f096b0234f99ee
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-26T08:13:53.147659+00:00

## Implementation Summary

依 V15-FULL-11B A 實作限定新合成 15004 的單次傳送、拒絕無效回覆和結果查閱。Android 跨經驗能力仍關閉，保留 14B。

## Existing System Areas Inspected

核對既有工程計畫、11B 核定、架構 11、單片刻傳輸、跨經驗同意與失效、原生工作階段、稽核和手機提示。

## Files Added

新增 full_exchange.rs、phone_transport.py、docs/validation/v15-11b-transport。原有階段的變更紀錄保留在 v15-15004 和 v15-11b-drafting。

## Files Modified

修改 full_compare.rs、full_compare_tests.rs、full_reflection.rs、android_v15_a.rs、a_f1_api_tests.rs、activity.mjs、review_station.py 和 phone_comparison.py。

## Files Deleted

無。

## Behavior Changed

核對原始揭露內容並只取用一次，授權過時或資料改變拒絕。失去前景後仍可撤銷同一選取。額度、拒絕存取、服務、結果未知及無效回覆各有提示。單片刻新 AI 參考保留預設勾選。

## Data Model Impact

維持核定 15004 DDL 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2，原有八表、七命令、交易及收據不變。

## Migration Impact

只用全新合成 15004，禁止混用 15001 至 15003。無遷移、真實資料或舊裝置操作。

## Provenance Impact

已知服務失敗與斷線未知分開記錄，無效回覆和本人拒絕分開記錄。未接受的回覆與封包不寫入封存。

## Historical Context Impact

未修改歷史內容，沒有將已撤銷的看法或其他用途的資料加入傳送。重新開啟可查看最小稽核資訊。

## Consent Impact

每次新預覽另取同意，舊的單片刻同意、缺少確認、已撤銷授權或過期狀態不能傳送。結果未知不重送。

## Provider Transmission Impact

共用固定目的地 HTTP 呼叫，保留單片刻原本解析。跨經驗回覆驗證模型、單一候選、角色、限制與停止狀態。僅非 Android 測試程式可產生離線示例，本次無金鑰、實際服務、外送或費用。

## Tests Added

6 項原生傳送專測，另測七次各自確認後的結果、重開查閱三語紀錄、跨用途令牌和未授權命令欄位。

## Tests Executed

TypeScript、Vitest、Vite、隔離原生套件、SQLite、Chromium、ARM64 函式庫與資產核對及來源前後驗。

## Verification Results

前端 68 檔 634 項、原生 311 項通過與 6 個工具入口略過，內含 19 項 comparison 專測。7 組 Chromium，SQL 51 個預期拒絕，ARM64 17 項內嵌資產相符。最終各命令 exit 0，編譯有 122 個警告。

## Manual Verification Required

保留 14B 三語本人矩陣、合格裝置、Keystore、SAF、實際服務合成故事與逐次同意。本次沒有使用工程回歸取代本人查核。

## Documentation Updates

docs/validation/v15-11b-transport/README.md、測試摘要、前後驗與 SHA256SUMS。

## ADR Impact

未改 ADR。11B A 限新合成 15004。維持 14B、15B、16B、ADR-0013、R3 和 M2-D／036 的限制。

## Deviations From Plan

先以合成測試重現兩項原生問題和舊提示錯誤。期間修正 Rust 借用衝突及測站參數衝突。未降低既有測試要求。

## Known Limitations

離線測試不證明實際網路、模型品質、tokenizer 上界、真機生命週期或三語全文。Windows canonical 依計畫保留在完整來源的 validation。

## Remaining Risks

服務版本、用量回報與實際輸出可能不符，需要實機、敏感推論、反例品質及完整三語查核。Android 跨經驗功能保持關閉。

## Git State

專用 codex/v15-android-full-experience，產品 be6114907555cca8c050f09434038ad89bf06fbd，證據 7c67a0b7a9626dc7b6825b27b0f096b0234f99ee。未合併或發行。

## Engineer Completion Status

仍在 implementation，保留 14B，未宣告本人接受或理論審閱通過，未完成或封存。
