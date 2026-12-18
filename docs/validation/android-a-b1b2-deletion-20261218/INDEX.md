# Android A 裝置補證與刪除案例續測

Zenfone 10／API 35／ARM64，來源父版 [f9443b64f993ac13033b3e263dae5292bb24eb34](https://github.com/mattlin715/life-os/commit/f9443b64f993ac13033b3e263dae5292bb24eb34)。本目錄所在 commit 綁定下一批程式及建包。正式工作區維持 implementation／23，候選 branch 不代表正式控制面。

## 裝置實測

| APK | 已觀察 | 判定 |
| --- | --- | --- |
| 0.3.11／r10 | B1-01 | 沿用 [既有紀錄](../android-a-b1b2-ui-observer-20261217/ANALYSIS.json)。當時原始 ledger 為空，離線確認的片刻和 receipt 繼續受保護。 |
| 0.3.12／r11 | A-E1、B1-02、A-E2、B1-03-05、B1-03-recreate、B1-06、B1-06-recreate | [7 組逐項通過](device/ui/UI_SUITE.json)。初次及三次真實 Activity 重建共四次只讀握手。 |
| 0.3.12／r11 | A-E4-A-E5 | [整批 FAIL](device/062-candidate-ui-instrumentation-once.stdout)，ADB exit 0，instrumentation code 0。兩來源移除後修訂已提交。未到刪除理解與最後重建。 |
| 0.3.14／r12 | 僅 A-E4-A-E5 及標題差異回歸 | 裝置待執行。 |
| 0.3.15／vc16 | 正常候選 | 已建包，未發布到手機。診斷核對完成後再單獨保留資料更新。 |

先前的原生 15 組未重跑。各版結果分列，不合稱任一 APK 已完成九組。

## 失敗與原始資料

- ZIP SHA-256 為 `c9448cf4e9cd390abebe4e1a2a80f0000c628da460d6f7e57e897e08f4a331e0`。校驗檔一致。[ZIP 內檔案摘要](device/FILE_HASHES.json) 272 筆與 [TAR 逐檔摘要](device/TAR_MANIFEST.json) 105 筆。保留原始 ZIP，資料庫、畫面 PNG、裝置識別及完整系統日誌留在非公開位置。公開 [命令與 exits](device/DEIDENTIFIED_COMMANDS.json) 遮蔽序號及本地專案根路徑，原始命令摘要可對照。公開的合成 DOM、事件及最終 ledger 保留原始 bytes。
- [STOP](device/STOP.json)、[程序事件](device/ui/CHECKPOINTS.jsonl)、[失敗 DOM](device/ui/failure.dom.html)、[保存回覆](device/ui/failure.events.json)、[離線檢查程式](device/analyze.py)、[實際結果](diagnostic/logs/analysis.stdout)。分析使用原 ZIP 的記憶體副本，核對 7 份快照的 quick_check、外鍵、身分和 29 張表全部既有列。原有結果均保留。未取得最後一次退出後靜止快照，下一批先核對現場 bytes。
- Java 最後同步 11 筆後，第二次刪除和全 removed 修訂各產生一筆，下一次同步為 13。畫面、ledger 和 DB 均確認第 5 版。共 13 個不同成功 op，2 筆結案，另一次 stale 拒絕留下 not_applied，連同原來 3 筆共 15 筆。最後快照 DB SHA-256 為 `3af3438644aa048ebdc09d56e45852c989411a8a71cada1f0887f83c72f81f74`。測試端漏同步造成計數誤判，保留失敗且不重送。
- [結案畫面](device/ui/03-terminal.dom.html) 有兩個空白標題。原生既有 committed_superseded 回傳值補上型別及「已保存，之後已有新版」文字，保留先前標籤。未修改 IPC 呼叫、原生 handler、資料或恢復邏輯。

## 新批次與回歸

- [來源與 APK](BINDINGS.json)、[Drive 核對](DRIVE.json)、[正式工作區保全](PRESERVATION.json)、[交付檔案摘要](SHA256SUMS)。受限制 Drive 僅提供本次診斷 APK、runner 及各自校驗檔。以伺服器 SHA-256、大小、父目錄和 owner-only 權限核對，未做下載回核。
- [診斷](diagnostic/evidence/APK_INSPECTION.json)、[測試 runner](runner/logs/)、[正常](normal/evidence/APK_INSPECTION.json) 各自保存建置命令、manifest、簽章及檢查。正常鏡像相對本版程式只改封裝版本，驗證[實際嵌入的前端](normal/evidence/verified_assets.json)及無診斷橋。0.3.13 預備包未用於裝置，後續以更高版本取代。舊包及失敗紀錄保留。
- [控制器](../../../tests/android-a-platform/windows/Resume-Guarded.ps1) 僅接受既定裝置、主程式 0.3.12、proof r8、runner r11、預期 UID、原始鎖／DB／fresh receipt。僅同簽升級主程式和 runner。建立全新 ID，只執行最後一組。先讀回 15 筆原狀態並檢查四個舊版本標題。初始化及重建先握手，只有本次建立的 ID 與 handle 可供寫入。最後重建為只讀。任一保全、命中或結果不明即停止，禁止重放。成功後仍須離線核對前後資料與正常版更新。
- [計數測試](diagnostic/logs/delta2.stdout) 以實際新舊 Java 方法和模擬 renderer 重現 11→13，逐次同步後接受單筆，拒絕零筆、重複、雙筆、錯 kind、錯 ID。[85 次拒絕](diagnostic/logs/guard.stdout) 均未增加測試 client 寫入。[16 項 flow](diagnostic/logs/flow.stdout)、[雙版本瀏覽器](diagnostic/logs/browser.stdout)、TypeScript 及[控制器 20 項模擬](controller/RESULTS.json) 通過。baseline.json 時間為 host fixture，裝置比對依實際 op、kind、狀態、ID 與 revision。
- [前端修正前失敗](diagnostic/logs/before-label.stderr) 為舊正常預備包套用新 fixture。有四筆 superseded 無標題。建包前兩次 runner 入口缺工作目錄及 logs 子目錄，補齊後 runner3 成功。首次 delta 測試替身漏處理詳情頁選擇器，補齊後 delta2 通過。原始退出碼和日誌均在 [logs](diagnostic/logs/)。
- 保留歷史 unknown-journal recovery not_run、0.3.9 停止前配對快照缺件、Windows canonical 與 Pixel 7 未驗。A 離線問答 adapter 為相容性欠項，B 真實 AI 不在範圍。未推進 workflow，未接受 ADR 或宣告完成。
