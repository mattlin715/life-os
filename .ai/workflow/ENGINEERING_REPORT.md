# Engineering Report

Status: in_progress

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 097d4c8f55d589236f887a19db67f23abfe6da39
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2027-01-02T14:46:06.000Z

## Implementation Summary

依 V15-FULL-14B-TRIAL A 製作及交付 Life OS Core 0.4.3／vc22 的 Founder 限定查核版。先驗單片刻，未開放 Android 跨片刻或正式 14B。

續查 vc22 單片刻問答回饋。本人回報首問成功，回饋紀錄為回覆未通過檢查。HTTP 200 後拒收，無法判定確切原因。已完成原始碼修正和定向測試，未更動手機。

U1 A 已由本人核定，正式決策與回復 implementation 在 89、90。交付 vc23 只供已綁定的 vc22 查核裝置更新，先前未核准更新的描述為舊階段紀錄。

U2 工程查核處理本人提出的三個操作問題。僅實作來源與驗證，尚未核定第二次更新。

本人核定 V15-FULL-14B-TRIAL-U2 A，95 登記、96 回到 implementation。vc24 限原 vc23 查核安裝，先前的待核定敘述為歷史紀錄。

本人核定 V15-FULL-14B-TRIAL-U3 A，100 登記、101 返回 implementation。已完成明選來源與最多兩次釐清的隔離實作。原裝置維持 vc24，0.4.6／vc25 僅為預留版號。

2026-12-30 本人正式核定 AI 使用自主權與容量修訂。歷次分詞器與未發放記錄只適用當時快照。最新受限 vc25 查核版以本次工程證據為準。

本人核定 V15-FULL-14B-TRIAL-U4 A，原文與範圍見 docs/validation/v15-14b-u4/FOUNDER_DECISION.md。限定 vc25 到 vc26 一次受限更新。修正多來源 Gemini 回覆契約與失敗提示。

依本人核定 V15-FULL-14B-TRIAL-U5 A，僅追加一次 vc26 到 vc27 原地查核更新。授權原文見 docs/validation/v15-14b-u5/FOUNDER_DECISION.md。多輪對話的補充由 Life OS 取自當輪已確認內容。

本人完成原裝置 0.4.8／vc27 實機查核（原地更新與 U5 第二輪修正 OK）後，核定 5 項體驗改進規格（含方案 5-A 與純口語外部討論文字），授權於 Antigravity 接續實作與離線工程驗證。決策原文與邊界見 docs/validation/v15-14b-ux-relief/FOUNDER_DECISION.md。未變更版號、簽章、試驗期限或額度。

依本人核定脫離舊 Codex 簽署環境，新增完全隔離之獨立合成測試目標 Life OS Lab（com.lifeos.review.v15.lab，首版 0.5.0／vc1），採用專屬 Private 簽署 Repo（mattlin715/life-os-lab-signer）與 GitHub Actions Encrypted Secrets 進行長期非 production 簽署；原 Life OS Core（0.4.8／vc27）與舊 0.3.15／vc16 維持完全不動。決策原文與邊界見 docs/validation/v15-14b-lab/FOUNDER_DECISION.md。

## Existing System Areas Inspected

核對 sequence 80、原始 11B 與 14B 受限提案、本人核定、單一 writer、App 及建置身分、原生授權、前景生命週期、外送與出處、Gradle 與簽章及受限資料夾權限。

已核對 U3 A、11B、原封存摘要、傳送門檻、vc24 安裝、交易與 15004 固定身分。

vc25 同意、對話請求、原生驗證、傳送紀錄、前景補充、狀態查核、安裝和額度。

vc26 對話請求、傳送與收回票據、引用、補充顯示、失敗復原、舊版紀錄及查核授權。

vc27 實機回饋後之多輪上限、多來源手動起草、前景參考渲染、Android 敏感剪貼簿與 64 筆 a_operation_receipts 收據結案路徑。

Life OS Lab 隔離需求涉及之 Cargo feature、a_f1_host 資料庫身分、full_mobile／full_compare／full_portability、prepare-android-a-gradle.py、PrivateTools／panels／activity UI 及 Private Repo 簽署工作流程邊界。

## Files Added

新增 NativeTrial.java、TrialPolicy.java、TrialPolicyTest.java、trial_settings.py、trial_apk.py 及 docs/validation/v15-14b-trial 的核定、本人步驟和證據。

U1 新增 TrialUpdate.java、TrialUpdateTest.java、trial_update.py 與 docs/validation/v15-14b-u1。

U2 新增 aiProgress.mjs 與 docs/validation/v15-14b-u2-proposal。

U2 發放新增 tests/android-full/trial_u2.py 與 docs/validation/v15-14b-u2。

新增 full_dialogue.rs、dialogue.jsx、phone_dialogue.py、trial_u3.py 及 docs/validation/v15-14b-u3。

