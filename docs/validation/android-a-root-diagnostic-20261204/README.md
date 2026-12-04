# Android A 原生 root-path 分支診斷證據

基準 `b371a614659e27b330f73dc3027615dcf8d80831`；包含本索引的 commit 是精確來源。**P0 仍失敗／未解；待手機回傳細分代碼，不能視為修復完成。**

- [報告、直接 APK／校驗檔、decoder、限制與下一步](REPORT.md)
- [實際手機訊息的文字觀察／原圖未本地保存限制](DEVICE_OBSERVATION.md)
- [完整 argv／exits](commands.jsonl)、[實際命中與重複計數](RESULTS.json)、[raw logs](logs/)
- [真實 crate 與必要 P0 caller 原始結果](evidence/host/final/)、[首次缺 icon 的編譯原始錯誤](evidence/host/build-missing-icon.jsonl)
- [Source hashes](SOURCE_HASHES.json)、[tracked diff](TRACKED_SOURCE_DIFF.patch)；新增 helper／tests 以 Git 原檔為準
- [APK 編譯輸入](APK_BUILD_SOURCE_HASHES.json)、[不變 renderer hashes](ASSET_SOURCE_HASHES.json)、[實際內嵌 bytes](COMPILED_ASSET_BYTE_BINDING.json)、[codegen bytes 索引](evidence/COMPILED_CACHE_INDEX.json)
- [SDK 原始四項檢查](evidence/APK_INSPECTION.json)、[JNI exports ABI 核對](evidence/JNI_ABI.json)、[native staging／ELF](evidence/NATIVE_STAGING.json)
- [Drive receipts](evidence/DRIVE_RECEIPTS.json)、[正式 checkout／APK／來源保全](evidence/PRESERVATION.json)
- [執行 helpers](execution-helpers/)、[逐檔 SHA-256](SHA256SUMS)

原圖只在對話，未有手機 logcat、filesystem metadata 或 APK digest，不補造。`b2_denied` 等測試代碼是合成資料，不是手機已知條件。synthetic fixture DB／journal 原件保留在外部本輪 evidence 路徑，Git 保存完整 raw test logs 與 `evidence/host/final/FIXTURE_FILE_HASHES.json`，未重包大型 DB／APK／來源。既有 journal recovery not_run 不因本輪拒絕負例而改寫。

既有來源／授權／限制：[固定起點證據](https://github.com/mattlin715/life-os/tree/b371a614659e27b330f73dc3027615dcf8d80831/docs/validation/android-a-startup-diagnostic-20261204)。正式 checkout 維持 implementation／23，發布 branch 仍有基準 R3 控制面，兩者不可混用。本輪不登記 approved 或 completed，不合併或 release。
