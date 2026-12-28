# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: c2cf6255b1495c4c360e244108ef5c539dc570fa
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-28T15:50:00.917Z

## Implementation Summary

依 V15-FULL-14B-TRIAL A 製作及交付 Life OS Core 0.4.3／vc22 的 Founder 限定查核版。先驗單片刻，未開放 Android 跨片刻或正式 14B。

續查 vc22 單片刻問答回饋。本人回報首問成功，回饋紀錄為回覆未通過檢查。HTTP 200 後拒收，無法判定確切原因。已完成原始碼修正和定向測試，未更動手機。

U1 A 已由本人核定，正式決策與回復 implementation 在 89、90。交付 vc23 只供已綁定的 vc22 查核裝置更新，先前未核准更新的描述為舊階段紀錄。

## Existing System Areas Inspected

核對 sequence 80、原始 11B 與 14B 受限提案、本人核定、單一 writer、App 及建置身分、原生授權、前景生命週期、外送與出處、Gradle 與簽章及受限資料夾權限。

## Files Added

新增 NativeTrial.java、TrialPolicy.java、TrialPolicyTest.java、trial_settings.py、trial_apk.py 及 docs/validation/v15-14b-trial 的核定、本人步驟和證據。

U1 新增 TrialUpdate.java、TrialUpdateTest.java、trial_update.py 與 docs/validation/v15-14b-u1。

## Files Modified

修改 Android Full 版本、隔離 scaffold、CorePlugin、Android IPC、full_mobile、full_reflection、full_compare、full_portability、PrivateTools、activity 與 manifest 檢查。

續修 full_reflection.rs、full_local_tests.rs、activity.mjs 與 phone_thoughts.py。

U1 限 Android Full 更新檢查、原生啟動、查核設定、版本及相關驗證。變更檔案摘要見 docs/validation/v15-14b-u1/PRODUCT.sha256。

## Files Deleted

未刪除產品檔案或舊候選。

## Behavior Changed

指定查核建置預設停用，限單一安裝。預先核對簽章、時鐘、資格與上限。原生先保留額度才可外送。首輪及不確定結果需核對，禁止自動重送。設定顯示啟用和停用操作，處理晚於首次 onResume 的外掛註冊。

單筆 feedback 以專屬結構要求傳送，封裝、格式、引文有各別提示。拒收後保留原問答，不重送。

vc23 拒絕建立新合成庫或新啟用。沿用既有授權與安裝，待核對時只查看不解鎖。

## Data Model Impact

15004 SQL 未變，新增隔離的原生查核授權與用量紀錄，使用獨立 Keystore alias 及 no-backup 加密檔，無正文、不進資料庫或匯出。

## Migration Impact

無遷移、降版或舊機操作。只限無舊 Core 的乾淨 ARM64，禁止原地更新。

U1 A 例外只限本人在已綁定的 vc22 上安裝同簽章 vc23，無 DDL、遷移、清庫、降版或新安裝。

## Provenance Impact

保留既有單筆來源、作者、引文、版本、交易和保存決定。匯出標示與應用版本一致。

僅 feedback 新請求使用 core.single.zh-Hant.2，舊紀錄保持 .1。請求及預覽同一份內容，逐字驗證不變。

## Historical Context Impact

沒有增加可送出的歷史來源、未選內容或回送模型舊回答的用途。

## Consent Impact

本人已核定限定發放及準備，未核定任何實際封包。原生啟用和金鑰管理不等於同意外送。本人須確認專案未開計費、條款及免費額度。

原裝置內逐次同意，保留原 48 次總上限、待核對、既有試驗截止。舊拒收不得重送。

## Provider Transmission Impact

只限 gemini-3.1-flash-lite，7 天共最多 48 次，台灣時間 2027-01-03 23:33 截止。未使用真實憑證、未呼叫模型、未新增費用。跨片刻輸入上限尚未證實，仍關閉外送。

## Tests Added

新增安裝碼、簽發者、時鐘、額度、失敗及重啟邊界，另有 320px 設定入口和 APK 靜態核對。

新增格式、引文、提示版號綁定、拒收後重開與錯誤畫面的合成回歸。