新增 docs/validation/v15-14b-u3-capacity 內的本人決策摘錄、後繼 DDL 合成驗證及證據。

U4 決策、傳輸格式與升版測試、錯誤提示測試和驗證證據見 docs/validation/v15-14b-u4。

U5 核定、驗證證據與操作說明見 docs/validation/v15-14b-u5。新增 tests/android-full/u5_schema.py、trial_u5.py。

UX Relief 新增 src/android-v15-full/v15/externalChat.ts、externalChat.test.ts、src/android-v15-a/Results.test.tsx 及 docs/validation/v15-14b-ux-relief。

Life OS Lab 新增 src-tauri/schema/schema_lab_15004.sql、capabilities/v15-lab.json、tauri.android-lab.conf.json、android-lab/{LabPolicy.java,NativeLab.java}、tests/android-full/{LabPolicyTest.java,manifest_lab.py,lab_apk.py} 及 docs/validation/v15-14b-lab/{FOUNDER_DECISION.md,PRODUCT.sha256,README.md,verification.txt}。

## Files Modified

修改 Android Full 版本、隔離 scaffold、CorePlugin、Android IPC、full_mobile、full_reflection、full_compare、full_portability、PrivateTools、activity 與 manifest 檢查。

續修 full_reflection.rs、full_local_tests.rs、activity.mjs 與 phone_thoughts.py。

U1 限 Android Full 更新檢查、原生啟動、查核設定、版本及相關驗證。變更檔案摘要見 docs/validation/v15-14b-u1/PRODUCT.sha256。

U2 修改 full_reflection.rs、full_local_tests.rs、activity.mjs、compare.jsx、conversation.jsx、native.css、panels.jsx、phone.mjs、phone_thoughts.py。

vc24 的身分檢查、設定、匯出版本、原生跨版測試與 APK 驗證。相對 vc23 的完整產品檔案摘要見 docs/validation/v15-14b-u2/PRODUCT.sha256。

相對於 388e8f20b221a5f14e3a770fd52a5470572918c9 的工程檔案與摘要見 docs/validation/v15-14b-u3/PRODUCT.sha256。

本次相對 ed70fc61318c5027237e52400e04b11adb29c805 的清單及摘要見 docs/validation/v15-14b-u3-capacity/PRODUCT.sha256。

原生對話、傳送、稽核、顯示與版本設定等檔案詳見 docs/validation/v15-14b-u4/PRODUCT.sha256。

對話、核對畫面、錯誤提示、查核更新及測試的檔案和雜湊見 docs/validation/v15-14b-u5/PRODUCT.sha256。

UX Relief 修改 Rust 對話／比較／草稿／反思／IPC／外掛、v15 前端介面、Results 收據與測試，完整 28 檔與雜湊見 docs/validation/v15-14b-ux-relief/PRODUCT.sha256。

Life OS Lab 修改 Cargo.toml、a_f1_host.rs、full_mobile.rs、full_compare.rs、full_portability.rs、full_local_tests.rs、scripts/prepare-android-a-gradle.py、PrivateTools.tsx、activity.mjs 與 panels.jsx，完整 19 檔清單與雜湊見 docs/validation/v15-14b-lab/PRODUCT.sha256。

## Files Deleted

未刪除產品檔案或舊候選。

## Behavior Changed

指定查核建置預設停用，限單一安裝。預先核對簽章、時鐘、資格與上限。原生先保留額度才可外送。首輪及不確定結果需核對，禁止自動重送。設定顯示啟用和停用操作，處理晚於首次 onResume 的外掛註冊。

單筆 feedback 以專屬結構要求傳送，封裝、格式、引文有各別提示。拒收後保留原問答，不重送。

vc23 拒絕建立新合成庫或新啟用。沿用既有授權與安裝，待核對時只查看不解鎖。

核對與等候分段計秒，保留一次操作限制。可直接回到有效回覆，寫理解時可對照片刻、問答及本次有效觀察。移除五項固定代填。

0.4.5／vc24 更新仍拒絕空白安裝與新授權。本人可在同次提問取得可選方向、分辨等待與核對，並在撰寫理解時原地參考。

原頁顯示查核原因及適用的原生操作。試驗中的兩事件差異和觀點並讀可逐輪核對、拒絕、停止或進入本人編輯器。測試入口僅開放給隔離 host。

跨片刻、理解與混合明選依核對過的原文顯示數量與用量提醒，可返回調整。容量或服務拒絕保留選取，本人補充僅留前景。不重送。清除同一傳送紀錄時序列化兩次操作。

分析與資訊不足分開，當輪對應引文數量固定為選取與補充的實際數量。區分輸出不完整、服務限制、格式、來源、補充與語意。HTTP 400 不推測輸入長度。

取消 Gemini 複述補充的要求。本人可核對原文及明選上次補充。回覆可用半形或全形問號、不同的暫時語氣。核對來源後恢復本人順序。

