# Android A 儲存啟動診斷證據

起點 `19b1c5cec0a9ad9ef1585ef774e312bec6ff7280`。診斷候選的精確來源為包含本索引的 commit。**手機儲存根因尚未確定，P0 未通過，不能視為成果接受。**

- [報告、APK／校驗檔、缺件及下一步](REPORT.md)
- [原裝置截圖的文字觀察與原圖未落盤限制](DEVICE_OBSERVATION.md)
- [實際 argv／exits](commands.jsonl)、[結果與平台區分](RESULTS.json)、[完整 raw logs](logs/)
- [原版 browser 反例／DOM／截圖](evidence/red-browser/)、[修正版 3 例／DOM／截圖](evidence/green-browser-complete-assets/)
- [最終修改來源 hashes](SOURCE_HASHES.json)、[tracked diff](TRACKED_SOURCE_DIFF.patch)；新增 browser driver 以 Git 原檔為準
- [編譯來源](APK_BUILD_SOURCE_HASHES.json)、[本輪 web assets](ASSET_SOURCE_HASHES.json)、[實際內嵌 bytes 核對](COMPILED_ASSET_BYTE_BINDING.json)、[compiler cache bytes 索引](evidence/COMPILED_CACHE_INDEX.json)
- [APK 的四份 SDK 原始檢查結果](evidence/APK_INSPECTION.json)、[native staging 與 ELF 核對](evidence/NATIVE_STAGING.json)
- [Drive 原始 receipts](evidence/DRIVE_RECEIPTS.json)、[控制面／來源／交付保全](evidence/PRESERVATION.json)
- [本輪 helpers](execution-helpers/)、[generated project 的實際設定](generated-project/)
- [逐檔 hashes，排除自身](SHA256SUMS)

[A 授權原文、原始離線載入失敗與版本 2 證據](https://github.com/mattlin715/life-os/tree/19b1c5cec0a9ad9ef1585ef774e312bec6ff7280/docs/validation/android-a-offline-startup-20261204) 保持原件；不重複包裝大型來源或 APK。手機原圖只在對話、沒有 local raw bytes/logcat，不補造。回歸中的 `a_root_path_preserved` 是合成輸入，不能當作這台手機的已知結果。

正式 checkout 保持 implementation／23。發布 branch 的基準控制面不是活動狀態。未修改 Rust／schema／契約或 workflow，未新增裝置權限；新 APK 的啟動、P0、旅程與裝置驗收均待實際結果。
