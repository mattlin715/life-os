# B1+B2 核定目標選取與原停止證據

- [報告與續接條件](REPORT.md) · [輸入核對](INTAKE.json) · [正式 checkout 保全](PRESERVATION.json)
- [原始命令／退出／STOP](raw/) · [devices stdout 去識別副本](devices-redacted.stdout)
- [新增回歸原失敗](red/) · [20 項控制器回歸及實際 exits](green/)
- [來源 diff](SOURCE.diff) · [來源 hashes](SOURCE_HASHES.json) · [未變的三個 APK 綁定](APK_BINDING_UNCHANGED.json)
- [新版控制器](../../../tests/android-a-platform/windows/Resume-B1B2.ps1) · [測試來源](../../../tests/android-a-platform/test_resume.py)

手機當時 unauthorized，另一個 ADB 項目 ready；舊控制器已安全拒絕，零 App 操作。本修正精確選取既有核定手機，其他項目不操作。先在 Zenfone 10 確認現有 Windows USB 偵錯，再執行新控制器一次。三個 APK 不變，無須重建／重下載，保留原停止 ZIP。

FILE_HASHES.json 覆蓋本目錄所有其他檔案，包含 raw/FILE_HASHES.json 原件。硬體序號原件與 mock 完整 argv 私下保留，不公開。所有新 Android 裝置案例、Windows canonical 等既有未驗仍分列；沒有 workflow 推進或成果接受。
