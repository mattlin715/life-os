# v15 Android Core Experience 修正版

**待獨立複審與 Founder 體驗。** 僅供合成資料測試。Zenfone 10 仍保留 vc16 和原資料，請勿在該機覆蓋、移除或清除資料。

## Founder 走查

在整機未安裝此套件、已獲授權的乾淨 ARM64 測試機使用 vc18。無須改變手機安全設定。測試草稿時請留在同一次開啟的 App 內。

1. 寫下片刻「合成散步第一版」。從該片刻寫下理解「散步讓我有空間想一想」，再調整這份理解。改寫幾個字，按「先到這裡」。
2. 回首頁，連按同一份草稿的 × 兩次。草稿仍在，按「先保留」。重開草稿，提出放棄再多打一個字，確認舊提示已消失。再次按「先到這裡」。
3. 從「管理這個片刻」更正原文為「合成散步第二版」。回草稿比對當時與目前的片刻。確認前不能保存。選「已查看變動，保留當時出處」，保存後檢查引用仍指向第一版。也可在保存前再次更正片刻，觀察新的確認要求。
4. 從理解記下「後來又走了一圈」，查看連結與版本。回覆遺失請用下方隔離測試及畫面複審。若裝置真的出現待確認，先查已存內容和保存結果，勿重送。無須人為中斷裝置。

## 原始問題與回歸

