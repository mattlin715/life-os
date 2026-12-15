# B1+B2 證據與執行索引

目前：**工具／測試包已建置；手機尚未執行，補證待回收。**

- [結果報告](REPORT.md) · [授權轉錄](FOUNDER_AUTHORIZATION_TRANSCRIBED.md) · [案例／判準](CASE_MAP.md) · [失敗與限制](FAILURES_AND_LIMITS.md)
- [完整測試來源及操作說明](../../../tests/android-a-platform/README.md) · [Windows 控制器](../../../tests/android-a-platform/windows/Run-B1B2.ps1)
- [來源 hashes](SOURCE_HASHES.json) · [APK 綁定](APK_BINDING.json) · [等價性](SOURCE_EQUIVALENCE.json) · [最終 runner/proof ABI](RUNNER_R7_PROOF_R5_ABI.json) · [原 APK 不變](ORIGINAL_APK_PRESERVED.json)
- [正式 checkout／控制面保全](FORMAL_PRESERVATION.json) · [caller 原始 log](b1b2-caller-tests.log) · [caller 結果](b1b2-caller-RESULT.json) · [caller cargo build JSONL](b1b2-caller-build.jsonl)
- [全部 Cloud raw logs／實際命令／exits](logs/) · [controller 歷次實測摘要](controller-results/) · [隔離 PowerShell 來源](TOOL_SOURCE.json) · [儲存 custody](cache-custody/) · [原型 hashes](PROTOTYPE_HASHES.json)

## 本次僅選這兩個測試 APK

| 檔案 | 大小 | 完整 SHA-256 |
|---|---:|---|
| [Platform Proof r5](https://drive.google.com/file/d/1s0UyGaXj7T8bigCjr3F6FbjYkUCyW_4H/view?usp=drivesdk) | 28,123,691 | `0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875` |
| [Instrumentation r7](https://drive.google.com/file/d/1RXW2mK-epckn0qafcg3BppdW0f6A73za/view?usp=drivesdk) | 24,979 | `3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a` |

[Proof校驗檔](https://drive.google.com/file/d/1yxGB-6NtXzqDcNhs6e1ZnBdbOseYhq3u/view?usp=drivesdk) · [runner校驗檔](https://drive.google.com/file/d/1ncyYYnzjfXhcIDThqKR_In5wMYVgVEXF/view?usp=drivesdk)。直接 APK，未包 APK ZIP；分享權限未變。

兩包與原 0.3.9 的 signer certificate SHA-256 均為 `29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`。兩個新 package 的 manifest均 testOnly、debuggable、無新增 permissions、無 backup/shared UID/network、worker非exported。不是主 App更新。

[Proof Drive 回讀](DRIVE_FINAL_PROOF_METADATA.json) · [runner Drive 回讀](DRIVE_FINAL_RUNNER_METADATA.json)：所在精確folder、大小、MD5及Google提供的SHA-256相符；shared=false／原owner-only。原始 connector 回應私下保全，公開副本只遮罩帳號／名稱並列原件hash。未另下載回核。更早的r3/r4/r5原型如仍在資料夾，不可代替本表選定檔案。

控制器 SHA-256：`a47c5dfa641abe405e588ec7d686ae7417ac23463ab66af08afae448f3dcaa59`。從本固定 commit 下載原始 `.ps1` 後實算，不手動貼整支腳本，不繞過 hash。兩 APK 保留上表的可追溯原檔名。控制器會另產生私人**證據ZIP**，請回傳；這與禁止將 APK 包成 ZIP 不同。

同一 commit 中的 `FILE_HASHES.json` 覆蓋本目錄所有其他檔案；`SOURCE_HASHES.json` 覆蓋產品／新增測試輸入。完整 GitHub commit供固定原件回溯，沒有另外複製大型 source包。裝置原件尚未取得；不補造 raw輸出、畫面、命中或通過判定。

控制器另以既有「實算 hash 後用 ScriptBlock 載入」方式驗證作用域，沒有變更 ExecutionPolicy；[原始命令與結果](controller-entry/RESULT.json)、[stdout](controller-entry/stdout)、[stderr](controller-entry/stderr)。此項仍為 Linux inert-ADB 測試，預期衝突拒絕 exit1，不抵算 Windows／Android PASS。
