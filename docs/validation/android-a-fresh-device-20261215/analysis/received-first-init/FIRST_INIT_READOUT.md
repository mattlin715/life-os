# 0.3.9 首次初始化：已收證據結算

本報告為既有上傳 bytes 的離線唯讀分析，不重跑裝置操作或測試。

候選：3b4e90edce9ed9af635f5d65feb7f803a4c4fef2。
固定 APK SHA-256：14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca。
上傳 ZIP SHA-256：e67f9090948e32e091bf1198a91e020aa83831da0db2e51fa73dab0642d32ee6。
詳細結果：FIRST_INIT_ANALYSIS.json；原始檔：original-extracted/，不改寫。

## 直接量測

- ZIP CRC 通過；三份清單共 266 次逐檔 hash 核對，均相符。
- 85 筆原生命令：82 筆 exit 0；3 筆 exit 1 分別為最初 USB 未授權、清除後無程序、首次啟動前無程序。後兩項為預期無程序結果。
- 已執行一次更新、一次 user 0 App 資料清除、一次首次啟動；尚無 explicit force-stop 或卸載。
- Windows 接收 APK 與四次裝置 APK hash 均符合固定 SHA。
- 首次啟動前原生根為空；首次初始化後，匯出的 DB user_version=15001、integrity_check=ok、foreign_key_check 無違規；26 張業務表皆為 0。
- 128 個 schema objects 的 manifest 與候選、receipt 一致；direct_fresh 合約與空業務 manifest 相符。
- 原首次程序與 03b 續接的 PID/birth 一致；0600、零長度、單連結鎖檔 inode 872191 由同一程序持有 FLOCK WRITE。擷取前後檔案身分及 hashes 穩定。
- 分析使用 mode=ro&immutable=1、query_only；匯出 DB 分析前後 SHA 不變。

## 證據限制及原失敗

- 這是既有 package 授權清除 App 資料後的首次 A 初始化，不是全新 Android package 安裝。
- 首次未授權錯誤 raw stderr 保留；PowerShell VoidTaskResult/Trim 錯誤僅有先前使用者貼回文字，未另存完整 raw exception 檔。
- 03 的 READY 回覆空白導致記錄腳本停止；原紀錄保留。原生命令首次啟動 exit 0，未重啟；使用者另行確認正常今天畫面，且點過記下片刻但未保存。
- ZIP 兩張 ADB PNG 均為 1080x2400 全黑不透明圖，無可辨識 UI。不能當作畫面成功證據，黑圖原因未確認；畫面觀察另引用使用者先前截圖及確認。未改安全設定。
- 本輪另上傳 APK 為 34,728,154 bytes，超過現有下載工具 32 MiB 上限，未單獨下載實算；沒有以 Cloud 原件冒充上傳副本。裝置實際 APK bytes 的綁定來自原始 Windows 與裝置 hash 紀錄。
- Android 原生完整 S3-success 專屬事件未輸出；connection-only PRAGMAs 未獨立擷取。不可把離線 DB 檢查當成此等量測。
- 尚待此次 fresh 初始化後的最小合成保存與一次冷程序重開；完整負向 P0/R1/生命週期矩陣、舊 unknown-journal recovery、Windows canonical 及斷電耐久性仍未驗。
- 本輪未執行 workflow、Git 發布或修改產品。正式 workflow 狀態未在本分析中重新獨立核驗；維持既有 implementation/sequence 23 的操作限制。

## 下一步

使用者在目前 App 保存一筆固定合成片刻及一筆以該片刻為來源的理解，各一次。成功確認後再執行保存前後的原生擷取及一次受控 force-stop/reopen；不先停止尚未確認結果的業務操作。不得清除、卸載或重跑首次初始化。
