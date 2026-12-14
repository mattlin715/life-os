# 0.3.9 fresh 初始化／最小保存：目前程序唯讀證據結算

候選：3b4e90edce9ed9af635f5d65feb7f803a4c4fef2
APK SHA-256：14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca
本次 ZIP SHA-256：009b0544341f318518b82f7bd6eef8f70bd945bacddcd16196fcc53ef65cf04c
DB SHA-256：c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f

## 已完成的直接核對

- 本次 ZIP 73,364 bytes，CRC、附帶校驗檔及先前 console hash 相符；106 個檔案中清單列出的 105 個 hashes 全數相符。
- 25 筆原始 ADB 命令均 exit 0，無 timeout 或 wrapper error；沒有 force-stop、start、clear、install、uninstall 或 replay。
- 同一個 user 0／UID 10246、同一 profile a74e1dc527b10e0d8f039a8c12c3e68e；程序 PID 32337／birth ticks 18917112 與第 04 段觀察一致。
- 程序 FD 261 持有首次初始化的原鎖 inode 872191、device 65082 (fe:3a) 的 kernel FLOCK WRITE；原生目錄及 DB、receipt、lock 檔案身分相符。擷取前後 names、identities、hashes 不變，匯出 bytes 與裝置 hashes 相符。
- 匯出 DB 用 ro&immutable=1、query_only=ON 分析；user_version 15001、integrity_check ok、foreign_key_check 無違規。128 個 schema objects manifest 與首次空 DB／receipt 一致，分析前後 DB SHA 不變。
- 一筆片刻內容精確為「合成測試片刻：fresh-20261215」，revision 1，user authorship；內容 digest、UTF-8 byte_length 及既有 experience_entries 相容投影一致。
- 一筆理解，標題「合成理解」，正文「這是乾淨初始化後的合成測試。」，revision 1、user author；ordinal 1 的 start/bound 來源精確綁定上述片刻與 revision。
- 恰有兩筆 operation receipts，moment_create 及 u_create，均 committed、result_removed=0，結果 IDs 與真實業務圖相符，無 pending operation receipt。
- 其餘 15 張業務表為空；沒有額外理解修訂、followup、刪除或舊資料。schema_migration_receipts 及 v5_compatibility_write_guard 仍 0。原 fresh receipt 與 database_contract 的 profile／初始化時間未改。

## 歷史中斷與不可補造的限制

原首次初始化 ZIP：e67f9090948e32e091bf1198a91e020aa83831da0db2e51fa73dab0642d32ee6；已獨立核對初始化時 26 張業務表皆空。

第 04 段 ZIP：d451ea2f91a589f14bf390e3c745cd9be5af540aaab6bc25184e4d65205ea155；9 筆唯讀命令 exit 0，因原程序 PID 21463／birth 18738793 已改變而停止。STOP.json 證實未嘗試 force-stop 或 start，未擷取保存後／停止前 DB。這不是已證實的 App 缺陷。

本次只能直接證明：不同於首次初始化程序的現有程序持有原鎖、原 profile，且目前 DB 中存在精確合成內容與 committed receipts。缺少配對的保存後／停止前快照，因此不能宣稱曾核對停止前後 DB bytes 完全相同，也不將目前快照冒充歷史快照。

使用者先前曾回報兩筆保存成功及手機停止／冷重開成功；確切停止／重開方法、目前 UI 對兩筆內容的實際讀回確認仍待補充。不得由 PID 改變推定原因或宣稱已完成受控 force-stop 驗證。

舊 unknown-journal recovery、完整 Android P0 負向／R1／生命週期矩陣、Windows canonical、跨平台斷電耐久性維持 not_run。首次初始化階段的 ADB 黑圖與 PowerShell 原失敗紀錄不改寫。本輪不新增裝置操作，不修改產品、工具、workflow 或 Git，不宣告 completed。

## 證據索引

- ZIP_INTAKE.json：ZIP 接收／hash 與清單核對。
- DB_AND_NATIVE_ANALYSIS.json：逐項 DB、receipt、程序／鎖核對及限制。
- COMMAND_INDEX.json：25 筆原始命令與實際 exits。
- normalized-entry-copies/05-readonly-after-process-change/：保留檔案 bytes 的副本，僅將 Windows ZIP 路徑分隔符對應為 Linux 目錄；原始 ZIP 不改寫。
- 本 session 的 received-first-init/ 及 received-phase04/：先前已接收的原始證據與分析。未將任何新分析補寫進舊原始紀錄。
