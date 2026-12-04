# Android A 離線啟動修正證據索引

起點 `783edbe009944ff079a944ac4be8b52456629b4c`；修正 commit 為包含本索引的候選 commit。Android 新版啟動／P0／旅程待 Founder 操作，未宣告通過。

- [報告、APK／校驗檔受限制連結、限制及下一步](REPORT.md)
- [本次 Founder 實際授權](AUTHORIZATION.txt)
- [原始裝置錯誤回報](ORIGINAL_DEVICE_ERROR.txt)
- [原生與建包結果、實際命令／exits](RESULTS.json)；[原始命令索引](commands.jsonl)、[完整 logs](logs/)
- [起始來源／正式 checkout 完整保全清單](PREFLIGHT.json)
- [修正來源逐檔 hashes](FINAL_SOURCE_HASHES.json)、[tracked 修改 diff](SOURCE_DIFF.patch)；新增測試檔以 Git 原檔及 hashes 為準
- [精確編譯來源清單](APK_BUILD_SOURCE_HASHES.json)、[既有 F1 assets hashes](ASSET_SOURCE_HASHES.json)、[實際編譯 assets 綁定](COMPILED_ASSET_BYTE_BINDING.json)
- [原錯誤的 Tauri 原始碼／編譯證據](evidence/root-cause/)、[修正後非 test compiled context](evidence/compiled-context/)、[編譯 assets 原 bytes 索引](evidence/COMPILED_ASSET_CACHE_INDEX.json)
- [native staging 與 ELF 不變核對](evidence/NATIVE_STAGING.json)、[實際 APK／簽章／manifest／alignment 結果](evidence/APK_INSPECTION.json)
- [被拒的中間 assets 來源與失敗記錄](evidence/rejected-asset-binding/)、[具體 raw mismatch log](logs/reject-wrong-asset-binding.log)
- [原始 Drive 上傳與回讀 receipts](evidence/DRIVE_RECEIPTS.json)、[來源／控制面／交付核對](evidence/PRESERVATION_AND_DELIVERY.json)
- [本輪執行 helpers](execution-helpers/)、[隔離 generated project 的實際建包設定](generated-project/)
- [全部證據 hashes（排除其自身）](SHA256SUMS)

正式活動狀態在 `/workspace/r3-governance-source`，implementation／sequence 23；發布 branch 的基準 R3 控制面不是目前活動狀態。未回填、重跑或變更 workflow。

大型 APK、未剝除 native library 與簽章私鑰不加入 Git。APK 僅交付已核對的受限制 Drive 資料夾；簽章私鑰從未作證據。原失敗版與被拒中間版留在外部目錄，hash 與留存路徑如實記錄。未保存的手機 raw log／截圖／下載回核不補造。
