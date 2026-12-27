# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 0fa0dda09d3f12385a4fea70be9ecfdba035de72
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-27T15:28:36.460211+00:00

## Implementation Summary

依 V15-FULL-11B A 準備 Android 實測，修正 Gemini 單筆及多來源回覆解析與 Full 建包除錯設定。受限發放提案待核。Android 跨片刻仍關閉，正式 14B 保留。

## Existing System Areas Inspected

核對 sequence 79、核定契約及前輪證據、原生封包與傳送、Gemini 公開 API 規格、設定及憑證、Android scaffold、合併 manifest、簽章及嵌入資產。

## Files Added

新增 src-tauri/src/full_gemini.rs 與 docs/validation/v15-11b-trial 下的盤點、受限方案、查核單及驗證證據。

## Files Modified

修改 a_f1_host.rs、full_exchange.rs、full_reflection.rs、tauri.android-full.conf.json、prepare-android-a-gradle.py、tests/android-full/manifest.py。

## Files Deleted

未刪除檔案。

## Behavior Changed

允許正式模型附帶可識別的簽章資料並丟棄。只取一個有效最終文字段，拒絕未核定模型階段、阻擋、安全風險或不合法的回覆結構。關閉 Core Android 的 App、JNI 與主 WebView 除錯設定。

## Data Model Impact

合成 15004 DDL 仍為 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2。未更改表、保存或清理語意。

## Migration Impact

無遷移或降版，未讀寫舊庫、舊手機或私人資料。

## Provenance Impact

只將正文交給原有出處與引文審核，不留存簽章及模型狀態。原生對照與採用邊界不變。

## Historical Context Impact

不增加歷史來源、未選內容或跨次回送。保留原始版本與作者限制。

## Consent Impact

核定範圍不變。原生安全接入與本人逐次同意仍為必要條件。提案未授權發放或任何外送。

## Provider Transmission Impact

固定 Gemini Developer API 及 gemini-3.1-flash-lite。零真實模型請求、零外部計數、零模型費用。本輪只查服務公開文件及必要建置依賴。

## Tests Added

新增兩條 metadata 正負回歸、Android 除錯狀態拒絕與 14B 空白查核單操作檢查。

## Tests Executed

執行鎖定原生篩選、Vite 重建比對、ARM64 Cargo、Android Gradle、lintVitalDebug、apksigner、aapt、原生庫與嵌入資產比對及離線查核表測試。

## Verification Results

解析回歸原先 2 敗 exit 101，修正後 2 過，已含於 59 過、269 未選的原生篩選，exit 0。舊除錯版檢查及缺快取建包各 exit 1。補齊依賴後 ARM64 與 APK 檢查 exit 0，17 項資產吻合。內部 vc21 SHA-256 為 94e890f9b17e6cb9a0c24bad1d0129832fae76073a856d92cf4677a4cd6dfef2。

## Manual Verification Required

本人受限試驗須先核可並實作控制，確認合格免費額度與乾淨裝置。單筆連線、兩事差異、所有用途、S1–S3、實機生命週期、Keystore、SAF 和三語 18 格均待查核。

## Documentation Updates

docs/validation/v15-11b-trial/README.md 盤點剩餘工作與完成標準。TRIAL.md 是提案，14B.html、14B.csv 及 stories.csv 不包含本人查核結果。

## ADR Impact

未修改 ADR、Book Zero 或架構。保留 14B、15B、16B 及 ADR-0013、R3、M2-D／036 原限制。

## Deviations From Plan

僅做內部建包和實測提案。未交付部分 APK。未用工程測試代替本人矩陣或舊 Windows 結果代替本次驗證。

## Known Limitations

對應公開 tokenizer 檔案遭代理 403，SDK 本機計數屬實驗性，未證實精確輸入上界。不以 bytes 或回覆用量代替。最終同源全套及 Windows canonical 未執行。

## Remaining Risks

未驗實際 Gemini 服務的相容性、拒絕率、反例與未知處理、實機安全或理解落差。未經正式例外和控制不得發放受限版。

## Git State

專用 codex/v15-android-full-experience，產品 fa9a5937309179ce88368934c9ff4731d675b454，固定證據 0fa0dda09d3f12385a4fea70be9ecfdba035de72。兩者均已推送並核對遠端。

## Engineer Completion Status

持續 implementation，未宣告實測驗收、正式啟用、完成、合併或發布。受限方案優先本人單片刻及合格兩事差異，未證實輸入上界前保持跨片刻拒絕。
