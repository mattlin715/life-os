# 11B 剩餘工作與 Gemini 實測準備

產品基準為 83f4ce834bfef47f9054605b3b19eee35df11907，修正後為 **fa9a5937309179ce88368934c9ff4731d675b454**。[核定範圍](../v15-15004/V15-FULL-11B.md) 限全新合成 15004。13A 已處置，毋須重驗。14B 本人 0/18，Gemini 服務呼叫 0，S1–S3 九列均待判定，另有一個當場新例待測。未使用私人資料、實際憑證、裝置或付費服務。

入口為 [受限查核提案與操作步驟](TRIAL.md)、[本人查核單](14B.html)、[18 格 CSV](14B.csv)、[故事紀錄](stories.csv)。正式候選仍待下列條件全部滿足。

## 依執行順序盤點

| 工作 | 已有進度 | 尚缺與完成判準 |
|---|---|---|
| 安全取得受限版 | Android 可建包，已有原生金鑰視窗、傳送與本機保管路徑。一般 Android 仍以 full_compare.rs 的 ENABLED 阻擋跨片刻。 | 先核定 [受限發放提案](TRIAL.md) 並依正式流程記錄。實作並證明受限版原生授權、單一乾淨裝置、到期、共用額度、失效和停用清理。不能由 WebView 或單靠金鑰啟用。非受限版維持關閉。檢查 build 身分、簽章、資產、權限及受限交付。 |
| 真實 Gemini 單筆 | 已有固定 HTTPS、敏感標頭、不用代理、不重導或重試、25 秒限制與原生回覆查核。本次修正兩條路徑的合法中繼欄位。 | 本人核對帳戶、未開計費、可用額度與適用條款，原生輸入測試金鑰。先驗寫入、查看、取消零外送。首次實送須核對唯一用量、實際版本、引文和回答。再驗已存回答、反駁、另一角度、起草、預設保留及取消保留、重開與清除。 |
| 跨片刻輸入上限 | 32 項、8192 UTF-8 bytes、輸出 2048 tokens、32768 bytes 候選與回覆用量拒絕已有本機檢查。 | 在外送前對同一份凍結內容證明輸入最多 8192 tokens。固定模型與 tokenizer 版本，核對正規化、特殊符號、繁英日、換行、邊界及模型封裝成本。無證明就拒絕，禁止截斷、另送計數或換模型。 |
| 兩件差異首輪 | [傳送](../v15-11b-transport/README.md)、[分享](../v15-11b-sharing/README.md)、[輸出](../v15-11b-output-review/README.md)與[到期](../v15-11b-expiry/README.md)有既有工程證據。 | 真機對照兩件獨立事件，預覽 → 同意 → 服務 → 逐字引用 → 本人決定 → 查閱與失效。並測拒絕、斷線未知、權限、過期與單一 consent／attempt。先過此項才依序開放其他測試。 |
| 三入口與五用途 | 片刻、理解、後來片刻的手選及一層關聯已有實作，另有[起草](../v15-11b-drafting/README.md)。 | 真機逐一做兩事差異、觀點提問、重複、變化、起草，逐次同意。檢查同一事件重述、批選排除、純自寫與混合作者、略過、舊版、改名、移除、理解單獨選取。缺獨立性、不同日期或兩筆合格回答時不能偷補。保留本機閱讀和直接寫。 |
| 模型品質 | [S1–S3](../v15-full/STORIES.md) 有固定測題，沒有實測回答。 | 逐列完成原案、改寫、逆向、數量邊界、反例與新案。記下所有嘗試、失敗及未命中。檢查不歸因、未知、引用、替代解釋、處理反證及撤回或縮限。S3 本機拒絕與模型品質分列。服務成功、固定答覆、無候選都不能代替命中。 |
| 原生與服務邊界 | 已有拒絕模型、時限、來源改變、單次消耗和未知查回的離線證據。 | [完整矩陣](../../architecture/11_Cross_Experience_Reflection_Design_Gate.md#founder-approved-evaluation-matrix) 與 [驗證計畫](../v15-11b/VERIFY.md) 每格綁定最終來源及適用證據。核對實際送出 bytes、目的地、版本、作者、語言與同意，119／120 秒、雙擊、故障、失焦、金鑰及設定變更、多候選、重導、危險推論、錯引及遲到。未支援 provider 一律拒絕，禁止備援。 |
| 資料與清理 | 15004 DDL 不變，已有[清理證據](../v15-11b-retention/README.md)。 | 核對空庫准入、混庫與舊程式拒開、receipt、ABI、journal、並行、CAS、故障交易及查回。接受與編輯分版、只存理解、拒絕及復原分開測。核對八表、匯出、快取與診斷。未接受內容最晚 24 小時失效，非內容紀錄 30 天清理須驗證中斷復原。失效刪副本，刪假設不連帶刪片刻。停用後仍可查回、閱讀、匯出與刪除。 |
| 真機及本人 | 13A 的代驗不適用。介面切換範圍是一起回看的說明與決定，模型提示維持繁中。 | [21 個原型畫面](../v15-parity/CASES.md)、V01–V15、W1–W11 及分歧逐項核對。真機 320–430、字級、長文、鍵盤、返回、休眠、背景、程序終止、Keystore、SAF、網路與停用。三語各六項本人判斷，落差修正後再驗，不能用日期格式或自動化代驗。 |
| 正式驗證與交付 | 本輪是 implementation 限定修正。 | 所有必要格均有證據後，更新工程報告，依官方 gate 在同一凍結來源做 TypeScript、前端、原生、瀏覽器、CORE-F1～F3、Windows canonical 前後驗、ARM64 APK 簽章及逐檔嵌入核對。舊 PASS 不轉移。核定範圍內 owner-only 新檔交付，保留舊候選。Founder 接受、正式啟用、合併與 release 都不自動發生。 |

## 本輪確認的接入限制

Google [文字段簽章](https://ai.google.dev/gemini-api/docs/thought-signatures?generate-content=true) 及 [GenerateContent 回覆](https://ai.google.dev/api/generate-content) 允許附加欄位。舊單筆只准一個 text 欄位，跨片刻拒絕未知欄位。共用解析器現可丟棄不透明的 thoughtSignature，若有 modelStatus 則僅准 STABLE。只把唯一的最終正文交給既有用途、來源及引文審核。沒有保留或回送簽章，沒有更改提示、用途、URL、模型、schema 或同意。這是依文件重現的相容性問題，沒有證明過去手機錯誤由它引起。

Google 官方 [分詞器對照](https://github.com/googleapis/python-genai/blob/main/google/genai/_local_tokenizer_loader.py) 將固定模型指向 Gemma 4，官方 [本機實作](https://github.com/googleapis/python-genai/blob/main/google/genai/local_tokenizer.py) 標為實驗性。此次公開 tokenizer 檔案下載遭網路代理拒絕，HTTP CONNECT 403。尚未證明適用的上界。單憑字數、bytes 或送出後回報的用量都不足以證明。Google [countTokens](https://ai.google.dev/api/tokens) 會另傳內容，[11B 契約第 6 項](../v15-11b/CONTRACT.md) 禁止外部計數，本案不申請例外。

## 這次的工程證據

- [變更檔摘要](PRODUCT.sha256) 從 repository 根目錄核對。[原生輸出](native.txt) 的兩個中繼欄位回歸先在舊解析器失敗，exit 101。修正後 2/2 通過，exit 0。鎖定 host 測試以 comparison_、provider_contract_、reflection_、gemini_ 聯集選到 59 項，其中 28 項名稱含 comparison_，共 59 通過、269 未選，exit 0。前述兩項已含在 59 內。未宣稱跑完 328 項。負例含不穩定模型、不合法簽章欄位、思考或工具段、角色、攔截、重複鍵、用量超限和誤接舊來源。
- [建置紀錄](checks.txt) 保留舊除錯版被新增檢查攔下的 exit 1。只有 Full 的隔離 scaffold 關閉 App、JNI 除錯，主視窗明示禁用 WebView devtools，其他模式未變。原生 Cargo build 使用 locked android-v15-full，dev profile，122 個編譯警告。離線 Gradle 第一次缺四項相依檔，exit 1。透過原有 Maven repositories 補齊後，沒有略過 lintVitalDebug。assembleDebug 仍使用非正式簽章路徑，exit 0。Android 依賴另有淘汰 API、Java 8 及 Gradle 提示。
- [APK 核對](apk.txt) 使用全新隔離 scaffold、原生庫與重建後逐檔相同的 Vite 輸出。Life OS Core 0.4.2／vc21，com.lifeos.review.v15.core，ARM64，53,462,956 bytes，SHA-256 為 94e890f9b17e6cb9a0c24bad1d0129832fae76073a856d92cf4677a4cd6dfef2。v2 單一簽署者，憑證 SHA-256 為 e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e。apksigner、封裝 manifest、.so 位元組、17 份嵌入資產均通過，exit 0。禁止覆蓋舊版。這份是內部建包證據，不是已發放的查核版。未上傳或安裝 APK，未驗裝置實際除錯狀態。
- [查核單測試](verify_form.py) 在 repository 根目錄使用 Playwright 與 Chromium。環境政策禁止 file URL，改以離線記憶體載入同份 HTML。320px 下 18 格待驗、4 種選項、CSV 匯出、接續和防覆寫通過，零外部請求。未在實體手機驗證開檔。另附無腳本的 CSV。
- 未重跑全套 UI、Windows 或歷史治理，未執行裝置或模型驗收。外送門檻、使用者同意和既有版本的正式結果不變。
