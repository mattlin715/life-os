# V15-FULL-14B-TRIAL A ｜ vc22 單片刻連線查核

[本人步驟](FOUNDER.md) · [核定原文](V15-FULL-14B-TRIAL.md) · [核定提案](../v15-11b-trial/TRIAL.md) · [剩餘工作](../v15-11b-trial/README.md)

基準 cf81a504d2333cc54ccdde1429eaab016e827c91，決策 547a1ceea7935569c92379e8d33b6c01fa5dd323，產品 b52ff738748c4cc86eafa4bbdd408c9eac9549f9。只有 codex/v15-android-full-experience。正式 writer 以既有 decision_required、transition、resolve-decision、transition 記錄 81 至 84，保留原始核定和 14B。未核准正式啟用、合併、發布、舊資料或額外費用。

## 本輪限制

- 限 com.lifeos.review.v15.core，0.4.3／vc22，原非正式簽章，乾淨 ARM64，原合成 15004、DDL 不變。不可原地更新。保護舊 Core 及 Zenfone 10。只有建包時同時指定 --full 與 --founder-trial 才接受查核綁定。未開通的版本不應取得傳送許可。
- 固定 UTC 2026-12-27 15:33 至 2027-01-03 15:33，不含截止時刻。檢查自動時間、系統時間、啟動計數和經過時間。保留密封狀態的時鐘基準。沒有新增網路校時、裝置識別或權限。依賴未遭竄改的系統與既有本機信任邊界，並非對 root 或惡意 OS 的遠端證明。
- 原生 App 產生不含硬體資料的隨機安裝碼。啟用碼以獨立試驗簽發者簽署，綁定專用版本、期間、上限與安裝碼。簽發時只接受本人在本對話回傳的公開安裝碼，單一綁定且不重新分配。簽發工具位於本次受限工作環境的 /workspace/full/trial14/issuer/issue.py，單一參數為該碼。工具檢查交付完成、期限及首次綁定，重查同一安裝僅取回原啟用碼。簽發狀態或工具遺失時停止，禁止重新建立或替換綁定。不得要求本人提供服務金鑰。
- 這個啟用碼不能用來呼叫 Gemini。核對裝置與專案資格後才在原生設定啟用。程序重開需本人重新開啟。額度及授權資料在應用專用 no-backup AtomicFile，與 Gemini 金鑰使用不同 Keystore alias。資料不含正文或金鑰，不進入合成庫、匯出或診斷。清除金鑰會停用，不退款或重設計數。
- 既有每次預覽、明示同意、消耗、版本和背景 epoch 驗證仍有效。所有 Android Gemini 外送都經同一個 post_gemini 入口。傳送前先原生保留一次額度並讀回密封檔，失敗或未知均不退回。未完成時禁止下一次保留。第一次成功後亦停在待核對，須本人查看用量後再按「已核對，繼續查核」。外送不足以判定保存。結果未知不得重送。原生停用、離開前景或更改憑證令原有授權失效。仍可在本機閱讀、匯出、清理或刪除。
- 費用上限為零。本人須確保專案未啟用計費、確有免費額度及條款適用。App 不能由金鑰判讀實際帳單。未呼叫服務或外部計數。公開分詞器下載遭代理 HTTP CONNECT 403。無法證實凍結的多來源請求輸入 token 上界，依提案限定單片刻，Android 跨片刻 ENABLED 仍為 false。真實兩事差異、其他用途、S1–S3、真機 Keystore、SAF、生命週期及本人三語 0/18 仍待驗。正式來源凍結與 Windows canonical 留在完成候選的 validation，未轉用歷史 PASS。

## 工程核對

- [產品檔案](PRODUCT.sha256) 從 repository 根目錄核對。使用鎖定依賴的 pnpm exec vite build --mode android-v15-full、獨立的 Tauri scaffold、android-v15-full ARM64 Cargo build --locked、scripts/prepare-android-a-gradle.py --full --founder-trial 以及 Gradle :app:assembleDebug。沿用受限測試身分，App、JNI 和 WebView 除錯關閉。
- [工程結果](checks.txt) 及 [原生篩選](native.txt)。單片刻和比較解析、交易、身分與重啟等指定測試通過，321 項未選。TrialPolicyTest 使用拋棄式測試簽發者，涵蓋安裝、錯簽、時間前後界、重啟、未知、48 次保留及第 49 次拒絕。使用原生設定的狀態代碼測試 320px 畫面，不含真實服務或裝置操作。沒有在試驗簽發者上簽發任何測試碼。
- 環境重啟清空暫存 APK。重建時曾在 Cargo 完成 Tauri 接線前啟動 Gradle，缺 tauri.settings.gradle，exit 1。等 Cargo 完成後從完整 scaffold 重新準備，核對原生庫和資產。交付僅認最後一份實際檔案。Java 及 Gradle 有過時 API 提示，Rust 有既有未使用項目警告。

## 實際交付

- 新檔 LifeOS-Core-0.4.3-vc22-14B-Founder-ARM64-b52ff738.apk，53,489,944 bytes，APK SHA-256 為 d7dbc90bf4e947fdba861e7917e1a95412f235285ed9728890f08a770a4de7e1。僅提供本人直接連結，未公開。傳送前後確認資料夾及新檔的共用狀態及權限，僅一位 owner。雲端父目錄、檔名、大小、SHA-256 與本機交付檔相符。保留舊檔。
- [簽章與嵌入資產](apk.txt) 包含 v2、單一簽署者憑證 SHA-256 e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e、套件及版本、明文與備份檢查。兩次原生庫及 17 份資產比對一致。重建版另處理首次 onResume 後才註冊外掛的情況。未安裝，未代用真實憑證，沒有簽發裝置啟用碼或模型呼叫。
- 實際裝置和專案合格性、帳單狀態，以及訊息、憑證、首次啟用和生成的真機行為須由本人確認。未將離線檢查登記為 14B 或模型驗收。