UX Relief 改採每滿 3 輪軟性停頓並支援「把我的補充記成新片刻」；新增純口語單向「整理成討論文字」（預設勾選「附上『陪我釐清、不下定論』的討論提醒」、敏感剪貼簿、生產 UI 零「鏡子／鏡像」）；寫理解頁維持空白並新增標題／內文提示、零 AI 帶入本人起筆、多來源手動起草與「這次先不留下理解」；前景參考區改為作者與輪次對照時間軸；驗證提交後自動結案收據並於 Results 提供 p4_* 中文名稱與批次清除已完成收據，同時完整保留 F1 未確認安全鎖。

Life OS Lab（com.lifeos.review.v15.lab，0.5.0／vc1）支援以 fresh_entry::entry_with_hook 全新初始化並與舊 Core 並存；取消依賴舊環境私鑰的 7 天離線 ECDSA grant 與 48 次強制截止鎖，改採 LabPolicy／NativeLab 鎖定長期非 production 憑證 SHA-256、非除錯、禁備份、ARM64、崩潰安全 pending 待核對鎖與累計送出次數紀錄。Lab UI 顯示獨立合成測試文案；Core（0.4.8／vc27）行為與文案完全不變。

## Data Model Impact

15004 SQL 未變，新增隔離的原生查核授權與用量紀錄，使用獨立 Keystore alias 及 no-backup 加密檔，無正文、不進資料庫或匯出。

不新增表。沿用 15004 p4_attempt，僅兩種用途接受一致版本 2 的非正文審計。拒絕版本 2 的接受、採用或封存。

vc25 沿用 15004。新對話不建立永久 AI 封存。原版接受交易及既有摘要仍受原格式保護。另以全新記憶體資料庫驗證 15005，不放入 APK。

既有 15004 欄位記錄新版對話協議 3，保留 1、2 的合法讀取，不改 DDL。

沿用 15004，對話協議 4，保留原協議 2 和 3 的傳送紀錄，其他用途仍用 1。不新增個人補充保存欄位。

沿用 15004 DDL（未改），對話協議升為 5 並保留既有 2、3、4 紀錄可讀；前景對話時間軸僅存 RAM，不新增持久化欄位或匯出欄位。

Life OS Lab 新增獨立 src-tauri/schema/schema_lab_15004.sql（DDL SHA-256 9f46182b0fa3f46e0bb06601fd3189c6ff9c8d1094aee9881fe704d6f4268d04；OBJECT_HASH 03a744e68ef0d9b7ab2d7feac9a3becf31598818382bbae6ad41fe5f98ac31ef）、v15-lab-15004-synthetic.db／.v15-lab-15004.lock／LEAF=v15-lab、contract_id=life-os/android-v15-lab/schema-3 與獨立 Keystore 別名／加密檔（lifeos-v15-lab-api-wrap-v1／v15-lab-api-key-v1.enc、lifeos-v15-lab-usage-v1／v15-lab-usage-v1.enc）。schema_core_15004.sql（374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2）零更動。

## Migration Impact

無遷移、降版或舊機操作。只限無舊 Core 的乾淨 ARM64，禁止原地更新。

U1 A 例外只限本人在已綁定的 vc22 上安裝同簽章 vc23，無 DDL、遷移、清庫、降版或新安裝。

不遷移。沿用原合成 15004、金鑰別名、原密封狀態、原試驗時鐘與所有累計次數。

保持合成 15004、Tx P／Tx E、收據、Android 包名、密封狀態、金鑰別名、原截止和所有累計次數。不遷移。

沒有遷移或改寫既有裝置。未核定進一步更新或裝置轉換。

無遷移。舊裝置更新需由本人核對。

無資料遷移。以固定 vc26 測試程式建立合成資料，再由 vc27 開啟。

UX Relief 無 DDL 或資料遷移；以隔離測試驗證歷史協議 4 紀錄於協議 5 下可完整重開與讀取。

Life OS Lab 為獨立 App ID 新安裝，不遷移、不讀取、不覆蓋舊 Core 0.4.8／vc27 或 0.3.15／vc16 資料。首啟以 fresh_entry::entry_with_hook 初始化；Core 維持 reopen_controlled_profile 拒絕空白目錄。

## Provenance Impact

保留既有單筆來源、作者、引文、版本、交易和保存決定。匯出標示與應用版本一致。

僅 feedback 新請求使用 core.single.zh-Hant.2，舊紀錄保持 .1。請求及預覽同一份內容，逐字驗證不變。

新提問採 core.single.zh-Hant.3。歷史 .1 及回饋 .2 規則保留。可選方向不屬於本人回答、證據或保存的 AI 原文。

角色、逐字引文與版本由原生核對。理解和補充不計獨立事件。當輪閱讀參考不自動寫入理解。

