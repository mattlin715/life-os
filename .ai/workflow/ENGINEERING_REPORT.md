# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 8648422a70a5f57c18e7242c5ce2d0e8a7b333d0
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-27T09:53:03.471400+00:00

## Implementation Summary

依 V15-FULL-11B A 在全新合成 15004 修正返回後顯示遲到起草結果及時限不一致。Android 跨經驗生成關閉，14B 保留。

## Existing System Areas Inspected

核對架構 11、11B A 的時限、15B、16B、原生預覽與傳送、草稿選用與保存、介面返回事件、原生收據和匯出。

## Files Added

新增 tests/android-full/isolated_selection.py 及 docs/validation/v15-11b-expiry 的測試證據。

## Files Modified

修改 full_compare.rs、full_compare_store.rs、full_draft.rs、full_exchange.rs、conversation.jsx、phone_draft.py。

## Files Deleted

無。

## Behavior Changed

起草預覽、回覆或套用等待中按返回，撤銷當次操作，保留本人文字。UTC 與單調時間都須有效，按 120 秒和自原準備起 24 小時核對。失效票證不能清除新會話。

## Data Model Impact

沿用 15004 DDL 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2，不改收據、封包格式、資料表和正式 ABI。

## Migration Impact

僅全新合成 15004，未操作舊裝置、舊庫或真實資料，無遷移。

## Provenance Impact

五種用途各檢查精確輸入、版本、代號和順序，另核對兩個跨日期用途的回答與片刻關係。

## Historical Context Impact

同庫的未選取合成健康紀錄、更正前後未選內容、失效看法及明確拒絕的生成結果未進入新請求。已接受的失效文字只留在本機。

## Consent Impact

返回不能當拒絕或新同意。新預覽不帶舊授權，沒有自動重送。已進入保存的交易仍走原查回邊界。

## Provider Transmission Impact

只檢查原生產生的合成請求和離線回覆。無真實傳輸、私人資料、金鑰、裝置或費用。

## Tests Added

新增雙時限及失效保護測試。手機分三次延遲交付原生結果再返回。另跑五個用途共 16 個輸入位置的隔離測試。

## Tests Executed

TypeScript、Vitest、Vite、SQL、Linux 原生完整套件、九組 Chromium 測試、獨立隔離測試、ARM64 函式庫和嵌入比對，提交前後核對來源。

## Verification Results

前端 69 檔 651 項通過，原生 320 通過、6 個工具入口略過，含比較測試 28 項。手機 9 組、SQL 51 個拒絕、隔離測試及 17 項嵌入比對通過。ARM64 122 個警告。最終各 exit 0。

## Manual Verification Required

保留 14B 本人三語矩陣。真機返回手勢、休眠、程序終止、金鑰、文件選擇、合格服務 S1–S3 與逐次同意仍待查核。

## Documentation Updates

docs/validation/v15-11b-expiry/README.md、基準失敗、修正後實測及固定雜湊。

## ADR Impact

依 11B A 既有規則實作，未改 Book Zero、架構或 ADR。保留 14B、15B、16B、ADR-0013、R3 及 M2-D／036 限制。

## Deviations From Plan

基準原生 exit 101，手機 exit 1。用合成時間起點與延遲交付重現，沒有調整主機時間、變更依賴或降低門檻。

## Known Limitations

只驗離線合成資料，未跑最終 Windows canonical、真機、簽章或 APK。

## Remaining Risks

仍待驗真機生命週期、時鐘變動、輸入 token 上界、實際模型品質與三語本人理解。模擬返回無法取代 Android 實機查核。

## Git State

專用 codex/v15-android-full-experience，產品 b2279254e30634600e71757207c6b47e8d914d34，證據 8648422a70a5f57c18e7242c5ce2d0e8a7b333d0。未合併或發行。

## Engineer Completion Status

工程仍在 implementation。未宣告本人接受、理論審閱通過、完成、封存或啟用。
