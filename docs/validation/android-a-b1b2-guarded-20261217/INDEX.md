# Android A 剩餘八組 UI 補證交接

基準為 [74bb89d4c0c3a1a6ec5d668c8941fd73e6358fab](https://github.com/mattlin715/life-os/tree/74bb89d4c0c3a1a6ec5d668c8941fd73e6358fab)。Zenfone 10 原有 UI 結果為 0.3.11／r10 的 B1-01 通過，整組原始狀態 FAIL，1／9。原生 15 組各依原始版本保存。這次新 APK 的實機結果均待取得。

- [三包身分與 SHA-256](APK_BINDING.json) · [受限制 Drive 上傳核對](drive.json) · [程式與測試來源](SOURCE_HASHES.json)
- [原始失敗、空 ledger 與離線核對](../android-a-b1b2-ui-observer-20261217/INDEX.md) · [原生補證與前次 UI](../android-a-b1b2-ui-back-20261216/INDEX.md)
- [診斷版入口差異](diagnostic/main.tsx.diff) · [診斷版編譯資產](diagnostic/evidence/embedded.json) · [正常版編譯資產](normal/evidence/embedded.json)
- [診斷版 APK 檢查](diagnostic/evidence/APK_INSPECTION.json) · [正常版 APK 檢查](normal/evidence/APK_INSPECTION.json) · [runner 原始建置紀錄](runner/)
- [測試觀測接線](../../../tests/android-a-platform/diagnostic.ts) · [Windows 控制器](../../../tests/android-a-platform/windows/Resume-Guarded.ps1) · [控制器模擬結果](controller/RESULTS.json)
- [拒絕測例實際輸出](diagnostic/logs/guard.stdout) · [瀏覽器實際輸出](diagnostic/logs/browser.stdout) · [主機命令與 exits](diagnostic/logs/) · [正常版建置](normal/logs/)
- [正式工作樹保全](PRESERVATION.json) · [逐檔 hashes](FILE_HASHES.json)

## 版本及保全

控制器只接受既有 0.3.11 vc12、Proof r8、runner r10 及指定 Zenfone 10。保護上次 failure-profile 的 DB SHA-256 `7301b96960bd37d4300476090abc70d0d2a2329889b5ea4545c593bb9979ce0f`、原鎖、fresh receipt、三筆操作及其來源身分。原始 ZIP SHA-256 `7913434cd36a474638232e6bd623af8e3688d7ddce74c08f98ddde28415e2974`。本批使用全新 run，保留上次唯一已提交片刻，禁止重送。更新前、靜止時、更新後、首筆新操作前均核對。發現漂移時保全停止。

診斷 0.3.12 vc13 只在建置副本加入 store 注入、diagnostic.ts 和版本差異。測試 RPC 與畫面共用 AClient，沿用原 client、Tauri IPC、Rust handler 和交易。每次建立 Activity 都要核對唯讀狀態、原三筆 receipt 及本批 ledger 的原生讀回。重建前撤銷寫入資格，最後一次重建僅讀。新 handle 綁定輸入，使用一次，確認結案限定到已登記且經核對的 terminal op。腳本不直接呼叫底層 invoke。失敗及結果未知保留裝置與證據。

正常 0.3.13 vc14 預先從獨立乾淨副本建置。輸入差異只有版本設定。五份前端資產逐檔等同正常 0.3.11。實際 APK 中的 ARM64 函式庫與建置檔相符，編譯依賴的資產 bytes 逐一核對，診斷模組 payload 缺席。兩版各自記錄 build sources、編譯資產、manifest、簽章、原始 logs 與 exits。建置空間回收記錄見 cache.json 與各版 evidence 內的 packaging-cache、symbol-custody。正常版待裝置回傳及資料比對後再交付更新。

## 裝置判準

| 組別 | 必要觀察 |
|---|---|
| B1-01 | 保留 0.3.11／r10 真實背景往返、Back 與草稿觀察 |
| A-E1 | 新片刻、無標題理解、首版精確來源、修訂後仍能讀原版 |
| B1-02 | 不同 Activity、實際銷毀與建立、唯讀核對後讀回 |
| A-E2 | 返回保留意圖、單獨保存、連回精確版本、明確修訂才增加來源 |
| B1-03-05 | 原生已提交、暫扣回覆、編輯鎖定、背景與 Back、僅一次提交 |
| B1-03-recreate | 保存回覆暫扣時重建、查回 committed receipt 與原內容 |
| B1-06 | 結案前拒絕、已提交後丟失回覆、待確認、查回 not_found、正文仍在 |
| B1-06-recreate | 結案回覆暫扣時重建、確認 receipt 已移除及保存結果仍可讀 |
| A-E4-A-E5 | 更正不重綁、過期預覽拒絕與 not_applied 對帳、取消、刪除、全 removed 修訂、刪除理解與重建讀回 |

只執行表內後八項，runner 核對名稱、順序與數量，控制器要求八項及成功碼。結果仍須比對 ZIP、原始 timeline、操作清單、UI、DB、既有列與檔案身分。各 APK 按實際命中分列。

## 主機結果與邊界

Node 24.18.0 針對已編譯診斷模組執行 35 次拒絕，每次額外寫入 0。對照呼叫為 begin、submit、ack 各一次。Chromium 使用真實 React 畫面和唯讀 invoke 屬性加測試替身，驗證接線前拒絕、暫扣、結案拒絕與回覆遺失，以及正常版無 bridge。Linux PowerShell 7.4.13 的 20 項模擬案例通過，其他目標命令 0。各外層 exit 0。保留 Java、Gradle、SDK 及 Rust 警告與本機靜態服務 favicon 404。

Windows canonical、Pixel 7、舊 unknown-journal recovery、斷電耐久性各自未驗。A 離線問答 adapter 欠項與 B 真實 AI 分列。正式 implementation／23，接受、ADR、workflow 終態另行處理。
