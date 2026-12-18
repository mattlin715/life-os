# Android A B1＋B2 裝置補證結算

Zenfone 10（ASUS_AI2302）／API 35／arm64-v8a／user 0，離線合成資料。**正常版 0.3.15 同簽更新、冷啟動、原鎖持有及資料保全已核對。正常版畫面待確認。** 供獨立審閱。前批診斷程序崩潰仍為失敗。

## 這次的裝置結果

1. [本批原始摘要](device/SUMMARY.json)及[執行前綁定](device/RUN_CONTEXT.json)。[前一次 ADB 版本衝突與 STOP](../android-a-b1b2-adb-isolation-20261218/INDEX.md) 保留。這次由 Windows 的[獨立 ADB server](device/PRIVATE_SERVER.json) 限定單一目標，69 個命令中 65 個 exit 0。017、026、036、045 為預期查無主程序的 pidof，exit 1 且 stdout／stderr 均空。無逾時。[前景子程序](device/PRIVATE_OWNER.json)與[回收紀錄](device/PRIVATE_EXIT.json)的 PID 和出生時間一致，回收 exit -1 屬 Windows 專用 server。外層 PowerShell 數值退出碼未單獨保存。
2. 更新前主程式為 0.3.14／vc15，Proof r8、runner r12 雜湊相符。僅以 install -r --user 0 [更新一次](device/030-update-normal-once.stdout)。主程式 com.lifeos.review.v15.a 的 UID 10246 及私有根不變。安裝後及最終 APK 均符合正常版 0.3.15／vc16。沒有清除、卸載、降版、啟動 instrumentation 或重送業務。兩個旁掛包仍保留，本輪只於更新前核對其雜湊。
3. [一次啟動](device/047-normal-start-once.stdout)回報 MainActivity、COLD、Status ok、TotalTime 563 ms。程序 8025，出生 ticks 52681787，UID 10246。執行中匯出前後兩次的 [FD 289](device/051-normal-started-fds.excerpt)、[第一次 fdinfo](device/052-normal-started-fdinfo-289.stdout)、[第二次 fdinfo](device/066-normal-confirm-fdinfo-289.stdout) 均對應原鎖，核心回報 FLOCK ADVISORY WRITE、同 PID、fe:3a:872191、0 EOF。未從兩次取樣推定全時段無間斷。沒有本次 WebView 截圖、DOM 或人工可用性回覆，冷啟動成功僅限系統與程序層。
4. 取[崩潰前末份 after-ui](../android-a-b1b2-normal-20261218/device/ui/after-ui-FILES.json) 為比較點，直接讀取前批私有 TAR 原件。對照[崩潰後靜止](device/020-post-crash-identities-before.stdout)、[安裝後啟動前](device/039-normal-prelaunch-identities-before.stdout)、[正常版執行中](device/056-normal-running-identities-before.stdout)。每份匯出前後的身分與 hashes 都相符，v15-a 各次列名僅三檔。三檔均與比較點逐 byte 相同，保留原 inode、UID、mode 及單一硬連結。涵蓋先前已提交片刻、既有 receipt、刪除後狀態及獨立片刻。
5. [離線結果](check.stdout) 核對 DB 438,272 bytes，SHA-256 `bf33aeab622054ce4f3123335cd0df87693d46a7446c5ef1e682d09c9b9072fc`。只讀記憶體副本 quick_check 為 ok，外鍵違規 0，29 張表，6 筆片刻、2 份理解、6 個理解版本。27 筆操作 receipt 中 25 筆 committed、2 筆 not_applied，與 522 bytes 的 fresh 初始化憑據分開計算。

## 來源與交付界線

