# Zenfone 10 刪除案例證據與正常版交接

[來源版本 9404e2e10849efa43314109b9b4255dad3beab5a](https://github.com/mattlin715/life-os/commit/9404e2e10849efa43314109b9b4255dad3beab5a) 已綁定診斷 0.3.14／vc15、r12 及正常 0.3.15／vc16。本次只追加實測證據、正常版更新控制器與模擬回歸，沿用原簽章和既有 APK。未重建或變更產品。

## 兩個需要分開審閱的結果

- 裝置內 A-E4-A-E5 已留下 [case PASS](device/ui/UI_SUITE.json)、[檢查點](device/ui/CHECKPOINTS.jsonl)、[重建後 DOM](device/ui/05-after-deletion.dom.html) 及前後 DB 快照。已完成本次新理解的實際刪除和 Activity 重建。最後一張 PNG 缺件。裝置內結果不代表整批成功。
- 外部控制器 [STOP](device/STOP.json)，[ADB exit 255](device/057-candidate-ui-instrumentation-once.result.json)，無 stdout／stderr 或成功的 instrumentation 終態碼。Android [退出紀錄](device/EXIT_INFO_32609.log) 明列主程序 32609 APP CRASH。其 [logcat 原文節錄](device/PID32609.log) 顯示最後截圖遇到 DeadObjectException，稍後在 ProductionProbe.onStart 第 316 行呼叫 Instrumentation.finish 時，UiAutomation.disconnect 拋出同類 Binder 例外，程序終止。尚無證據可斷定連線最初失效原因。不得將退出碼改記為成功或以正常版啟動補作原 instrumentation 成功。
- 保留 [0.3.11／r10 的 B1-01 和 0.3.12／r11 的七組](../android-a-b1b2-deletion-20261218/INDEX.md)。九組都有各自的裝置內觀察，分版本供審閱。未合稱單版九組通過。既有原生 15 組未重跑。

## 原始證據與限定判讀

- 原 ZIP `life-os-b1b2-ui-20261218T131348-749ea616.zip`，SHA-256 `44a10be40af7a05ee9ca2ff1d097045965c3113ec23b1e50a49ebf1cb88d7057`，與所附校驗檔和 Windows 紀錄一致。[243 筆清單](device/FILE_HASHES.json)、[94 筆 TAR 檔](device/TAR_HASHES.json)、[60 個命令與結果](device/COMMANDS.json)。命令隱去本機路徑前綴及序號。保留原件，ZIP、完整系統日誌、原始 DB、PNG 和硬體識別不進公開 repo。節錄保留對應行原始 bytes。
- [離線分析程式](device/analyze.py) 只接受指定 ZIP，記憶體載入 SQLite 後開啟 query_only。[執行結果](device/check749.stdout) 核對九份 DB 的 quick_check、外鍵、原有 29 張表逐列保留、原生檔案身分、lock、fresh receipt。更新前及啟動前 DB 與前批末端快照一致。先前 15 筆 receipt 不變。
- [預覽](device/ui/04-preview.dom.html) 為 2 筆出處。更正不重綁，並行修訂使預覽過期，實際拒絕及 not_applied 已對帳。[再預覽](device/ui/04b-repreview.dom.html) 為 3 筆。取消到達原生 abandon，來源仍可讀，未出現額外提交。刪除第一個來源後仍保留另一個來源與自寫內容。[最後來源預覽](device/ui/04c-last-source.dom.html) 為 2 筆出處、1 個導覽。全 removed 後仍可修訂。[理解刪除預覽](device/ui/04d-understanding-preview.dom.html) 為 4 個版本、7 筆出處、0 個導覽。刪除後新理解的業務列及結果識別清除，獨立片刻保留。僅核對契約的邏輯刪除，未驗物理抹除。
- 本輪 11 個已提交 op 及 1 個 not_applied，共 27 筆 receipt。重建時先只讀核對，第二次握手未開放寫入。前後 DB SHA-256 均為 `bf33aeab622054ce4f3123335cd0df87693d46a7446c5ef1e682d09c9b9072fc`。舊版本標籤 [四筆顯示正確](device/ui/00b-receipt-labels.dom.html)。此處的末端快照在程序崩潰前取得。崩潰後靜止檔案比對仍待裝置實測。

## 正常版交接

[控制器](../../../tests/android-a-platform/windows/Install-Normal.ps1) 僅接受已綁定 user 0 單一 profile、既定裝置、主程式及兩個旁掛包的精確 hash。若主程序仍在執行、原鎖、DB、receipt 或其他身分與預期不符，保留並停止。核對靜止快照後只以 -r 同簽升級主程式，再核對一次，僅啟動正常版一次。核對同一 PID、birth、UID、原鎖 inode 的核心 FLOCK 及三個檔案的穩定 bytes。無強停、清除、降版、卸載、instrumentation、點擊或業務重送。保留獨立測試包及其材料。若停止，交回 ZIP 並檢查階段，禁止直接再跑。

- [APK 與控制器摘要](BINDING.json)、[正常版 APK 檢查](../android-a-b1b2-deletion-20261218/normal/evidence/APK_INSPECTION.json)、[資產綁定及診斷 chunk 排除](../android-a-b1b2-deletion-20261218/normal/evidence/verified_assets.json)。未修改分享設定。Drive 父目錄、owner-only、大小與伺服器 SHA-256 相符，未另行下載回核。
- [控制器模擬測試](controller/results.json) 使用 Linux PowerShell 和隔離假 ADB。13 項符合預期，包括 12 項負向測試。正常版裝置更新、啟動、保全及手機畫面待實際回傳。
- [正式區保全](PRESERVATION.json) 維持 implementation／23。舊 unknown-journal recovery not_run、0.3.9 停止前配對快照缺件、Windows canonical、Pixel 7 分列保留。A 離線問答 adapter 仍為相容性欠項，B 真實 AI 不在範圍。未宣告驗收、workflow completed 或 ADR 接受。

[交付檔案摘要](SHA256SUMS)
