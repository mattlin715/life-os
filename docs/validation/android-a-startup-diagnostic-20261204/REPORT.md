# Android A 儲存啟動診斷更新（2026-12-04）

狀態：診斷候選，**尚未修復或證明手機儲存可用，P0 仍失敗／未解**。本次 UI 診斷不能代替 Android IPC、原生准入、裝置旅程或成果接受。

起點 `19b1c5cec0a9ad9ef1585ef774e312bec6ff7280`；追加於 `codex/a-android-synthetic-candidate`。來源為包含本文件的 commit，`SOURCE_HASHES.json` 綁定本輪修改／新增來源，`APK_BUILD_SOURCE_HASHES.json`、`ASSET_SOURCE_HASHES.json`、`COMPILED_ASSET_BYTE_BINDING.json` 綁定實際建包輸入與內嵌 bytes。依起點中 [Founder 既有授權](../android-a-offline-startup-20261204/AUTHORIZATION.txt) 處理，不新增產品範圍或權限。

## 裝置觀察與 v15 邊界

Founder 在 Zenfone 10 的對話截圖顯示「離線・合成資料練習版」介面，以及「無法開啟儲存，原資料已保留。請保留畫面供檢查，不要清除 App 資料。」；並回報導覽按鈕沒有反應。原始圖片存在本對話，未取得可保存的本地原圖 bytes、logcat 或手機端 APK hash，缺件不補造。`DEVICE_OBSERVATION.md` 是文字觀察記錄，並非原圖或原生 log。

可確認離線 renderer 已載入；該訊息是 `store.ready()` catch-all，不能據此確認 native handler 已進入、SQLite 是否曾開啟、資料已完整保存或哪項准入檢查拒絕。原程式丟棄錯誤內容；ready=false 時路由頁面不顯示，但導覽仍可點，導致「沒有反應」的體驗。

目前交付一直是核定的最小、離線、合成 Android A 流程，不是完整 v15 HTML 介面或全產品功能；完整 v15 尚未整合，A 專屬問答 adapter 等原欠項不變。即使範圍較小，其最小旅程仍應可操作；這次儲存失敗是缺陷，不能用「還沒做完整 UI」視為正常或接受。

## 本輪修正與尚待定位

- `view.ts`：僅將原有有界原生 code 識別字顯示給使用者；任意 IPC 訊息、路徑、SQL 或其他內容一律顯示 `startup_error_unclassified`，不記錄／傳送隱私內容，不重試。
- `AndroidAApp.tsx`：啟動拒絕時保留可抄錄的錯誤代碼，顯示「操作已暫停」；儲存未就緒時停用 header／導覽，成功 ready 後恢復。刪除原 catch-all 中未經獨立核對的「原資料已保留」斷言。
- `view.test.ts`：26 項 A 前端回歸中新增 2 項 code／隱私遮蔽測例（view 共 4、flow 16、draft 6）。
- `browser_startup.py`：真實頁面 3 例：原生 code／拒絕時停用；任意路徑錯誤不洩漏；延遲 ready 前停用、成功後「回看／我的理解」可導覽。確認 storage_status 只呼叫一次，沒有 mutation 或重送。
- Android config：版本名 0.3.2／版本碼 3；同 package、同簽章更新。開發文件同步目前狀態。

**沒有改動 Rust／IPC handler／准入／schema／交易／恢復／capability／lockfiles。** 不 canonicalize 路徑、不放過 symlink／permission／sidecar gate、不重建資料庫、不清資料。`a_root_path_preserved` 在回歸中只是合成輸入，尚不是手機實際取得的代碼。IPC、路徑、檔案權限等仍是待查候選原因，不宣稱已確診。若後續確證需要變更信任模型或契約，停止該路徑提出明確決策。

## 實際命令與結果

完整 argv／exits／原始輸出見 `commands.jsonl`、`RESULTS.json`、`logs/`。

