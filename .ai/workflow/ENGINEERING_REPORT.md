# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: c5f5c9f38dde127da230ddc01b614cbb9237ac4e
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-27T04:54:09.292555+00:00

## Implementation Summary

依 V15-FULL-11B A 在全新合成 15004 補上逐筆提前清除傳送稽核。Android 跨經驗生成關閉，14B 保留。

## Existing System Areas Inspected

核對已核定到期交易、15B、16B、版本頁、原生比較命令、Tx P 與 Tx E、操作收據和完整匯出。

## Files Added

新增 docs/validation/v15-11b-retention 及逐檔雜湊。

## Files Modified

修改 full_compare.rs、full_compare_store.rs、full_compare_tests.rs、PrivateTools.tsx、Lineage.tsx 和 phone_transport.py。

## Files Deleted

無。

## Behavior Changed

本人先選一筆，另按確認。取消、切換紀錄或語言、收合、頁面不可見時撤銷確認。完成後重新讀取快照。

## Data Model Impact

沿用既有 p4_cleanup 與 core_ack，15004 DDL 仍為 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2。無新增欄位。

## Migration Impact

僅新建隔離合成 15004，無舊庫、舊裝置或正式資料遷移。

## Provenance Impact

只允許已結束且無活依賴的單筆非內容紀錄。結果未知、候選、接受與採用不適用。原生重驗身分、結果、期限與依賴。

## Historical Context Impact

片刻、理解、已接受的看法、出處及操作收據保留。先前匯出不受影響，舊匯出核對失效。

## Consent Impact

提出清除不構成確認，切換目標不沿用。保留正常清理、未知查回與既有同意邊界。

## Provider Transmission Impact

清除不會傳送或重試模型要求。無真實服務、私人資料、金鑰、費用或裝置。

## Tests Added

新增兩個原生測試及既有斷線測試斷言，擴充三語手機與 IPC 測試。檢查 8 筆只清除本人指定的 1 筆，含偽造、並行、回滾與遺失回覆。

## Tests Executed

重建隔離 Linux 主程式，核對來源和雜湊。執行 TypeScript、Vitest、Vite、原生、SQL、Chromium、ARM64 及嵌入比對。提交後重建前端。

## Verification Results

前端 69 檔 651 項通過，原生 319 項通過、6 個工具入口略過。9 組 Chromium、SQL 51 個拒絕及 ARM64 17 個資產比對通過，122 個編譯警告。最終各 exit 0。

## Manual Verification Required

保留 14B 本人三語矩陣。真機、Keystore、SAF、合格服務 S1–S3 與逐次同意仍待查核。

## Documentation Updates

docs/validation/v15-11b-retention/README.md、基準失敗、實測與固定雜湊。

## ADR Impact

實施既有 11B A，不修改 Book Zero、架構或 ADR。保留 14B、15B、16B、ADR-0013、R3 及 M2-D／036 限制。

## Deviations From Plan

環境重啟後重新建置及重跑。舊版隔離副本 pnpm 自動安裝中止後，核對鎖檔並使用既有 Vite。基準原生 exit 101，手機 exit 1，未降低門檻。

## Known Limitations

本輪為離線合成測試，未跑最終 Windows canonical、真機或簽章 APK。

## Remaining Risks

仍待驗實機生命週期與儲存壓力、模型輸入 token 保守上界、實際輸出品質與本人理解。清除不保證媒體物理抹除。

## Git State

專用 codex/v15-android-full-experience，產品 eb212ae8ced94f2accfcc462c0e24bbdebd5cc75，證據 c5f5c9f38dde127da230ddc01b614cbb9237ac4e。未合併或發行。

## Engineer Completion Status

工程仍在 implementation。未宣告本人接受、理論審閱通過、完成、封存或啟用。
