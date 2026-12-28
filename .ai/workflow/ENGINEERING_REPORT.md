# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 7e2a9cead2cc08d19316d80c15af0737055c73ca
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-28T08:01:39.373Z

## Implementation Summary

依 V15-FULL-14B-TRIAL A 製作及交付 Life OS Core 0.4.3／vc22 的 Founder 限定查核版。先驗單片刻，未開放 Android 跨片刻或正式 14B。

續查 vc22 單片刻問答回饋。本人回報首問成功，回饋紀錄為回覆未通過檢查。HTTP 200 後拒收，無法判定確切原因。已完成原始碼修正和定向測試，未更動手機。

## Existing System Areas Inspected

核對 sequence 80、原始 11B 與 14B 受限提案、本人核定、單一 writer、App 及建置身分、原生授權、前景生命週期、外送與出處、Gradle 與簽章及受限資料夾權限。

## Files Added

新增 NativeTrial.java、TrialPolicy.java、TrialPolicyTest.java、trial_settings.py、trial_apk.py 及 docs/validation/v15-14b-trial 的核定、本人步驟和證據。

## Files Modified

修改 Android Full 版本、隔離 scaffold、CorePlugin、Android IPC、full_mobile、full_reflection、full_compare、full_portability、PrivateTools、activity 與 manifest 檢查。

續修 full_reflection.rs、full_local_tests.rs、activity.mjs 與 phone_thoughts.py。

## Files Deleted

未刪除產品檔案或舊候選。

## Behavior Changed

指定查核建置預設停用，限單一安裝。預先核對簽章、時鐘、資格與上限。原生先保留額度才可外送。首輪及不確定結果需核對，禁止自動重送。設定顯示啟用和停用操作，處理晚於首次 onResume 的外掛註冊。

單筆 feedback 以專屬結構要求傳送，封裝、格式、引文有各別提示。拒收後保留原問答，不重送。

## Data Model Impact

15004 SQL 未變，新增隔離的原生查核授權與用量紀錄，使用獨立 Keystore alias 及 no-backup 加密檔，無正文、不進資料庫或匯出。

## Migration Impact

無遷移、降版或舊機操作。只限無舊 Core 的乾淨 ARM64，禁止原地更新。

## Provenance Impact

保留既有單筆來源、作者、引文、版本、交易和保存決定。匯出標示與應用版本一致。

僅 feedback 新請求使用 core.single.zh-Hant.2，舊紀錄保持 .1。請求及預覽同一份內容，逐字驗證不變。

## Historical Context Impact

沒有增加可送出的歷史來源、未選內容或回送模型舊回答的用途。

## Consent Impact

本人已核定限定發放及準備，未核定任何實際封包。原生啟用和金鑰管理不等於同意外送。本人須確認專案未開計費、條款及免費額度。

## Provider Transmission Impact

只限 gemini-3.1-flash-lite，7 天共最多 48 次，台灣時間 2027-01-03 23:33 截止。未使用真實憑證、未呼叫模型、未新增費用。跨片刻輸入上限尚未證實，仍關閉外送。

## Tests Added

新增安裝碼、簽發者、時鐘、額度、失敗及重啟邊界，另有 320px 設定入口和 APK 靜態核對。

新增格式、引文、提示版號綁定、拒收後重開與錯誤畫面的合成回歸。

## Tests Executed

實際執行型別、Vitest、Vite、原生篩選、JVM、獨立測試簽發、Chromium、鎖定 ARM64 Cargo、Gradle、lintVital、apksigner、aapt、嵌入資產、Drive 權限與摘要前後驗。

續修僅執行 Rust 指定篩選、ARM64 Cargo、TypeScript、前端 Vitest、Vite 與瀏覽器 thoughts。未包裝新 APK 或代為連線。

## Verification Results

前端 31 通過。原生 7 通過、321 未選。JVM 62 負例按預期拒絕。重啟後預建缺 Tauri 產物 exit 1，等待 Cargo 接線後重建全部檢查 exit 0。v2、17 資產及原生庫吻合，53,489,944 bytes，SHA-256 d7dbc90bf4e947fdba861e7917e1a95412f235285ed9728890f08a770a4de7e1。Drive 新檔同摘要，檔案與資料夾皆 owner-only。

續修前原生兩項及畫面三項針對性斷言失敗。修正後原生 12 通過、318 未選，Vitest 31 通過，Chromium 58 個檢查點通過，型別、Vite 和 ARM64 編譯 exit 0。僅工程證據。

## Manual Verification Required

原安裝已綁定。本輪停止外送，先核對服務用量，原請求不得重送。須另經本人核定才能變更既有查核安裝限制。真機更新、修正後新合成問答、服務用量、SAF、S1–S3、三語 14B 尚待查核。

## Documentation Updates

docs/validation/v15-14b-trial/FOUNDER.md 為操作指引，README.md 與 SHA256SUMS 保存本輪結果。決策及適用範圍另存 V15-FULL-14B-TRIAL.md。

續修追查、結果和受限更新提案見 docs/validation/v15-14b-feedback/README.md。

## ADR Impact

未改 ADR、架構或 Book Zero。保留 11B、14B 正式啟用、15B、16B、ADR-0013、R3 和 M2-D／036 限制。

## Deviations From Plan

唯一提前發放例外為正式登記的 V15-FULL-14B-TRIAL A，受限本人查核檔案不代表完成候選。

## Known Limitations

官方公開 tokenizer 檔案遭 HTTP CONNECT 403。本機無法證實跨片刻輸入上限，未使用外部計數。未驗完整來源及 Windows canonical，沒有轉用舊 PASS。

## Remaining Risks

實際帳單與專案資格須本人核對。時鐘及授權依賴正常裝置、原生 Keystore 和本次唯一簽發環境。到期或無法確認即停止。本人仍須驗證實際服務行為。

## Git State

專用分支 codex/v15-android-full-experience，核定 547a1ceea7935569c92379e8d33b6c01fa5dd323，產品 b52ff738748c4cc86eafa4bbdd408c9eac9549f9，證據 63f4f331e542076ca294f935b8c8728d3cfdb4e6，均已固定並推送。

問答回饋修正 145f2362e1f2bcb60b43562d770acf94b4d0e278，工程證據 7e2a9cead2cc08d19316d80c15af0737055c73ca。

## Engineer Completion Status

持續中。vc22 已簽發，回饋拒收。更新必須先核定同裝置限定例外。保留 14B 正式啟用門檻。