| 項目 | 命中／實際結果 |
| --- | --- |
| 原版 renderer 的新增 browser 反例 | 第 1 例缺錯誤代碼，exit 1；DOM／截圖保存 |
| A 前端 unit suites | 26 tests，exit 0；未重跑已通過的這組 |
| TypeScript／Vite build | 完整鏡像補齊後分別 0／0；106 modules |
| 修正版 browser | 3 cases，exit 0；sandbox 啟用，合成 startup transport，非 Android IPC |
| 非 test ARM64 A 編譯 | 0；離線 compile-time 守衛保留；只重新嵌入新 assets／版本 |
| 編譯 assets 核對 | 4 JS/CSS 精確 SHA-256；HTML 正確新入口；0 |
| native staging | 僅移除除錯資訊；全部 ELF allocated sections／dynsym／dynstr 不變；0 |
| Gradle | 58 tasks executed，exit 0 |
| APK inspection | 4 個 SDK 檢查均 0，16 項 assertions 成立 |
| 來源／控制面／Drive 回讀 | 0；詳保全記錄 |

環境／調度失敗全部保留：初始隔離鏡像漏帶 TypeScript 引用的既有 JSON fixtures，tsc exit 2；只補原 fixtures 後 tsc 0，Vite 因漏 root index.html exit 1；補原 index/public 後 Vite 0。沒有修改型別設定、測試、features 或 lockfile 求通過。前端未建好時提前呼叫 native wrapper 因缺 assets manifest exit 1（Cargo 未跑）；提前 browser 為 HTTP 404／exit 1。APK 組包尚未結束時曾提前 inspection，wrapper exit 1；該次四個 SDK 子程序 stdout/stderr 留在當次記憶體，未完整落盤，不能補稱已保存；原 traceback log 保留。組包完成後才以新標籤執行完整 inspection 並保存實際四份原始結果。這些調度錯誤與產品失敗分列，不改寫成 PASS。

沒有重跑已結案治理、v5、native 業務 host 或原型走讀。Windows canonical 與 legacy unknown-journal recovery 維持 not_run。Linux browser 注入 transport 僅測 renderer，沒有被打包進 APK，不能證明 Android 原生准入。

## 新 APK 與受限制交付

- `LifeOS-Android-A-0.3.2-vc3-diagnostic-c0703d2a438e.apk`，34,191,654 bytes。
- SHA-256：`c0703d2a438e54e5dd1bcf88dfb22bfe1f266d9df36e2385fe2da9e7888ecd16`。
- `com.lifeos.review.v15.a`；versionCode 3，versionName 0.3.2；ARM64，min 24／target 36。
- 憑證 SHA-256：`29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`，與版本 1／2 相同。
- 無 INTERNET、FileProvider 或 cleartext；backup disabled。未剝除 native 原件保留於外部工作目錄；最終 staged library SHA `44ec8ea13ee5dd846b8f50381ee6f667490e47b99a01d290984dfe7c5d0dae8f` 與 APK 內精確一致。
- [直接 APK](https://drive.google.com/file/d/19xiZ1Oj9woiM0waNzMYQj1Aug0Y-WWFv/view?usp=drivesdk)
- [SHA-256 校驗文字檔](https://drive.google.com/file/d/1Pv8vpbqfNZHhEZM3b1yfHRpaAf4L9Goo/view?usp=drivesdk)

精確資料夾 `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`、連線 `a7152001@gmail.com`，保持 restricted owner-only。兩份檔案的 size／parent／SHA-256／MD5 回讀均與本地相符；未變更分享設定。沒有下載回算整個 APK：本檔仍超過 workspace downloader 的 32 MiB 上限；provider checksum 比對不冒充完整回下載驗證。

Founder 可同 package／同簽章保留資料更新。請回傳新訊息中的代碼或畫面，再繼續定位；本輪沒有操作手機。若要求卸載、清資料、降版、改簽章或擴權，保全停止。沒有把啟動畫面、Linux 測試或建包成功記成裝置 P0／旅程 PASS。

## 保全與停止位置

正式 checkout `/workspace/r3-governance-source` 仍是 HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`、implementation／sequence 23；1,185 個既有檔案、index、git status、R3 archive／receipts 與兩版既有 APK 均核對未變。完整原始清單沿用固定起點 commit 的 `docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json`，SHA-256 `01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c`；本輪 `evidence/PRESERVATION.json` 保存實際重算結果。

候選 branch 的基準 R3 控制面不是活動 implementation／23。本輪只修改候選來源及證據，未回填活動 checkout，未操作 workflow、completed、ADR、merge 或 release。停止於診斷版已交付、等待手機實際錯誤代碼；根因與可操作最小旅程尚未完成。
