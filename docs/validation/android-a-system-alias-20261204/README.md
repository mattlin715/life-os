# Android A 同目錄系統別名修正：證據索引

基準 `3e48f45f17986e7461624e38418777b5c9e70e79`；包含本索引的 commit 是精確候選來源。**條件式同物件命名修正，手機啟動／P0／最小旅程仍待實測。**

- [報告、限定規則、APK／校驗檔與風險／未驗](REPORT.md)
- [手機 b1_symlink 文字觀察及未保存原圖限制](DEVICE_OBSERVATION.md)、[AOSP primary reference](evidence/AOSP_REFERENCE.md)
- [原始命令與 exits](commands.jsonl)、[命中數／重複計數](RESULTS.json)、[全部 raw logs](logs/)
- [red baseline adapter 原件](evidence/alias-baseline-red.rs)、[red 101 log](logs/alias-red-qualified-native-boundary.log)
- [真實 crate／必要 P0 caller 的原始結果](evidence/host/)
- [修改／新增來源 hashes](SOURCE_HASHES.json)、[tracked diff](TRACKED_SOURCE_DIFF.patch)；新增 helper 以 Git 原件為準
- [實際編譯輸入](APK_BUILD_SOURCE_HASHES.json)、[未變 renderer hashes](ASSET_SOURCE_HASHES.json)、[codegen bytes 核對](COMPILED_ASSET_BYTE_BINDING.json)、[codegen 原件索引](evidence/COMPILED_CACHE_INDEX.json)
- [完整 SDK 檢查結果](evidence/APK_INSPECTION.json)、[JNI ABI](evidence/JNI_ABI.json)、[native staging](evidence/NATIVE_STAGING.json)
- [Drive 原始 receipts](evidence/DRIVE_RECEIPTS.json)、[來源／控制面保全](evidence/PRESERVATION.json)
- [執行 helpers](execution-helpers/)、[逐檔 SHA-256](SHA256SUMS)

Runtime 必須自己驗證固定 OS namespace 及 UID/device/inode 等價，不以 AOSP 文字或合成 facts 直接信任手機狀態。原圖只在對話，無 logcat、手機 digest／實際 metadata；不補造。Synthetic fixture DB／journal 原件保留外部本輪路徑，Git 保存 logs 與 hashes；不重複包裝大型 DB／APK／來源。

[既有授權及原失敗](https://github.com/mattlin715/life-os/tree/19b1c5cec0a9ad9ef1585ef774e312bec6ff7280/docs/validation/android-a-offline-startup-20261204)、[b1 分支對應來源](https://github.com/mattlin715/life-os/tree/3e48f45f17986e7461624e38418777b5c9e70e79/docs/validation/android-a-root-diagnostic-20261204) 均保留固定原件。正式 checkout implementation／23 不變，發布 branch 的基準控制面不可替代正式狀態。沒有推進 workflow 或成果接受。
