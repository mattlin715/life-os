---
status: Evidence recorded — reviewable milestone
version: 1.0
last_updated: 2026/12/07
depends:
  - docs/dev/30_Android_A_Synthetic_Candidate.md
  - docs/validation/android-a-publication-finish-20261206/README.md
  - docs/validation/android-a-zenfone10-manual-20261206/README.md
---

# Android A：既有資料的原生冷啟動證據

本輪從 `472b867e47a5f30a3df5375b9d88182eb726f174` 追加證據，產品來源仍為 **`c0695307370533ad3fc38f0be78b2422bf363652`**，APK仍為 **0.3.8／vc9**。沒有產品／工具修改、新 APK、重跑 host／v5／治理基線或整輪手動旅程。此目錄 containing commit 是證據 commit，不是新的 APK 來源版本。

在 Founder 明確授權的 Windows→USB 通道，由 Founder 執行並回傳原始診斷檔。工程核對到：原資料的冷程序啟動、新程序身分、同一原生檔案的獨占鎖，以及重啟前後檔案／hashes 保全。**這是限定既有資料 clean-restart 的原生證據里程碑，不是原生 P0 全矩陣、乾淨安裝、完整 v15、production、成果接受或 workflow completed。**

## 可直接核對的原始證據

使用者 ZIP：`life-os-p0-20261207-003648-evidence.zip`，**40915 bytes**，SHA-256：

`51aae863958de216696fa114a9b567e0ce77074e43daf627a52249d3c7e664a3`

與使用者 Windows `Get-FileHash` 完全相符。97個成員／89826解壓 bytes，CRC全數通過；32份命令JSON、各自stdout／stderr共64份、一次操作標記1份。**29個exit0、3個預期的exit1**；3個exit1分別是 `pid-before`、`p0-pid-just-before-stop`、`p0-pid-after-stop`，stdout／stderr皆空，表示各次取樣沒有匹配的 App 程序，不改寫為exit0或產品失敗。其他命令與所有stderr均保留實際結果。

Repository為公開。原 ZIP 及97個原始成員保留在工程 repo外與使用者 Windows，沒有改寫或以摘要取代。公開檔案如下：

- **64個成員 byte-exact**：除完整package stdout外的63份stdout／stderr及一次操作標記。[device/](device/) 中未標示衍生的檔案均可依 mapping 校驗。
- **32份明確標示的 `*.command.redacted.json`**：只隱去實體裝置序號及 Windows 個人執行檔路徑；其餘argv順序、目標package／user、時間及exit均保留。不是原始JSON bytes。[COMMAND_RESULTS.json](COMMAND_RESULTS.json)供比對。
- **1份 `package.summary.derived.txt`**：保留自身package必要欄位，省略完整輸出中的無關套件／query清單。原始完整package檔未公開，沒有假稱摘要為raw log。

[ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json](ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json)逐檔記錄原成員大小／SHA、公開路徑／SHA及衍生原因；[ARCHIVE_REFERENCE.json](ARCHIVE_REFERENCE.json)記錄整包保全。公開 reviewer 可獨立核對保留的原始stdout／stderr；若要比對未公開原始序號／命令JSON或完整package輸出，需由 Founder 在受限制管道另行提供原 ZIP，不能宣稱已由公開檔案獨立核對那些原件。

Windows捕捉檔保留原本CRLF：手機原兩行修復紀錄1072 bytes，stdout為1074；七行發布紀錄3137 bytes，stdout為3144。原始捕捉bytes未正規化，不把stdout說成直接取回的手機檔案副本。Git提交前後逐blob核對；Windows reviewer應依Git blob／下載檔bytes核對SHA，留意自己checkout的autocrlf換行轉換，不為此修改repository設定。

## 實際結果與界線

| 項目 | 實際證據 | 判定層級 |
|---|---|---|
| 裝置／平台 | 既有ADB裝置輸出ASUS_AI2302；ZIP內API35、ABI含arm64-v8a、current-user0、run-as UID10246 | API／ABI／user／UID為本輪原始命令；型號是前一則連線輸出，未冒充ZIP內的新getprop |
| 安裝來源 | package0.3.8／vc9；安裝與啟動前APK SHA均等於交付hash | 直接量測；相同signed APK bytes綁定原簽章，不假稱另做手機憑證擷取 |
| 停止／啟動 | `am force-stop --user 0 com.lifeos.review.v15.a`一次，exit0；`am start -W --user 0 -n com.lifeos.review.v15.a/.MainActivity`一次，exit0、`Status: ok`、`LaunchState: COLD` | 直接觀察；沒有第二次啟動或自動重試 |
| 新程序 | PID7334；`/proc/7334/stat`兩次field22皆88303251 | 原生程序身分；停止前本來就無匹配PID，不宣稱殺死一個原本存活的程序或觀察到舊→新PID變化 |
| 原生鎖 | FD253→原鎖檔；fdinfo inode476910，`FLOCK ADVISORY WRITE 7334 fe:3a:476910 0 EOF` | 同一新程序持有同一原檔的cooperative OS獨占鎖；不是mandatory lock或抗非合作same-UID/root保證 |
| 檔案保全 | 三次8份hashes完全相同；前後11列stat bytes完全相同；三次inventory bytes完全相同 | DB／receipt／鎖、舊修復紀錄、新發布紀錄及3份preimages皆保留；取樣時沒有pending／journal／未知檔案 |
| 載入與原生入口 | 該PID logcat記錄`liblife_os_lib.so ... ok`及Tauri path `getDataDir` | 直接觀察原生library與固定路徑呼叫；不是逐階段完整准入trace |
| 本次重啟S3 | 綁定程式在`admit`中先`verify_all`再建立Owner；新程序持續持鎖，使用者回覆既存片刻／理解仍在 | **程式路徑支持，未直接輸出獨立S3-success事件**；不將它填成另一輪直接SQL verifier PASS |
| 先前pending發布 | 原始七階段紀錄：platform_verified、originals_preserved、verified(S3、26張表0)、DB/receipt發布、completed；舊紀錄仍intent+stopped | 先前一次發布的實機原生紀錄，與本次冷啟動分列；不稱本次重新發布或當前業務表為空 |
| 內容重開 | 使用者回覆「看手機畫面，確認原本保存的片刻、理解還在」 | 操作者文字確認；本次未附新截圖，工程未遠端目視，也未重跑旅程 |

