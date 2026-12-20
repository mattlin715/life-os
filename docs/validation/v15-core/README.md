# Life OS v15 Android Core Experience

**完整產品候選待獨立審閱與 Founder 體驗。** 新任務留在 validation／10，正式 Windows PASS，人工驗收 not_run。先讀[實際產品畫面、UX-01–09 與手機走查](JOURNEYS.md)，再看[原型 W1–11 與 V01–15 對照](PROTOTYPE.md)。

## 從哪裡接手

| 用途 | 固定 Git 來源與位置 |
| --- | --- |
| 已結案 A 和新基準 | [8d67079439fcb5ba8fb7e4739142b8a38395ec13](https://github.com/mattlin715/life-os/tree/8d67079439fcb5ba8fb7e4739142b8a38395ec13/.ai/workflow)，codex/v15-android-core-baseline |
| 本次產品、測試與 APK 輸入 | [c13bcecc63c9cad0e617d7241debc0bdd82a6e0a](https://github.com/mattlin715/life-os/tree/c13bcecc63c9cad0e617d7241debc0bdd82a6e0a)，codex/v15-android-core-experience。比基準多一個工程提交，根目錄流程快照為 7。 |
| Windows 素材與執行 | [f721970cb61c1fb405db38873e28c825de972fd9](https://github.com/mattlin715/life-os/tree/f721970cb61c1fb405db38873e28c825de972fd9/windows-cloud)，codex/v15-android-core-verification，含[正式 9](../../../windows-cloud/formal/9)及全樹 pins。 |
| 驗證完成後交接 | 本索引所在的證據提交，取[正式 10](../../../windows-cloud/formal/10)的三份原件覆於產品 HEAD。[狀態](../../../windows-cloud/formal/10/WORKFLOW_STATE.json) · [事件](../../../windows-cloud/formal/10/EVENTS.jsonl) · [工程報告](../../../windows-cloud/formal/10/ENGINEERING_REPORT.md) |

正式 checkout 的 HEAD 必須維持在產品提交。把正式紀錄直接 commit 回產品分支會改變 HEAD，使已執行的驗證失去新鮮度。請勿以驗證分支根目錄的流程快照接手。此處保留實際 CLI 原件與明確的重建路徑。不要在新舊兩處同時寫入正式狀態。

### 只讀交接重建

在此證據提交的全新 checkout 根目錄，使用 Node 24.18.0、Python 3 與 Git。目標不存在才可建立。腳本取得固定公開 SHA，驗證完整歷史並以獨立檔案還原三份原件。預設為 9，明確指定 10 才是最新狀態。

```sh
python windows-cloud/reconstruct.py ../core-review 10
python docs/validation/v15-core/check-handoff.py ../core-review
python windows-cloud/reconstruct.py ../canonical-input 9
node windows-cloud/check.mjs ../canonical-input
```

目前為 v15-android-core-experience，review cycle 0/3，工程報告 completed_with_follow_up，沒有 recovery 或新的核定事件。末事件 SHA-256 為 `18e1b9f26c7327c87ae5e412086ec45ec9faba9542365d8f38e466a0984006de`。工作樹摘要 `26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e` 需與產品 HEAD 配對。9 到 10 只變更事件與狀態，報告相同。工程報告記錄當時待驗的項目，本索引補上實際結果。

## APK 與風險

- 已交付受限制的 Life OS APK 原資料夾。檔名為 `LifeOS-v15-A-0.3.16-vc17-arm64-bd1213b45fe9.apk`，34,374,326 bytes。回讀雲端件的 owner-only、父目錄、大小及 SHA-256 均符合。未在公開 Git 放入帳號、受限連結、金鑰或 APK。
- SHA-256 為 `bd1213b45fe9273a0854172c7a768915d337ff52bdd7fcad0da11341ebc89b3d`。com.lifeos.review.v15.a，0.3.16／17，ARM64，min 24，target 36，debug、v2 簽章。合成測試專用。
- 新憑證 SHA-256 為 `e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e`。舊 vc16 為 `29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`。**無法原地更新**。保留舊機資料。使用另一台整機未安裝同套件的授權 ARM64 測試機，或交由原簽章持有人重建後重新驗證。
- [檢查明細](apk.json) · [檢查程式](inspect.mjs) · [重建步驟](build.sh)。只請求套件自己的動態接收器權限，無 INTERNET、FileProvider、instrumentation 或真實模型。AndroidX Startup provider 未匯出，ProfileInstallReceiver 受 DUMP 保護。allowBackup 與 cleartext 關閉，adjustResize 已合併。限定 main／Android 的空權限 capability 與既有固定 IPC，無任意 SQL 或路徑。無診斷 feature。ELF LOAD 對齊 0x4000，zipalign -c -P 16 4 與 apksigner verify 均 exit 0。
- APK 的唯一原生庫和 staged .so 位元相同。從 .so 確認命中的 Brotli 資料解開後，單一 HTML、兩份 JS、兩份 CSS 逐一與正式 dist 相同。WebView 實際離線開啟待測。

在還原的 core-review 根目錄，用本目錄的 build.sh 加上一個未存在的外部輸出路徑。Linux x86_64、JDK 21、已設定 JAVA_HOME、ANDROID_HOME、NDK_HOME、Rust／Cargo 1.96.1 與 aarch64-linux-android、Node 24.18.0、pnpm 11.10.0、SDK 36、build-tools 36.0.0、NDK 30.0.16248370、Gradle 8.14.3、AGP 8.11.0、Kotlin 1.9.25。請使用隔離的非正式簽章環境。腳本整理了實際分段執行的命令，已檢查 shell 語法，未另做一次全新端到端重建。簽章與建置環境可使重建 APK 的雜湊不同。

## 這次測了什麼

[命中項目與結果](checks.json) · [Windows 的命令、環境、來源和串流摘要](windows.json) · [Actions 50543147610／1](https://github.com/mattlin715/life-os/actions/runs/50543147610/job/155955314568)

| 層次 | 實際執行與結果 |
| --- | --- |
| Linux 前端 | pnpm exec tsc --noEmit、pnpm run build:android:a:web、pnpm run test:run，最終各 exit 0。64 檔 617 項。python tests/android-a/test_packaging.py 共 3 項 exit 0。 |
| Linux 原生 | 在隔離測試 crate 執行 cargo test --locked --lib a_f1_host -- --test-threads=2。最終測試執行檔再次以 a_f1_host --test-threads=2 執行，exit 0，102 通過、5 個 helper 忽略、171 filtered。包括精確讀取、0／32／33、全部移除、預覽漂移、拒絕、交易失敗、容量、重啟及鎖。 |
| Chromium | browser_back.py 4、browser_startup.py 3、browser_native.py 13、browser_delayed_save.py 7，另有 browser_month.py 和本目錄的 boundaries.py 空白與跨月兩條路徑，最終各 exit 0。測試接線只存在於測試瀏覽器。 |
| Android | 同產品來源的 web build、鎖定 Cargo Android A 單 feature 與 Gradle :app:assembleDebug 各成功。最終 58 個 Gradle 任務，執行 23，已更新 35。[靜態及嵌入驗證](inspect.mjs) exit 0。 |
| Windows | 原命令 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`。標準 windows-2022，contents read，exit 0、post 0。Node 各組 100、31、1、3、9、11、11、21，Vitest 617。Rust 預設 274＋12＋8，v4 33，desktop 10，Founder 10 和 8。不同組有重疊，不加總成獨立案例。型別、建置、功能檢查、文字、秘密檔、連結和 Constitution 檢查完成。 |
| Android 實機及人工 | 無已授權連線或原簽章。Zenfone 10、Pixel 7、實際 Android IPC、TalkBack、鍵盤、背景與冷啟動皆未驗收。未操作手機，也未將舊版實機或手動結果移用。 |

Windows runner 從公開來源重建原 HEAD 的完整歷史。前後三次快照相同，159 commits、3,068 objects、1,267 個獨立實體。取回工作記錄，使用 windows-cloud/decode.py 檢查分段順序、解壓長度及 SHA-256。stdout 218,388 bytes，stderr 22,049 bytes。全套保留精簡摘要，不重複發布大型 logs。

### 重跑 Linux 旅程

隔離環境欠缺 WebKitGTK 4.1 開發檔。使用[測試限定重建步驟](host.sh)從產品樹複製相同的 A 原生程式碼、schema 與 fixtures，引入鎖定 Tauri 2.11.5 的 async_runtime.rs 正文及最小 JoinError 轉接，排除無關的 Android Reflection 測試模組。測試 crate 較小，補有 tokio full 依賴 signal-hook-registry 1.4.9，鎖檔有獨立校驗。已比對重建出的 src 與鎖檔。這層不代表 Linux 完整 Tauri 或 Android IPC。原始碼樹及 Windows verifier 無此替換。

從 core-review 執行，E 指向本目錄的絕對路徑。使用已備妥快取的 Cargo、Python Playwright 及有沙箱的 Chromium。先安裝凍結的前端依賴，建好 web，另在 127.0.0.1:4217 服務 dist。以下 B 是測試執行檔，O 是本次新建的外部測試輸出目錄，T 是已核對的 tauri-2.11.5 crate 路徑。

```sh
pnpm install --frozen-lockfile
pnpm run build:android:a:web
bash "$E/host.sh" "$O/host" "$T"
B=$(find "$O/host/target/debug/deps" -maxdepth 1 -name 'life_os-*' -type f -executable -print -quit)
python -c 'import json,sys; print(json.dumps([sys.argv[1],"p3_browser_native_fixture","--ignored","--nocapture"]))' "$B" >"$O/native.json"
U=http://127.0.0.1:4217
python tests/android-a/browser_back.py --dist dist --activity src-tauri/android-a/MainActivity.kt --evidence-dir "$O/back"
python tests/android-a/browser_startup.py --base-url "$U" --evidence-dir "$O/start"
for suite in native delayed_save; do
  python "tests/android-a/browser_$suite.py" --base-url "$U" --native-command "$O/native.json" --evidence-dir "$O/$suite"
done
python tests/android-a/browser_month.py --binary "$B" --evidence-dir "$O/month"
python "$E/boundaries.py" --binary "$B" --evidence-dir "$O/empty"
python "$E/boundaries.py" --binary "$B" --evidence-dir "$O/more" --month
```

### 失敗與修正

- 初次 Linux Vitest 的 generationSnapshot.test.ts 在修訂時失敗，616/617，exit 1。既有記憶體 store 時間精度為毫秒，過快更新可能相同。未修改該路徑。後續兩次全套及 Windows 均通過，仍有時序風險。
- 初版跨月 fixture 同時刻進行刪除，原生時間前進檢查拒絕。改用較晚合成時間。輸入框和提醒欄位名稱混入原文，分離正文標示並固定提醒的可存取名稱。窄版輸入焦點置中，另驗保存列不與輸入框重疊。返回捲動比對改在 Playwright 完成點擊前定位後量測。
- Linux 上未提交的檔案觸發 Founder package 變動保護，另四個案例缺 Windows PowerShell。保留 gate。以完整已提交產品和正式紀錄重建，來源契約通過，Windows 31 項通過。
- 補入鏡像遺漏的 workspace 設定及測試 fixtures。Gradle 取得依賴時改用環境指定代理。原先只有 JRE，javac 缺失使組裝失敗，隔離補齊 Debian OpenJDK 21.0.13 相符的編譯器後成功。實際建置重用隔離 scaffold 和快取，最終複製後比對產品來源、dist、原生庫與 APK。未改 verifier 或 schema。

## 上一個任務與後續

舊任務從 [0e9b40503fd455947627c8b46b8f1579204b3995](https://github.com/mattlin715/life-os/tree/0e9b40503fd455947627c8b46b8f1579204b3995/docs/validation/windows-canonical-cloud) 的正式 35 還原。原 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f，digest a0d535f01c3cd201e604ad86c420ff29237cb0c49ae1201b89a8c1d9a0d27679。核對 264 個 Windows 證據項、1,246 檔、157 commits、2,871 objects 及 17 份受保護 R3 材料。既有 50495564430／1 保留，未重登。

- [A-F1 封存](../../../.ai/workflow/HISTORY/a-f1-host-feasibility-20261128) 含 Theory Alignment、Sprint Report 與 completed／39，cycle 2/3，人工 not_run。末事件 420ffdb9a8b4d9de5a57d23c053b42e91735030def31b54db92ea18a62c05c90。ARCHIVE_MANIFEST.json 的 SHA-256 為 394952657fb8507d68d343a277541e67a58a44f74df1fd9e88c9f2eba15b8b2d，10/10 符合。
- [官方 archive receipt](../../../.ai/workflow/.governance-receipts/93e73a0f-8914-471e-b75e-b7fd83128f7f/operation.json) 的 SHA-256 為 28ef988d684774f7d071a19b687113696eaaa7bb8b1c61a07e80e153249e6f1d。基準從 Git 重新取得，fsck、validate 與 status 核對 idle／0、事件空白。基準對 11cf43bbf6b0b44b0fba7f779ff979f84b681fbb 的 src、src-tauri、scripts 差異限於 7 個驗證或封裝工具檔和生成的能力清單，另有交接文件與流程歷史。
- 下一步先做獨立產品審閱與實機合成體驗。後續 B 建議從單片刻、明示本次內容、一次提問、本人反駁與保留未知開始。現有 A 未提供離線問答 adapter。B 需要獨立定義最小資料投影、即時同意、撤回、修訂失效、回覆隔離與刪除，先以受控替身驗證，另取得真實模型授權。保持 M2-D／036 STOP、R3 未核定與 ADR-0013 狀態。
