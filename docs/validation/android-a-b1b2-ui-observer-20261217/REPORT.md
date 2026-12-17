# 0.3.11 / r10 裝置結果

Zenfone 10、Android API 35、ARM64、user 0。執行來源為 `07deeaf370f52ebe331b0de929b212748b0dcdea`。控制器核對更新前後 APK、UID、檔案身分與更新後啟動前的保全資料。主 App 為 0.3.11 vc12，APK SHA-256 `108140f8a9588a9c43291776943b02201b508ce56b746e6204cf104e02fd97ba`。runner r10 SHA-256 `48ef681814863b7aec0567ebedb5738d3344cf71272d73224abfaecf378d089e`。隔離 Platform Proof r8 保持原包。

- **B1-01 PASS**。根頁 Back 實際經 `onPause → onStop → onResume`，返回同一 Activity。編輯中 Home／返回保留草稿，Back 回到前頁後可繼續同一份草稿，並可明確放下。根頁 Back 前後快照三檔的身分和 hashes 相符。
- **A-E1 部分命中**。第一筆合成片刻的保存已提交且讀回。失敗 DOM 顯示該片刻及「已讀回保存結果」。原始 ledger 為空。兩份 DB 快照的只讀列差異確認新增一筆片刻、第一版精確來源和一筆對應 `committed` receipt。所有先前列、schema、原鎖與 fresh 初始化 receipt 保持。重建出的 ID／revision／op_id 另外列在 [ANALYSIS.json](ANALYSIS.json)，原 ledger 原樣保存。
- **整組 UI FAIL，1／9**。ADB exit 0，instrumentation code 0，bundle status FAIL。A-E1 後續理解及修訂未達，其餘七組無結果。PID 10488 的保存失敗截點無 `onDestroy`，本次擷取未出現該 PID 的 mutex fatal。UID log 內的舊 PID 25729／31329 錯誤保留。當次 PID 的 exit-info 記為 USER REQUESTED／FORCE STOP，資料不足以確定發起者或推論其他場景的 teardown 行為。

r10 嘗試對 `window.__TAURI_INTERNALS__.invoke` 指派包裝函式。Cargo.lock 綁定的 Tauri 2.11.5 定義此屬性為不可寫、不可重新設定。非嚴格模式下的指派靜默失效，r10 仍回報已安裝，且 `saveUi` 同時等待由此觀測器填入的 effects 與編輯頁離開，因前者缺失而逾時。原始 UI 與 DB 證據均支持一次已提交寫入。第一次保存以外的修改、刪除和結案未進入腳本。

本次候選來源補上掛載後的身分核對。唯讀或無法驗證的入口會在第一個測試操作之前報錯，不建立空觀測器。用鎖定封裝的原 `core.js` 執行同一舊 runner 觀測片段，保留其 exit 1、假成功與零觀測。修正後唯讀案例確認零測試呼叫，另用可寫測試替身命中正常觀測，2 項 exit 0。Java 使用 JDK 21.0.13.1 及 SDK 36 編譯 exit 0。這個修正的範圍是阻止誤測。正式 0.3.11 本身的 transport 仍為唯讀，現有 r10 APK 也不含修正。

續接前應採已核定的有界診斷路徑。先驗證診斷入口可透過 `AndroidAApp` 的既有 `store` 參數，包裝既有 AClient 呼叫及回覆，並保留正式 client／IPC／native handler。先用非寫入呼叫實測觀測收到同一筆回覆，再允許新合成 ID。屆時須核對現場 bytes 和本次最後快照，將已確認提交的合成片刻及 receipt 納入保全，餘下案例用明確的新 fixture，禁止重送本次已提交 mutation。診斷 build、對應裝置回歸及所有剩餘 UI 組目前待驗。

原生 15 組保留，這次命中 0 組原生測例。正式 Android 結果接受仍待補證。Windows canonical、Pixel 7、舊 unknown-journal recovery、跨平台斷電，以及 A 專屬離線問答 adapter 和 B 真實 AI 維持各自原有狀態。