明選合格理解及片刻，逐項驗證原句、角色、順序、確切版本及來源狀態，補充另核對。

不自動重綁，不採用無法核對或部分結果。未留存被拒回覆或服務原始訊息。

補充只取已核對的本人原文。模型不能代填或偽造。片刻和理解仍逐項核對來源、類型、版本與唯一引文。

零 AI 帶入起筆維持純 user 署名；多來源手動起草維持 adopted_ai／assisted 誠實署名；前景時間軸不混入持久化證據；「把我的補充記成新片刻」零 AI 文本且須本人手動保存。

Life OS Lab 沿用相同來源出處、逐字引文、簽名誠實與匯出隔離規則（匯出版本獨立取 LIFE_OS_LAB_VERSION 預設 0.5.0，Core 維持 0.4.8）。

## Historical Context Impact

沒有增加可送出的歷史來源、未選內容或回送模型舊回答的用途。

沿用 U3 本人明選及每輪明示範圍。

沿用原對話至多三輪的範圍，不自動加入其他記錄、上輪補充或 AI 回覆。

解除 3 輪硬性封頂改採軟性停頓，仍不自動加入其他紀錄、未勾選之先前補充或任何先前 AI 回覆。

Life OS Lab 與舊版 Core 完全隔離，不承接任何舊版紀錄或歷史回覆。

## Consent Impact

本人已核定限定發放及準備，未核定任何實際封包。原生啟用和金鑰管理不等於同意外送。本人須確認專案未開計費、條款及免費額度。

原裝置內逐次同意，保留原 48 次總上限、待核對、既有試驗截止。舊拒收不得重送。

告知同次提問也會請模型給思考方向。沒有增加分享資料、請求次數或變更原安裝門檻。

只限原 ARM64 本人試驗安裝。本人每次另行同意，更新不增加 48 次上限或延長截止，不由工程端外送。

每輪須另行預覽及明示同意。前次補充預設不附帶。不傳歷史問答、舊 AI 回覆或未選母片刻。未使用本人額度。

每次同意涵蓋一份凍結請求。撤除事前分詞器與容量拒絕，不變更零額外費用、原截止或累計 48 次上限。本人逐輪確認。

維持單次授權、待核對、48 次合計、原截止、零額外費用，不自動重送。

每輪重新預覽與同意。僅限原裝置、原合成 15004、原截止、總計 48 次及零額外費用，無自動重送。

第 4 輪以上及多來源手動起草均須每輪明示同意；外部「整理成討論文字」採明確隱私／模型訓練／剪貼簿風險揭露並由本人勾選項目、手動複製，無自動跳轉或外送。

Life OS Lab 新安裝預設停用，程序重開後須本人重新開啟；無 7 天／48 次強制截止鎖，但維持本人 Gemini BYOK、每輪明示同意、合成測試限定、異常 pending 須人工核對及不自動重送。

## Provider Transmission Impact

只限 gemini-3.1-flash-lite，7 天共最多 48 次，台灣時間 2027-01-03 23:33 截止。未使用真實憑證、未呼叫模型、未新增費用。跨片刻輸入上限尚未證實，仍關閉外送。

只更動 question 指令與回覆結構。未由工程端送往服務，未啟用正式 14B 或跨片刻外送。

Android 跨來源仍關閉。沒有外部 token 計數、模型呼叫、裝置操作或新版交付。

僅原安裝專屬 vc25 具 U3 實際 Gemini 接線。未傳本人資料，工程驗證沒有呼叫服務或使用本人額度。正式 14B 仍關閉。

原裝置 U4 才有試驗接線。沒有真實 Gemini 呼叫或使用本人金鑰。

僅當次勾選和已確認的內容可外送。移除回覆格式中對本人補充引文的要求。工程測試沒有呼叫 Gemini。

對話協議 5 與多來源手動 view_draft 維持既定端點與模型，不回送先前 AI 回覆；外部討論文字僅為本機敏感剪貼簿整理，不連線外部服務；本輪工程驗證未呼叫真實 Gemini。

Life OS Lab 仍關閉正式 14B，僅於 android-v15-lab 且編譯期綁定合法 64 位小寫 hex LIFE_OS_LAB_SIGNER_SHA256 時開放對話通道；本輪工程驗證未呼叫真實 Gemini。

## Tests Added

新增安裝碼、簽發者、時鐘、額度、失敗及重啟邊界，另有 320px 設定入口和 APK 靜態核對。

新增格式、引文、提示版號綁定、拒收後重開與錯誤畫面的合成回歸。

U1 新增更新資格、密封狀態延續、空白目錄拒絕、跨版重新開啟、APK 新舊比對。

U2 覆蓋方向有效性、版本用途、延遲與重入、回看、核對失敗、拒收與寫作參考。

U2 新增 vc23 固定合成問答重開、原授權下的已用 2 到 48 次及待核對組合、版本閘門及交付證據比對。

