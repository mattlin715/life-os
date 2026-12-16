# Android A native 結果與 UI-only 續接候選

新裝置 native4/4 與原11組保留；0.3.10 UI 失敗。normal 0.3.11＋runner r10 待裝置執行，未完成驗收。

- [報告、原失敗與限制](REPORT.md) · [裝置判讀](DEVICE_ANALYSIS.json) · [原 manifest](ORIGINAL_FILE_HASHES.json)
- [native tar lossless gzip](native-original.tar.gz) · [原始 instrumentation／logs](device-raw/) · [UI 中斷 checkpoint](ui-partial/)
- [去識別命令](commands-redacted/) · [原 hash 對照](COMMAND_REDACTION_MAP.json) · [手機原圖保全](PHONE_SCREEN_CUSTODY.json)
- [選定兩個 APK／Drive 綁定](APK_BINDING.json) · [r9 被取代的綁定](APK_BINDING_r9_SUPERSEDED.json)
- [來源 hashes](SOURCE_HASHES.json) · [tracked diff](SOURCE.diff) · [正常 APK inputs](APK_BUILD_SOURCE_HASHES.json) · [正式 checkout 保全](PRESERVATION.json)
- [完整編譯／失敗 logs](logs/) · [正常 APK 檢查](evidence/APK_INSPECTION.json) · [compiled Activity](evidence/ACTIVITY_BYTECODE.json) · [嵌入 assets](evidence/EMBEDDED_ASSETS.json)
- [原生來源與 gate 未變](evidence/NORMAL_SOURCE_EQUIVALENCE.json) · [鎖定 Back fallback 來源](evidence/LOCKED_BACK_FALLBACK.json)
- [browser 原始 red](browser-red-02/) · [browser green](browser-green/) · [最終 20 個控制器模擬與 exits](controller-final/)
- [UI-only 控制器 hash](CONTROLLER.json) · [控制器來源](../../../tests/android-a-platform/windows/Resume-Ui.ps1) · [測試來源](../../../tests/android-a-platform/test_ui_resume.py)

先下載 normal 0.3.11 與 runner r10 到原 Windows APK 資料夾，不手動安裝。新的固定 hash 控制器只更新這兩包並執行 UI，Proof r8 與已完成 native cases 不動。保留現有資料；無未保存草稿、USB 已授權後，執行一次並回傳 ZIP／SUMMARY 或 STOP，不自行重跑。

FILE_HASHES.json 覆蓋本目錄所有其他檔案。原 ZIP、硬體序號、手機 pixels、帳號／私有 transfer receipts、mock argv 及 fixture ZIP 私下保留；必要公開原件／去識別副本逐項區分，不補造缺失輸出。沒有 APK 本體或大型 source ZIP 進 Git。Git／Drive 發布不構成成果接受。
