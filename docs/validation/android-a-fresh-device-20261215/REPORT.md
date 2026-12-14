# 結果、失敗及證據界線

## 操作與 actual exits

裝置操作由使用者在其 Windows ADB 執行；Cloud 只讀取回傳檔案及匯出 DB。實際型號 ASUS_AI2302、API 35、ABI arm64-v8a、kernel aarch64、Android user 0、run-as UID 10246。既有 ADB 1.0.41／37.0.3-16887417 與 Windows 核心 10.0.26300 來自前段使用者 console，不假稱三份 ZIP 含新的 `adb version` 原件。這不是 Windows canonical `scripts/verify.ps1`。

| 範圍 | 原生命令 | exit 0 | exit 1 | 實際狀態 |
|---|---:|---:|---:|---|
| 首次初始化 ZIP，包含早期兩次前檢停止 | 85 | 82 | 3 | 保留原失敗；完成一次更新、一次 clear、一次首次 start 及 03b 唯讀續接 |
| 第 04 段 | 9 | 9 | 0 | 程序已改變，guard 在 force-stop/start/DB export 前停止；不是冷重開完成 |
| 第 05 段 | 25 | 25 | 0 | 純唯讀擷取現有程序、原鎖、檔案及 DB |
| 合計 | 119 | 116 | 3 | 不把不同階段或缺件抵算為完整 PASS |

三筆 exit 1：最初 USB unauthorized 是真實前檢失敗；另兩筆 `pidof` 在 clear 後、首次 launch 前 stdout/stderr 都空，為預期無 App 程序。PowerShell 自身例外與 UI 記錄 guard 不是原生非零 exit，不混入上述計數。

### 時序與保全

1. v1 前檢遇 unauthorized，未清資料。使用者允許 USB debugging 後，第二次 get-state exit 0，但 helper 的 VoidTaskResult/Trim 例外停止；v2 用 `$null = ...GetResult()` 避免把 void task 結果送入 pipeline。v1/v2 原 native bytes 保留；完整 PowerShell 原 exception raw 檔未保存，只有當時聊天文字。
2. v2 完成唯讀前檢，確認原安裝 0.3.8/vc9 與固定 0.3.9 APK。第 02 段 `install -r --user 0 --no-streaming` 一次、exit 0；APK bytes 再核對後，`pm clear --user 0` 一次、exit 0/Success。未卸載，UID 保留；清除後無程序，原生根 entries=[]、舊 A/操作材料未見。
3. 第 03 段在原生根仍空、無 PID、固定 APK 的條件下 `am start -W` 一次、exit 0/Status ok。READY 提示收到空白，記錄腳本停止；使用者稍後確認 Today 正常無儲存錯誤。03b 只是續接同一 PID 21463／birth 18738793，不重新 start。使用者點過記下片刻但未保存，RAM 草稿 banner 不當作舊資料還原。
4. 首次匯出 DB 430080 bytes，hash `eae6052645e29f1d2982a30f174acd212aadf574b961ccf5e51c1e6869c3e4bc`。唯讀核對 26 張業務表全 0、schema 15001、128 schema objects、完整性 ok、無 FK 違規；direct_fresh profile 正確。這是既有 package 授權清除資料後的首次 A 初始化，不是首次 Android package 安裝；僅就觀察窗口未見舊 A 資料還原。
5. 使用者保存指定合成片刻與理解，各一次並回覆「兩筆成功」。後來補充曾由系統 App 資訊按強制停止並確認，再由桌面圖示重開。該手動操作沒有同期 ADB stop/start 紀錄。
6. 第 04 段看見 PID 32337／birth 18917112，與原程序不同，故在任何 stop/start/DB export 前退出。缺少保存後／停止前配對快照，不反覆重跑或補造。另一次僅執行載入入口而本地 .ps1 不存在的 Windows 錯誤，留在聊天，無獨立 raw error 檔；並未執行第 04 段 ADB。
7. 第 05 段捕捉相同 PID 32337／birth 18917112，FD 261 對應原 lock inode 872191、dev 65082=fe:3a、0600、size 0、nlink 1，kernel FLOCK ADVISORY WRITE。捕捉前後身分、names、hashes 相符，三份匯出各自匹配裝置 hash；沒有新的 stop/start/clear/replay。
8. 使用者後續明確確認片刻及理解仍在、可開啟讀回、內容正確，並提供 Today 照片。該照片能看見合成片刻與「確認保存結果（2）」入口；理解詳細畫面與 force-stop 動作依使用者文字，非工程遠端目視。照片原件 bytes 未另取得，不虛構 image hash。ZIP 中兩張原 ADB 截圖全黑，原件照存，不拿它們作 UI 成功證據。