兩事件與兩份觀點、混選、重播、補充、引用錯配、來源漂移、更新相容、狀態讀取和用量核對。

長文、混選、單輪揭露、拒絕保留、完整匯出、重開失效及新 DDL。

三來源三輪、結構與錯誤分類、無重送、跨版原資料保全、手機提示與更新身分。

三組各三輪的請求與回覆格式、重複字句與空白保真、錯配與偽造拒收、原版資料重開、安裝簽章及額度續用。

UX Relief 新增 externalChat.test.ts、Results.test.tsx、reviewPacket.test.ts 協議 5／第 4 與第 6 輪測試、Rust u5_soft_pause_receipt_cap_and_multi_source_draft（35 輪超過 64 筆收據自動結案＋多來源起草＋舊協議 4 相容）、u5_schema.py 4 輪驗證及 phone_dialogue.py 軟性停頓／外部討論文字／時間軸／零 AI 起筆／補充記成片刻／安全退出端對端測試。

Life OS Lab 新增 LabPolicyTest.java（82 項負向檢查）、manifest_lab.py、lab_apk.py 及 full_local_tests.rs 之 cfg-gated Lab 身分與跨 App 隔離斷言。

## Tests Executed

實際執行型別、Vitest、Vite、原生篩選、JVM、獨立測試簽發、Chromium、鎖定 ARM64 Cargo、Gradle、lintVital、apksigner、aapt、嵌入資產、Drive 權限與摘要前後驗。

續修僅執行 Rust 指定篩選、ARM64 Cargo、TypeScript、前端 Vitest、Vite 與瀏覽器 thoughts。未包裝新 APK 或代為連線。

U1 執行原生指定篩選及跨版測試、JVM、TypeScript、Vitest、Vite、設定與 Chromium、ARM64、Gradle、APK 與 Drive 前後驗。

U2 以隔離 host、TypeScript、Vitest、Vite、Chromium、ARM64 與嵌入資產驗證。

U2 身分測試先紅後綠，JVM、鎖定 host、跨版、TypeScript、Vitest、Vite、設定、Chromium、ARM64、Gradle、APK 與受限交付前後驗。

執行記錄與未完成條件見 docs/validation/v15-14b-u3/README.md。

詳見 docs/validation/v15-14b-u3-capacity/README.md，包含首輪失敗、修正及最終證據。

見 docs/validation/v15-14b-u4/README.md，保留前置失敗與檢查限制。

見 docs/validation/v15-14b-u5/README.md 的項目、結果與限制。

UX Relief 詳見 docs/validation/v15-14b-ux-relief/README.md 與 verification.txt。

Life OS Lab 詳見 docs/validation/v15-14b-lab/README.md 與 verification.txt。

## Verification Results

前端 31 通過。原生 7 通過、321 未選。JVM 62 負例按預期拒絕。重啟後預建缺 Tauri 產物 exit 1，等待 Cargo 接線後重建全部檢查 exit 0。v2、17 資產及原生庫吻合，53,489,944 bytes，SHA-256 d7dbc90bf4e947fdba861e7917e1a95412f235285ed9728890f08a770a4de7e1。Drive 新檔同摘要，檔案與資料夾皆 owner-only。

續修前原生兩項及畫面三項針對性斷言失敗。修正後原生 12 通過、318 未選，Vitest 31 通過，Chromium 58 個檢查點通過，型別、Vite 和 ARM64 編譯 exit 0。僅工程證據。

U1 工程結果與限制見 docs/validation/v15-14b-u1/README.md。原生 21 項及另選跨版 1 項通過。JVM 62 加 64 項預期拒絕。Vitest 31。並行時瀏覽器逾時一次，單獨重驗 58 個檢查點通過。雲端重啟後重新編譯並核對交付檔。

U2 三次回歸修正前各 exit 1。最終選測原生 24 通過，1 舊更新測試未執行，309 未選。Vitest 31、瀏覽器 71 個檢查點、17 筆資產通過。工程驗證 exit 0。

原生 32 通過，另專項命中 vc23 跨版 1 項。JVM 62 與 116 項負向檢查。Vitest 31。Chromium 首次與編譯並行於 48 個 PASS 後逾時，單獨重驗結果與限制詳見 docs/validation/v15-14b-u2/README.md。

原生 49 項通過，3 項預設略過，另跑其中 vc24 跨版 1 項通過。兩個 JVM 套件 62 和 348 項拒絕檢查。Vitest 32 項。Chromium 6＋6＋7＋77 項，另驗 320px 設定。單片刻並行時 21 項後逾時，維持原條件獨立重驗全部通過。ARM64 及 17 個資產、Gradle 編譯和 Manifest 核對通過，沒有建包或簽發。失敗與限制見 docs/validation/v15-14b-u3/README.md。