| 項目 | 固定綁定 |
| --- | --- |
| 正常與診斷來源 | [9404e2e10849efa43314109b9b4255dad3beab5a](https://github.com/mattlin715/life-os/commit/9404e2e10849efa43314109b9b4255dad3beab5a) · [建包與兩版差異](../android-a-b1b2-deletion-20261218/INDEX.md) |
| 0.3.14 診斷 | `5ea69528e5d4242c3063bf00d68f0da134cf814efdcd816f630f5be43057d0d6` · [測試專用 AClient 保護](../android-a-b1b2-guarded-20261217/INDEX.md) · [r12 與診斷綁定](../android-a-b1b2-deletion-20261218/BINDINGS.json) |
| 0.3.15 正常 | `659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83`，34,732,766 bytes。[正常 APK](../android-a-b1b2-normal-20261218/BINDING.json) · [簽章、manifest、無網路權限](../android-a-b1b2-deletion-20261218/normal/evidence/APK_INSPECTION.json) · [簽章包內資產與無診斷 chunk](../android-a-b1b2-deletion-20261218/normal/evidence/verified_assets.json)。本次再比對 APK 與 ARM64 library 原件雜湊，無重建。 |
| 本次 Windows 控制器 | [9743ac1e6bc560bd2a1a83c39fd5a82c5f185ceb](https://github.com/mattlin715/life-os/blob/9743ac1e6bc560bd2a1a83c39fd5a82c5f185ceb/tests/android-a-platform/windows/Install-Normal.ps1) · SHA-256 `3e3bbc785100f59ddda294e167f85da91949df9f51f82aa38989818988f91848`。此為發出版本的雜湊。ZIP 未含 Windows 腳本本體，無法獨立重算本機腳本。舊版控制器雜湊只適用前批。 |

## 分批判讀

依[原始案例表](../android-a-b1b2-20261216/CASE_MAP.md)保留各自平台與程序結果。九組 UI 有跨版本觀察，沒有一個 APK 或一輪控制器取得九組全綠。本次未重跑已取得的案例。

| 版本 | 證據與結論 |
| --- | --- |
| [0.3.9](../android-a-fresh-device-20261215/INDEX.md) | 沿用已審 fresh、合成保存、精確來源、receipt 和新程序讀回。停止前配對快照仍缺。 |
| [Proof r5／runner r7](../android-a-b1b2-device-20261216/REPORT.md) | 11 組 PASS 或 REFUSAL_PASS。R01 自然 journal 與 rollback、提交後回覆遺失，R02～04 准入與未知保全，R05 兩類鎖競爭，R06 四種 S3 拒絕，R07_MIXED。保留初次 R07_RACE FAIL 及其後三組 not_run。 |
| [Proof r8／runner r8](../android-a-b1b2-ui-back-20261216/REPORT.md) | 新批四組 R07_RACE、B1_OWNER、B1_RECEIPT、B1_PENDING。涵蓋唯讀競爭拒絕、SQLx 關閉及鎖生命週期、結案未提交與回覆遺失、pending 限制。兩批共 15 個不同原生案例，為隔離包共用核心的觀察。保留歷次主 App UI crash。 |
| [0.3.11／r10](../android-a-b1b2-ui-observer-20261217/REPORT.md) | B1-01 已審通過，整批 FAIL。A-E1 第一筆保存由離線 DB 對帳，原 ledger 空白，未重送。 |
| [0.3.12／r11](../android-a-b1b2-deletion-20261218/device/ui/UI_SUITE.json) | A-E1、B1-02、A-E2、B1-03-05、B1-03-recreate、B1-06、B1-06-recreate 七組各有 PASS。實際 Activity 重建、在途保存／結案、查回及取消見[判讀](../android-a-b1b2-deletion-20261218/INDEX.md)。全 removed 修訂已提交，計數漏同步使最後一組失敗，整批 FAIL。 |
| [0.3.14／r12](../android-a-b1b2-normal-20261218/INDEX.md) | 新 fixture A-E4-A-E5 [裝置內 case PASS](../android-a-b1b2-normal-20261218/device/ui/UI_SUITE.json)，預覽、過期拒絕、取消、刪除、全 removed 修訂、最後重建有 DB 與 DOM 對照。末張 PNG 缺，UiAutomation.disconnect 在 finish 時發生 DeadObjectException，程序崩潰，ADB exit 255、控制器 STOP。初始斷線原因未確定。本次補齊崩潰後的資料比對，保留原退出結果。 |
| 0.3.15 正常版 | 本批僅補同簽更新、啟動、原鎖與資料保全。正常版 UI 可見性仍待使用者觀察。 |

## 原件與重核方法

- Windows 原 ZIP `life-os-b1b2-normal-20261218T152951-c09819f5.zip`，192,972 bytes，SHA-256 `dbdeda70afa0688a04190a32fd992e1b42352be54a69977d7a2a5ab36955eb84`。與使用者回報相符。[284 筆原 manifest](device/FILE_HASHES.json) 全部已核對。公開[69 筆命令與結果](device/COMMANDS.json) 隱去序號、Windows 根路徑與安裝隨機路徑，附原各檔 SHA-256。保留 43 件原始輸出或 JSON，另附四份只含 UID 或鎖連結的逐行節錄。ZIP、DB、完整 FD／程序／系統輸出及裝置識別留於非公開位置。公開資料足以追溯，逐 byte 複核需要受保護的原件。
- [輸入、版本、命令](INPUTS.json) · [分析程式](analyze.py) · [exit](check.exit) · [stderr](check.stderr)。從候選根目錄以 Python 3.11 以上且有 SQLite deserialize 的環境按順序傳入本次 ZIP、前批 749ea616 ZIP、固定正常 APK。程式僅讀取精確雜湊輸入，不連接裝置。首次離線分析引用前批成功路徑的檔名而 [exit 1](first-analysis/check.stderr)，依原 manifest [修正檔名](first-analysis/fix.diff) 後 exit 0。舊原件及退出碼原樣保留。
- [正式工作區保全](PRESERVATION.json) 核對原 HEAD、index 和 1,185 份檔案。正式 implementation／sequence 23 不變。此候選分支不代表活動控制面。[本批各檔 SHA-256](SHA256SUMS) 不含清單自身。
- Windows canonical、Pixel 7 均 not_run。既有 unknown-journal recovery not_run 獨立保留。A 專屬離線問答 adapter 為相容性欠項，B 真實 AI 在範圍外。無斷電耐久性、正式產品、合併、發布或成果接受結論。未執行 workflow 或接受 ADR。
