# B1+B2 首次裝置批次與postmortem入口

**11項native PASS／REFUSAL_PASS保留；R07 race失敗、後3項not_run；UI程序crash，當前業務效果待只讀確認。未完成驗收。**

- [結果與處置報告](REPORT.md) · [精確結果](RESULTS.json) · [ZIP／snapshot逐檔分析](INITIAL_ANALYSIS.json) · [正式checkout保全](PRESERVATION.json)
- [輸入原件hash](INTAKE.json) · [ZIP原名／分析副本對照](NORMALIZATION_MAP.json) · [tar inventory](TAR_INVENTORY.json)
- [裝置instrumentation原始輸出](device-results/) · [原始native tar的lossless gzip](native-original.tar.gz) · [解壓roundtrip hash](NATIVE_ARCHIVE_CUSTODY.json)
- [UI已取得的DOM／PROCESS／檔案身分](ui-partial/) · [原screen保全hash與未公開說明](UI_SCREENSHOT_CUSTODY.json)
- [R07新回歸red／green、ARM64 compile原始logs](host-logs/) · [host red fixture](host-r07-red-fixtures.tar.gz) · [host green fixture](host-r07-green-fixtures.tar.gz)
- [只讀collector模擬測試](collector-tests/) · [來源hashes](SOURCE_HASHES.json) · [產品邊界核對](SOURCE_BOUNDARY.json)

## 下一個操作僅收取既有證據

[Collect-Postmortem.ps1](../../../tests/android-a-platform/windows/Collect-Postmortem.ps1) SHA-256：`ea20bd031597588bfc881fbbf7757bfe563bd59cd31aa5b8e97ece3fae516b34`。

使用既有Windows ADB，重新綁定同一serial/API35/ARM64/user0／已安裝APK/UID；只讀PID+UID過濾的既有logcat、具名App exit-info、目前三檔metadata及可穩定取得的bytes。沒有install、App start/stop、instrumentation、清除、mutation或replay。若App正在跑、側檔／身分未知、來源漂移，保全並停止相應copy。

兩個已安裝測試包目前仍是Proof r5／runner r7，原主App仍0.3.9。R07程式修正已有host回歸及proof ARM64 library編譯；**尚未建成新APK／部署**。先讀UI postmortem；根因確認後再合併必要修正及限定剩餘案例的續接工具，不重跑已完成11項。

Collector的4類模擬均通過，不代表Windows canonical／Android PASS。新ZIP回收後才比較UI後的資料與操作，不以現在缺少ledger推定沒有保存。原始失敗ZIP與舊資料保持，不執行舊控制器。

FILE_HASHES.json覆蓋本目錄所有其他交付檔。原含硬體serial／系統畫面的ZIP保留私下原bytes；公開的是必要無serial原件、lossless native archive、對照與hash，沒有重製缺少的操作輸出。