U3 容量修訂的原生選集 54 通過、3 忽略，另執行 vc24 重開 1 項、比較 5 項、揭露 4 項。37 筆原文的完整請求 774,646 bytes，另 7 組真實格式 IPC 預覽取消後無新嘗試。Vitest 36 項、最終瀏覽器 97 個檢查點、JVM 兩套、鎖定 Rust、Android、17 項資產、簽章及 15005 記憶體 DDL 查核皆 exit 0。曾有原生 101、瀏覽器逾時與冷快取 Gradle 1，保留於容量驗證紀錄。最終包 0.4.6 vc25，53,279,868 bytes，SHA-256 600187b278251e4590e864b749ff679e02887980ee5009612078b45e79fae191，與既有簽章報告相符。Drive 原受限資料夾新增一份，雜湊、大小及僅 owner 權限回讀相符。舊實檔比對於 Cloud 重啟前完成，重啟後舊檔下載 403。最終包依原固定證據、產生的兩版專案及舊檔 Drive 摘要比對。未執行本人手機更新與真實 Gemini。

U4 工程來源與交付見 docs/validation/v15-14b-u4。原生 57 通過，4 項忽略中另跑原 vc25 1 項通過。多來源三輪共 9 組、長文 7 組、前端 39 項、隔離瀏覽器 17 個檢查點、JVM、Android、17 項資產、簽章與 Drive 回讀通過。先前 exit 101 與瀏覽器逾時 exit 1 均收錄。0.4.7 vc26 53,350,192 bytes SHA-256 bfd79ad66f7a4e719a4f30e21a4ff64fc47e94a072c3a858eeb86d4fe8147dc5。原 vc25 保留，僅 owner。

U5 原生選跑 57 通過，0 失敗，5 項舊版依賴預設略過，另跑 vc26 重開 1 項通過。9 輪合成傳輸與 7 組容量查核、Vitest 39 項、TypeScript、JVM、Chromium 12 加 6 項和 ARM64 APK 驗證通過。第一次畫面測試在非同步預覽未等候時失敗，加入元素等候並保留逐字斷言後通過。交付 0.4.8 vc27，53373996 bytes，SHA-256 8270ca47845d9e0d25cc6c2e9bbc7d4cbd5330f294cb6c578e65b399131356f2。Drive 擁有者限定及新舊檔案回讀通過。結果、限制及失敗見 docs/validation/v15-14b-u5/README.md。

UX Relief（Antigravity Linux VM 離線驗證）：TypeScript 0 錯誤、Vitest 12 檔 80 項通過、Vite 建置通過、JVM TrialPolicyTest／TrialUpdateTest 通過；隔離 Linux Native comparison_tests／full_local_tests／full_disclosure／reflection／p2／p4 全部通過（含 35 輪超過 64 筆收據自動結案、多來源起草與協議 4 重開相容）；u5_schema.py（12 組 4 輪）與 isolated_selection.py 通過；Chromium 5 項流程（dialogue／views／draft／thoughts／verify，使用 /tmp 複本指向 Playwright 官方沙盒 Chromium 且保留 chromium_sandbox=True）全部通過；非交付用 Android aarch64 cargo check、Gradle compileDebugJavaWithJavac（33 tasks，於 /tmp init script 使用 Google GCS 官方 Maven Central 鏡像快取）與 manifest.py（0.4.8 vc27）通過；schema_core_15004.sql SHA-256 一致、生產 UI 零「鏡子／鏡像」、verify_handoff.py 與 ai-workflow.mjs validate 通過。詳見 docs/validation/v15-14b-ux-relief/verification.txt。

Life OS Lab（Antigravity Linux VM 離線驗證）：tsc 0 錯誤、Vitest 12 檔 80 項通過、Vite 建置通過（131 modules）；JVM TrialPolicyTest（62）、TrialUpdateTest（350）與 LabPolicyTest（82）全數通過；隔離 Linux Native Rust Core（android-v15-full）4/4 與 Lab（android-v15-lab）4/4 通過；Lab 0.5.0／vc1 aarch64 cargo check、prepare-android-a-gradle.py --lab（isMinifyEnabled = false、usesCleartextTraffic = "false"）、Gradle compileReleaseJavaWithJavac（33 tasks，/tmp GCS 官方 Maven Central 鏡像快取）與 manifest_lab.py 通過；Core 0.4.8／vc27 aarch64 cargo check、--full、processDebugManifest（8 tasks）與 manifest.py 通過；核心不變量與零「鏡子／鏡像」掃描通過。詳見 docs/validation/v15-14b-lab/verification.txt。

## Manual Verification Required

由本人依 docs/validation/v15-14b-u5/README.md 在原 vc26 裝置檢查更新、原期限與用量。僅限合成資料。若安裝要求移除原程式請停止。