U1 新增更新資格、密封狀態延續、空白目錄拒絕、跨版重新開啟、APK 新舊比對。

## Tests Executed

實際執行型別、Vitest、Vite、原生篩選、JVM、獨立測試簽發、Chromium、鎖定 ARM64 Cargo、Gradle、lintVital、apksigner、aapt、嵌入資產、Drive 權限與摘要前後驗。

續修僅執行 Rust 指定篩選、ARM64 Cargo、TypeScript、前端 Vitest、Vite 與瀏覽器 thoughts。未包裝新 APK 或代為連線。

U1 執行原生指定篩選及跨版測試、JVM、TypeScript、Vitest、Vite、設定與 Chromium、ARM64、Gradle、APK 與 Drive 前後驗。

## Verification Results

前端 31 通過。原生 7 通過、321 未選。JVM 62 負例按預期拒絕。重啟後預建缺 Tauri 產物 exit 1，等待 Cargo 接線後重建全部檢查 exit 0。v2、17 資產及原生庫吻合，53,489,944 bytes，SHA-256 d7dbc90bf4e947fdba861e7917e1a95412f235285ed9728890f08a770a4de7e1。Drive 新檔同摘要，檔案與資料夾皆 owner-only。

續修前原生兩項及畫面三項針對性斷言失敗。修正後原生 12 通過、318 未選，Vitest 31 通過，Chromium 58 個檢查點通過，型別、Vite 和 ARM64 編譯 exit 0。僅工程證據。

U1 工程結果與限制見 docs/validation/v15-14b-u1/README.md。原生 21 項及另選跨版 1 項通過。JVM 62 加 64 項預期拒絕。Vitest 31。並行時瀏覽器逾時一次，單獨重驗 58 個檢查點通過。雲端重啟後重新編譯並核對交付檔。

## Manual Verification Required

由本人在原裝置先核對服務用量，再確認系統顯示更新，安裝後查核問答、傳送紀錄、金鑰與計數，再另用新合成例。實機行為、服務真實結果、S1–S3、三語 14B 仍待驗。

## Documentation Updates

docs/validation/v15-14b-trial/FOUNDER.md 為操作指引，README.md 與 SHA256SUMS 保存本輪結果。決策及適用範圍另存 V15-FULL-14B-TRIAL.md。

續修追查、結果和受限更新提案見 docs/validation/v15-14b-feedback/README.md。

U1 核定、操作與結果保存於 docs/validation/v15-14b-u1。

## ADR Impact

未改 ADR、架構或 Book Zero。保留 11B、14B 正式啟用、15B、16B、ADR-0013、R3 和 M2-D／036 限制。

## Deviations From Plan

唯一提前發放例外為正式登記的 V15-FULL-14B-TRIAL A，受限本人查核檔案不代表完成候選。

原核定後唯一追加更新例外為 V15-FULL-14B-TRIAL-U1 A。

## Known Limitations

官方公開 tokenizer 檔案遭 HTTP CONNECT 403。本機無法證實跨片刻輸入上限，未使用外部計數。未驗完整來源及 Windows canonical，沒有轉用舊 PASS。

## Remaining Risks

實際帳單與專案資格須本人核對。時鐘及授權依賴正常裝置、原生 Keystore 和本次唯一簽發環境。到期或無法確認即停止。本人仍須驗證實際服務行為。

## Git State

專用分支 codex/v15-android-full-experience，核定 547a1ceea7935569c92379e8d33b6c01fa5dd323，產品 b52ff738748c4cc86eafa4bbdd408c9eac9549f9，證據 63f4f331e542076ca294f935b8c8728d3cfdb4e6，均已固定並推送。

問答回饋修正 145f2362e1f2bcb60b43562d770acf94b4d0e278，工程證據 7e2a9cead2cc08d19316d80c15af0737055c73ca。

U1 產品 5a86f28cb02febdaa3e7b7d545f8799b81ab4c01，證據 c2cf6255b1495c4c360e244108ef5c539dc570fa。

## Engineer Completion Status

implementation 持續中。U1 已交付待本人查核。正式 14B、跨片刻外送與最終驗收未開放。