[ANALYSIS.json](ANALYSIS.json)保存逐項檢查及每個actual exit；[SOURCE_TRACE.json](SOURCE_TRACE.json)列出實際程式位置與hash。原始命令時刻（使用者Windows、+08:00）：停止 `2026-12-07T01:19:00.4798042+08:00`；啟動 `2026-12-07T01:19:02.6011992+08:00`。手機／Windows時鐘未做獨立同步，不推導跨時鐘精密延遲。

來源鏈：[native host init](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/src-tauri/src/android_v15_a.rs#L16) → [android_owner](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/src-tauri/src/a_f1_host.rs#L199) → [既有完成紀錄／reopen入口](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/src-tauri/src/a_f1_pending_finish.rs#L482) → [完整S3後Owner](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/src-tauri/src/a_f1_host.rs#L712) → [儲存狀態](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/src-tauri/src/a_f1_api.rs#L66)。不以renderer路徑、copyable receipt或新增marker授予資料信任；原信任模型未變。

目前DB hash為`e8f82ab7c038581d49a55ec76dcab3e17e87e5bf79b4a0476ea8e0352f6e88ee`；保留的初始化空DB前像為`39d31aa85bb1b7308fa47e68028216b13c78df1f2334adbdd7b3619ea90c1549`。差異發生於前一輪合法內容旅程，不當作本輪漂移。這次before／frozen／after均為前者；舊紀錄與前像未改。

Logcat內WebView／GPU／缺少Bluetooth等訊息原樣保留。捕捉範圍為該PID當時可讀main／crash buffer，沒有清空系統log；不保證所有程序／所有時間的完整trace。沒有因此擴充權限、開放網路、修改manifest／工具或用忽略錯誤取得PASS。既有ADB啟動時PowerShell NativeCommandError及早期空／unauthorized裝置列表，留在前面對話／使用者原檔，不在此ZIP中；不補造缺少的原件。ADB37.0.3-16887417及Windows核心10.0.26300亦來自前面使用者輸出，不假稱此ZIP包含version原始檔。

## 未驗與必要後續

**0.3.8只支援已完成的既有資料與本次特定pending補完；不支援乾淨安裝初始化。** 這是後續必要工作，不以本次正常重開抵算，也不卸載或清空目前Zenfone10資料。最小後續範圍、驗證及獨立裝置條件見 [FOLLOW_UP.md](FOLLOW_UP.md)。

以下維持未驗／not_run：Android乾淨安裝首次初始化；Android原生P0負向／各sidecar與身分拒絕的完整矩陣；裝置R1 journal分流／程序中斷恢復；舊unknown-journal recovery；完整背景／程序死亡／電源中斷與跨平台斷電耐久性；裝置receipt ACK遺失／未知結果與容量邊界矩陣；Windows canonical；完整v15及A專屬問答adapter。先前Linux證據與這次Windows上執行ADB的裝置證據分列，**此Windows診斷不是Windows canonical**，也不是Android開發的Windows技術前置。

## 交付與保全

[固定APK來源及Linux修正證據](https://github.com/mattlin715/life-os/blob/c0695307370533ad3fc38f0be78b2422bf363652/docs/validation/android-a-publication-finish-20261206/README.md)；[先前最小旅程確認](https://github.com/mattlin715/life-os/blob/472b867e47a5f30a3df5375b9d88182eb726f174/docs/validation/android-a-zenfone10-manual-20261206/README.md)。前一手動紀錄的限定獨立審閱由Founder本次訊息引用，不自動登記workflow approved。

APK仍為[受限制的既有0.3.8/vc9](https://drive.google.com/file/d/1du5m8NoGqtnHz5nOZbCDzkK_gZi_5xdZ/view)，34628482 bytes，SHA-256 **`ef1af4cb8f4c62c2e76538944ebac494fdcd3ea3a4032d52d4f117dfc3ef27c2`**，未重建、重簽、重新上傳或更改分享權限。[SOURCE_AND_APK_BINDING.json](SOURCE_AND_APK_BINDING.json)列出完整來源hashes及憑證綁定。

[PREFLIGHT.json](PREFLIGHT.json)、[PRESERVATION_AFTER.json](PRESERVATION_AFTER.json)核對正式checkout HEAD、原1185個tracked／非忽略新增檔案、inventory、index、既有status及R3 archive／receipts不變；活動狀態仍 **implementation／sequence23**。候選branch `.ai`是歷史基準控制面，不是正式狀態。原失敗APK、原修復／測試證據、舊exit101與not_run沒有改寫或抵算。

只新增本目錄檔案，完整清單見 [CHANGED_FILES.txt](CHANGED_FILES.txt)，SHA256SUMS排除自身。無產品／治理工具／verifier／features／依賴／lockfiles修改，不需新ADR或Book Zero索引變更，未接受ADR。沒有workflow登記、completed、archive、merge或release。停止於 **Android A 既有資料原生重啟證據已交付，待獨立審閱**；例行缺陷仍依既有授權直接與Founder配合，不另加例行批准關卡。