先在舊產品執行[最初九個案例](before.py)，[結果](before.json)為 exit 1，8 項失敗，單獨新增片刻通過。涵蓋回報的四個未知結果情境、兩個放棄情境及來源變動。另發現新建理解時的來源控制仍可操作。修正後在[產品測試](https://github.com/mattlin715/life-os/blob/6fc57e41281085cf963bebb74cb249d7012aee12/tests/android-a/browser_corrections.py)擴為 [14 項](cases.json)，全數通過，exit 0。另用[對照測試](contrast.py)等待重新讀取及介面解鎖，兩項通過，exit 0。

| 問題 | 根因、修正與負向檢查 |
| --- | --- |
| CORE-F1 | 讀回新版會觸發一般草稿的過期訊息，唯讀限制也漏掉來源和連結。提交時深複製並凍結核對內容，含正規化名稱、正文、原始目標、順序、起點和連結。未知時保留只讀核對與精確閱讀。檢查建立、更正、修訂與連結，包含傳輸遺失及回傳 unknown，均只提交一次，無自動 acknowledge。對照[回覆遺失](screens/lost.png)、[真正過期](screens/stale.png)、[多來源](screens/F1-multi.png)。明確 not_applied 仍可編輯。移除副本不會改寫 receipt。 |
| CORE-F2 | 原入口以相同 id 再次觸發就視為確認。改由獨立按鈕確認，綁定當次操作、頁面和該份草稿物件。確認列放在原入口下方。測試雙擊、同一事件回合重複點擊、取消、改字、切換、離開、多草稿及保存中狀態。[首頁](screens/F2-home.png) · [改字後](screens/F2-edit.png)。 |
| CORE-F3 | keep 只有原序號，缺少修訂起點與目前狀態的比較。以原序號記錄記憶體內的來源身分、引用版本、目前版本及移除狀態。每筆異動獨立確認。顯示當時與目前內容，移除後只留標記。準備原生預覽後再讀一次，發現未確認的變動就放棄 handle，零提交。之後仍受原生 preview、CAS 及 Tx E 保護。[第二版](screens/F3-drift-2.png)確認無法沿用至[第三版](screens/F3-drift-3.png)。確認後仍引用第一版。另驗開始前已是歷史引用、[變為移除](screens/F3-removed.png)、全移除後再修訂。沒有自動改綁。 |

未變更原生交易、刪除規則、schema 15001、精確版本或 receipt 契約。A4 草稿只在本次程序內。新檢查會再讀本機分頁，資料量較大時的延遲待實機評估。未新增模型、同步、遷移或跨程序設定。

## 固定來源與正式接手

| 用途 | 來源 |
| --- | --- |
| 產品 codex/v15-android-core-experience | [6fc57e41281085cf963bebb74cb249d7012aee12](https://github.com/mattlin715/life-os/tree/6fc57e41281085cf963bebb74cb249d7012aee12) · [產品差異](https://github.com/mattlin715/life-os/compare/c13bcecc63c9cad0e617d7241debc0bdd82a6e0a...6fc57e41281085cf963bebb74cb249d7012aee12) |
| Windows codex/v15-android-core-verification | [bd58c627524b31d335f64c6166c695018a1f98a3](https://github.com/mattlin715/life-os/tree/bd58c627524b31d335f64c6166c695018a1f98a3/windows-cloud/r1) · [正式 14](../../../windows-cloud/r1/formal/14) · [逐檔雜湊](../../../windows-cloud/r1/pins.json) |
| 修正版交接 | 本索引所在的證據提交。以產品 HEAD 搭配[正式 15](../../../windows-cloud/r1/formal/15)的[狀態](../../../windows-cloud/r1/formal/15/WORKFLOW_STATE.json)、[事件](../../../windows-cloud/r1/formal/15/EVENTS.jsonl)及[報告](../../../windows-cloud/r1/formal/15/ENGINEERING_REPORT.md)。 |
| 既有保全 | [5c68f6361dff64feceadd72fc7e683837985840b](https://github.com/mattlin715/life-os/tree/5c68f6361dff64feceadd72fc7e683837985840b/docs/validation/v15-core) 的正式 10 保留由 f721970cb61c1fb405db38873e28c825de972fd9 驗證的 c13bcecc63c9cad0e617d7241debc0bdd82a6e0a。前任務封存基準 8d67079439fcb5ba8fb7e4739142b8a38395ec13 未動。 |

單一正式 checkout 由 validation／10 進入 revision_required／11、implementation／12，登記 Engineering Report／13，返回 validation／14。14 仍持有舊 SHA 的 PASS。新驗證只在核對成功後由 CLI 登記為 validation／15。review_cycle 1，人工 UI not_run，Theory Alignment Review pending。報告記錄的是送驗時進度。產品提交根目錄停在工程快照 12，驗證分支另存證據。舊 7、9、10 均非本次交接狀態。

在本證據 SHA 的乾淨 checkout 做只讀重建。Node 24.18.0、Git、Python 3，請保留 Python assertions，目的地須尚未存在。避免同時啟用兩個 writer。

```sh
sha256sum -c docs/validation/v15-core-r1/SHA256SUMS
python windows-cloud/r1/reconstruct.py ../input14 14
node windows-cloud/r1/check.mjs ../input14
python windows-cloud/r1/reconstruct.py ../review15 15
python docs/validation/v15-core-r1/check-handoff.py ../review15
```

## APK 與簽章

受限制的 Life OS APK 原資料夾內新增 `LifeOS-v15-A-0.3.17-vc18-arm64-22d0e957a708.apk`，34,375,802 bytes。Drive 回讀父目錄、大小、雜湊與 owner-only 相符。保留 vc17 並回讀原 SHA-256。公開證據不含受限連結、帳號、APK 或簽章私鑰。

- 套件 com.lifeos.review.v15.a，0.3.17／vc18，arm64-v8a，min 24，target 36，Android Debug，v2 單簽章。
- APK SHA-256 `22d0e957a7082f26ae8d87bb1a80340f12781ad4a496015256e869cc300f02e9`。
- vc18 和 vc17 的憑證 SHA-256 均為 `e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e`。同套件、簽章和遞增版本符合更新條件。未實機測試覆蓋。
- vc16 的既有憑證紀錄為 `29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`。**不能原地更新 vc16**。此環境未取得獲准的原持有人建包路徑。未讀取、匯出或公布私鑰。現有非正式簽章環境這次可延續，未保證雲端環境重建後仍在。建議指定保管人維護受限簽章環境，逐版核對憑證指紋，失配即停止更新。
- 獨立 applicationId 技術上可共存。單改 Gradle 會觸發 a_f1_host.rs 的 APP、identifier 與 native_identity_matches 檢查。需先另行核定新信任根及完全獨立的私有目錄，再校準 Tauri、Kotlin／JNI、manifest authorities、腳本與鎖，驗明兩邊不能互讀或共用資料。本次未實作。

[檢查結果](apk.json) · [檢查程式](inspect.mjs) · [重建指令](build.sh)。單一原生庫與 staged .so 完全相同。庫內五份 Brotli 資產解壓比對正式 dist 通過。ELF 三個 LOAD 均 0x4000 對齊，zipalign -c -P 16 4、apksigner verify 均 exit 0。只有套件內接收器權限，無 INTERNET、FileProvider 或 instrumentation。備份與明文傳輸關閉，AndroidX Startup provider 未匯出。

## 回歸與限制

[Linux 命中項目與 exits](checks.json)。不同套件有交集，請勿相加為獨立案例數。

- 最終 tsc、Android A web build、Vitest 65 檔 620 項、封裝 3 項都 exit 0。聚焦 Vitest 5 檔 33 項也通過。隔離 Linux A host 102 項通過，5 個 helper 忽略，171 filtered，exit 0。前版測試執行檔重用前已核對原生來源不變。缺 WebKitGTK 開發套件，使用[既有隔離方式](../v15-core/README.md)和[本版重建指令](host.sh)，Rust Api 與 SQLite 為真實邏輯，瀏覽器橋接為合成。回覆遺失在原生 committed_current 後注入。typed unknown 和 not_applied 為介面測試，後者先放棄預覽、無寫入。
- Chromium 返回 4、啟動 3、原生旅程 13、延遲保存 7，加上跨月 17 個畫面檢查點、空白／長文和分頁兩條補充路徑，最終各 exit 0。一次同時編譯及平行測試時，修訂遺失回覆的五秒等待逾時，exit 1。相同斷言重跑通過。另一次 430px／175% 重排後保存列遮擋輸入區，exit 1。調整輸入焦點捲動後，原腳本兩次 exit 0。
- Android 使用[上版建置工具鏈](../v15-core/README.md)，鎖版、隔離 scaffold，重新比對來源及 dist，編譯唯一 Android A feature，再以 Gradle 離線組裝，58 項執行，exit 0。既有 Gradle 9 相容性、Java 8 與 Android API 棄用警告仍在。此處整理可重跑步驟，實際分段建置沿用快取與外部 Cargo target，沒有再執行一輪全新建置。重建環境與簽章影響最終雜湊。
- 在還原的產品目錄沿用[原有 Linux 旅程指令](../v15-core/README.md)，改以本目錄的 host.sh 核對正式 15，boundaries.py 仍取自舊目錄。另依下列指令重跑修正。E 指向本目錄的絕對路徑，B 為 fixture，O 為新的外部輸出目錄，127.0.0.1:4217 提供已建好的 Android A dist。before.py 僅供對照舊產品 dist。
- 尚未在授權實機驗證 WebView、Android IPC、TalkBack、鍵盤、背景、冷啟動及安裝。未操作手機，未宣告 Founder 接受。

```sh
python tests/android-a/browser_corrections.py --binary "$B" --evidence-dir "$O/corrections"
python "$E/contrast.py" --binary "$B" --evidence-dir "$O/contrast"
```

## Windows canonical

[Actions 50651449530／1](https://github.com/mattlin715/life-os/actions/runs/50651449530/job/156293699926) · [輸出摘要與來源快照](windows.json) · [原始工具](../../../windows-cloud/execute.py)

標準 windows-2022 x64，contents read。由固定產品 SHA 加正式 14 重建，依既有流程執行 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`，exit 0，post 0。Node 各組 100、31、1、3、9、11、11、21。Vitest 620。Rust 預設 274、12、8，v4 拒絕 33，desktop 10，Founder 啟動 10、執行期 8。型別、前端建置、Rust check、相容檢查、空白、編碼、秘密檔、連結與 Constitution 檢查均完成。尚無人工驗收。

安裝依賴前、命令前與命令後三次來源快照相同，也與重新取得的產品和正式 checkout 相符。160 commits、3,089 objects、1,271 個獨立檔案，清單 SHA-256 `cbce1314a16f60f12c078d682344617a84ac1de020b0a603bd4078b1a13d6b86`。工作樹摘要 `26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e` 需與產品 HEAD 配對。

以 [decode.py](../../../windows-cloud/decode.py) 逐段檢查下載的 job log，解壓、核對長度與 SHA-256，stdout 218,655 bytes，stderr 22,047 bytes。若另有下載的完整單一 job 純文字記錄，可用 `python windows-cloud/decode.py JOB_LOG NEW_DIRECTORY` 重算並比對 windows.json。正式 14 到 15 僅事件與狀態改變，報告相同。第 15 筆事件 SHA-256 `f957b7c715a89cde85d7342fd6d05b7bf97a2cf2ff30b1748a965be1b77feb0c`。
