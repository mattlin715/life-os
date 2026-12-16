# Android A 崩潰判讀與剩餘補證續接

狀態：新候選及續接工具待裝置執行；未完成 B1+B2 或成果接受。

- [結果與限制](REPORT.md) · [機器結果](RESULTS.json) · [正式 checkout 保全](PRESERVATION.json)
- [本次 ZIP 判讀](INTAKE_AND_FINDINGS.json) · [原 manifest](ORIGINAL_FILE_HASHES.json) · [原件／去識別副本對照](ORIGINAL_TO_PUBLISHED.json)
- [必要原始紀錄](raw/) · [去識別命令](commands-redacted/)
- [APK／Drive／checksum 綁定](evidence/APK_BINDING.json) · [APK 真實 inspection](evidence/APK_INSPECTION.json) · [compiled Activity](evidence/ACTIVITY_BYTECODE.json) · [離線 assets](evidence/EMBEDDED_ASSETS.json)
- [正常 APK 來源 manifests](APK_BUILD_SOURCE_HASHES.json) · [正常／proof 專用來源差異](evidence/NORMAL_SOURCE_EQUIVALENCE.json) · [目前來源 hashes](SOURCE_HASHES.json) · [tracked diff](TRACKED_SOURCE.diff)
- [完整 host/build logs](logs/) · [Proof build/packaging logs](proof-build-logs/) · [精確命中的 host result](b1b2-remaining-RESULT.json)
- [控制器原失敗與最終 13 mock cases](controller-tests/) · [固定控制器 hash](CONTROLLER.json)
- [續接控制器](../../../tests/android-a-platform/windows/Resume-B1B2.ps1) · [控制器測試來源](../../../tests/android-a-platform/test_resume.py)

先下載三個 APK 到同一 Windows 資料夾，不手動安裝或開啟測試包。固定 commit 的控制器會核 hash／既有資料後做同簽章保留資料更新，僅續接剩餘案例；先確認沒有未保存草稿。保留所有原失敗，任何 STOP 都回傳 ZIP，不重跑。

FILE_HASHES.json 覆蓋本目錄其他檔案。原含 serial 的 ZIP、Drive 帳號／私有下載 reference、mock 完整 argv 及其 fixture archive 保留私下，不放公開 repository。公開必要 raw bytes 與去識別副本明確分列；缺件不補造。沒有 APK source 大型 ZIP 或 APK 本體進 Git。