vc27 原地更新與 U5 第二輪修正已由本人於原裝置確認 OK。本輪 UX Relief 尚未簽署交付新版 APK；待本人先核定下一版實機驗證 APK 簽章路徑（原簽署環境原地更新 vc27 → vc28 或獨立 App ID 長期非 production 簽署備援）與版本放行條件後，再進行實機手動查核。

Life OS Lab 後續手動操作：由本人於本機電腦產生長期非 production keystore（lifeos-v15-lab.jks），將 5 項 Secrets 填入專屬 Private 簽署 Repo mattlin715/life-os-lab-signer，手動觸發 workflow_dispatch 建置與下載 APK，並與未動之 Core 0.4.8／vc27 並存安裝完成首啟設定與實機查核。

## Documentation Updates

docs/validation/v15-14b-trial/FOUNDER.md 為操作指引，README.md 與 SHA256SUMS 保存本輪結果。決策及適用範圍另存 V15-FULL-14B-TRIAL.md。

續修追查、結果和受限更新提案見 docs/validation/v15-14b-feedback/README.md。

U1 核定、操作與結果保存於 docs/validation/v15-14b-u1。

U2 查核證據與提案見 docs/validation/v15-14b-u2-proposal/README.md。

本人 U2 決策原件、試驗說明及檢查輸出見 docs/validation/v15-14b-u2。

U3 決策、工程驗證範圍及後續門檻見 docs/validation/v15-14b-u3。

本次正式核定內容及後繼 DDL 摘要見 docs/validation/v15-14b-u3-capacity/FOUNDER_DECISION.md。

U4 授權摘要、技術邊界、測試與實機步驟見 docs/validation/v15-14b-u4。

U5 決策、原文使用及查核步驟見 docs/validation/v15-14b-u5。

UX Relief 決策原文、檔案雜湊清單與離線驗證紀錄見 docs/validation/v15-14b-ux-relief。

Life OS Lab 決策原文、19 檔雜湊清單與雙模式離線驗證紀錄見 docs/validation/v15-14b-lab。

## ADR Impact

未改 ADR、架構或 Book Zero。保留 11B、14B 正式啟用、15B、16B、ADR-0013、R3 和 M2-D／036 限制。

僅依 U3 A 限定用途。保持 ADR-0010、原 11B 其他邊界與正式 14B 門檻，不修改 ADR。

保持既有用途、授權及 14B 正式門檻。本人修訂僅取代容量要求。

同一用途及資料邊界，不改 ADR 或既定啟用門檻。

未變更 ADR、使用目的、資料信任根或啟用門檻。

UX Relief 未變更 ADR、Constitution、Book Zero、15004 DDL 或正式 14B／15B／16B 門檻。

Life OS Lab 未變更 ADR、Constitution、Book Zero、schema_core_15004.sql 或正式 14B／15B／16B 門檻；獨立簽署與隔離目標係依 ANDROID_SIGNING.md 備援路徑與本人核定辦理。

## Deviations From Plan

唯一提前發放例外為正式登記的 V15-FULL-14B-TRIAL A，受限本人查核檔案不代表完成候選。

原核定後唯一追加更新例外為 V15-FULL-14B-TRIAL-U1 A。

依本人新授權取消本機分詞及固定輸入上限，不再以分詞器阻擋試驗。

核定 U4 A 僅追加一次 vc25 至 vc26 的本人查核更新。

新增 U5 A 單次受限原地更新，未開放新裝置或延長試驗。

UX Relief 僅完成核定 5 項體驗改進之原始碼實作與離線工程驗證，未建置或簽署交付 APK，未延長試驗或變更簽章身分。

Life OS Lab 依本人決策停止依賴舊 Codex 簽署端，改由專屬 Private Repo mattlin715/life-os-lab-signer 之 GitHub Actions Encrypted Secrets 執行長期非 production 簽署；本 VM 未產生或接觸私鑰、未簽署交付 APK。release buildType 維持 isMinifyEnabled = false 以符合已驗證之 Core 非混淆執行期行為並保留 DEX 檢查標記。

## Known Limitations

官方公開 tokenizer 檔案遭 HTTP CONNECT 403。本機無法證實跨片刻輸入上限，未使用外部計數。未驗完整來源及 Windows canonical，沒有轉用舊 PASS。

原錯誤圖無法唯一歸因，未確認服務端結果或金鑰失效。U2 尚無 APK 或真實模型驗證。

Drive vc23 檔案串流下載代理回覆 403。核對原固定簽章、父資料夾、大小、雜湊和原始碼，另直接驗證 vc24。未直接重驗舊 APK，未操作真機，未驗真實生成。

官方分詞器來源 HTTP 403，環境權限確認未完成。尚未證明輸入 token 上界。未簽發 vc25、未跑真實 Gemini、手機更新或新版 Windows canonical。

最新 vc25 仍受 15004 持久化格式限制。15005 未在裝置啟用。真實 Gemini、原裝置更新及新版 Windows canonical 未由工程驗證。