## 目前 DB 的獨立唯讀核對

以 Python stdlib SQLite `mode=ro&immutable=1`、query_only 讀取上傳的匯出 DB，不是從 Cloud 開啟手機 DB。分析前後 SHA 相同：`c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f`。

- user_version=15001；integrity_check=ok；foreign_key_check=[]。
- schema objects=128，manifest `a8d383bfd708933a0f980a2bc6351feb80228e6d5180cd2680b027965151ae20`，與候選及首次空 DB 相同。
- 一筆片刻正文 `合成測試片刻：fresh-20261215`，revision 1、user authorship；UTF-8 byte_length、內容 digest、head/content/provenance 關聯及 experience_entries 相容投影一致。
- 一筆理解，標題 `合成理解`，正文 `這是乾淨初始化後的合成測試。`，revision 1、author=user。其唯一 ordinal 1、role=start、state=bound 來源精確指向該片刻及 revision。
- 恰有兩筆 operation receipts：moment_create、u_create，皆 committed、result_removed=0，結果 IDs 與業務圖相符；pending=0。這是業務圖的兩次合法保存，receipt metadata 亦按契約存在，不把合法 metadata 當成額外業務寫入。
- 26 張業務表中 11 張非零，其餘 15 張為 0；沒有額外 revision、followup 或刪除。schema_migration_receipts、v5_compatibility_write_guard 皆 0。
- 原 fresh receipt 522 bytes、SHA `1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1` 未變；profile `a74e1dc527b10e0d8f039a8c12c3e68e`、initialized_at `2026-12-14T17:12:40.513Z` 未變。

完整 rows、IDs、counts、kernel proof 與來源界線在 analysis/ 的原保存報告及 device/ 原 bytes 中。既有分析中的 pending 欄位保留當時原貌；後續使用者確認另存 supplement，不改寫歷史。

## 結論分級

| 主張 | 證據層級 |
|---|---|
| 首次初始化得到空白、合約相符的 A profile | 實際 clear 前後/launch 前根目錄記錄、首次原生檔案與 DB 獨立唯讀核對 |
| 最小保存內容、來源、receipt 正確 | 匯出 DB 原件與使用者保存確認 |
| 使用者從系統強制停止並重開，內容仍可 UI 讀回 | 使用者明確操作說明／確認；部分 Today 照片在聊天中 |
| 新程序持有原鎖／profile，現有保存資料正確 | 原生 PID/birth、FD/FLOCK、原檔 stat/hash、現有 DB |
| 停止前後保存 DB bytes 完全一樣 | **缺配對前像，不成立／未驗，不補造** |
| 獨立完整 on-device S3-success | **未輸出專屬事件**；候選 admit 路徑有完整 verify_all，程式路徑支持與 DB 離線量測分列 |
| device connection-only PRAGMAs | 未獨立擷取，不用 Cloud SQLite defaults 代替 |

## 未驗與非範圍

完整 Android P0 負向／sidecar／身分拒絕、R1 journal 與程序中斷恢復全矩陣、舊 unknown-journal recovery、裝置 receipt ACK 遺失／未知結果／容量完整矩陣、背景／程序死亡／斷電耐久性、Windows canonical 仍保留 not_run。舊 Linux host 正向與 unknown-journal 原記錄不改寫；Linux PASS 不抵算 Android 或 Windows PASS。本次僅有 native 觀察與限定旅程，不把合作式 FLOCK 說成 mandatory lock 或抗 same-UID/root 非合作攻擊。

完整 v15、A 專屬問答 adapter、真實資料、production、R3/ADR 受限能力不在本次接受／發布範圍。Windows canonical 是獨立正式收尾 gate，不是 Android 開發技術前置。

## 本次整理／發布檢查

沒有新裝置操作、native/caller/host 基線測試或 APK build。只做封存 CRC/hashes、公開副本 mapping、既有來源／APK hashes、唯讀 DB 內容與正式 checkout 保全核對。初次整理對來源 manifest 中不存在於 publication checkout 的 dist 產物讀取失敗，實際 exit 1；五份產物在原封存 apk-source 完整且 hash 相符，後續從該原位置核對，不生成或回填。詳 PUBLICATION_PROCESS_NOTES.json。先前 Cloud 解 Windows ZIP 反斜線路徑造成的分析檔查找 exit 1 亦留在原 phase04 analysis，與裝置失敗分列。