未重現本人歷史回覆，未以真實服務驗證，未執行裝置更新或本版 Windows canonical。

未重播本人歷史外送或取得原始回覆。舊 APK 本次無法重新下載，以固定簽章證據及 Drive 雜湊對照。未做實機、真實 Gemini 或 Windows canonical 查核。

UX Relief 未呼叫真實 Gemini、未接實機、未簽署交付 APK、未執行 Windows canonical 或需外部主機夾具之 core_update_reopens_vc22..vc26；Android 敏感剪貼簿視覺遮罩與既有 64 筆收據實機清除體感待實機驗證；本 Antigravity VM 不持有原 APK 簽署私鑰。

Life OS Lab 尚未執行真實 Gemini 呼叫、實機安裝、已簽 Release APK 產出（待本人填入 Secrets 後執行首次 workflow_dispatch）、Windows canonical scripts/verify.ps1 或需外部主機夾具之 core_update_reopens_vc22..vc26；VM 直連 Maven Central 遭遇 HTTP 429，暫用 Google GCS 官方鏡像於 /tmp init script（未提交至 repo）。

## Remaining Risks

實際帳單與專案資格須本人核對。時鐘及授權依賴正常裝置、原生 Keystore 和本次唯一簽發環境。到期或無法確認即停止。本人仍須驗證實際服務行為。

模型可能拒絕較大請求、引文不唯一或角色不符，仍可能用掉一次。原截止與剩餘用量以本人裝置為準。

實際模型可能無法完成、服務拒絕或回覆不符。實機須由本人逐次確認，失敗仍計入嘗試。

服務仍可能拒絕、未完成或回傳不符資料來源的內容，須由本人確認實際體驗。

原試驗期限將於台灣時間 2027-01-03 23:33 到期，且原簽署環境長期可用性尚未定案；下一版實機交付須由本人明確擇定原簽署端原地更新或獨立 App ID 備援方案。

Life OS Lab 長期 keystore 私鑰保管與備份責任由本人承擔（若遺失 keystore，未來將無法原地更新 com.lifeos.review.v15.lab）；解除 7 天／48 次強制截止後，須由本人自行留意 Google AI Studio 免費額度與帳單設定。

## Git State

專用分支 codex/v15-android-full-experience，核定 547a1ceea7935569c92379e8d33b6c01fa5dd323，產品 b52ff738748c4cc86eafa4bbdd408c9eac9549f9，證據 63f4f331e542076ca294f935b8c8728d3cfdb4e6，均已固定並推送。

問答回饋修正 145f2362e1f2bcb60b43562d770acf94b4d0e278，工程證據 7e2a9cead2cc08d19316d80c15af0737055c73ca。

U1 產品 5a86f28cb02febdaa3e7b7d545f8799b81ab4c01，證據 c2cf6255b1495c4c360e244108ef5c539dc570fa。

U2 工程來源 c147a1f52aa0ea835fde1fc82b9942963363a1ac，證據 de560f5d75e5cdfca91b50219d46c77575043f0e。

U2 發放來源 388e8f20b221a5f14e3a770fd52a5470572918c9，證據 2d433942d5890fcc3b05b3e8be53a19ec2ac1310。

U3 工程來源 113f1edfcbf13dca82d248194fbcf3d51113d3c6，工程證據 523c67a84bf519cee34b87cbf7e01d60632b3b3a。

容量工程來源 8b64f65d827007734972d14f059073102722dd5f，受限交付證據 18d4a495d5e913670f2d46a9e96456d85b569d4d。

U4 產品 be4d5a21a262f693ec0c9edc8ab29d7d8e199083，證據 40335db788ea6ef3958975c3a1bb093fe82f9fbe。

U5 產品 b2415c8427f5e35e0312c18cb806d2b654d87aa3，證據 2ec98bc1eaa7faaf3fb9b7b5ca4cf58e740caa19。

Antigravity 接手交接 d962410d2029caaae7bc264a84bacaf7062924bb；UX Relief 產品 a995efc4f2f80b5024eba923413201167f93c279，離線證據 db775d76542b96d076b5e18539d4dcfefd623914，序列 106 登記 731f8124b1cb16d6acd86502716efb32b126301f。

Life OS Lab 產品 8778c25a6e55f32018a07a4f211482bab73022c6，離線證據 097d4c8f55d589236f887a19db67f23abfe6da39。

## Engineer Completion Status

implementation 持續中，Life OS Lab（com.lifeos.review.v15.lab，0.5.0／vc1）原始碼、隔離契約與離線雙模式驗證已完成並推進正式紀錄，待本人於本機建立長期 keystore、填入專屬 Private 簽署 Repo mattlin715/life-os-lab-signer 之 Secrets 並觸發首次已簽 APK 建置。正式 14B 保留。未宣告接受、完成、封存、合併或發行。
