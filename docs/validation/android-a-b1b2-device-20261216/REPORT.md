# Zenfone 10 B1+B2 首次批次：部分結果與中斷保全

日期：2026-12-16（Asia/Tokyo）。依既有 B1+B2 r1／例行接線修正授權續作；**尚未完成 B1+B2，不作成果接受，不推進 workflow。**

## 已收到並核對的原件

使用者 ZIP：`life-os-b1b2-20261216T152856-b40cc72e.zip`，1,754,539 bytes；實算 SHA-256 `756980438e22756e4f4bec43ab84e3b0282e2e64b9bb95baba35b8aab7a50f0f` 與回報相符。186份內部檔案的大小／hash全部符合原 manifest；native 40組 snapshot manifest的150個檔案也逐一符合。見 `INTAKE.json`、`NORMALIZATION_MAP.json`、`TAR_INVENTORY.json`、`INITIAL_ANALYSIS.json`。

原 ZIP 完整保留在私人 workspace，不改寫。Windows ZIP 中的反斜線 entry 名只在分析副本轉成路徑，逐檔對照記錄；native tar另以 lossless gzip發布，解壓後 raw tar SHA完全相同，非重製執行輸出。該 archive全是本次測試package的合成fixture／程序觀測，未含硬體serial；含個人系統狀態列的原 screenshot只保留私人原件與公開hash，未發布pixels。整個含serial的原ZIP沒有直接放進公開repo。

初次多份解壓副本造成 Cloud ENOSPC，已保留處理說明；只移除可從完整原ZIP恢復的重複／中斷分析副本。原件hash、全部186個entry及後續解壓校驗均相符。另對既有可再生建包中間產物清理、舊unstripped library做可逆gzip並實算roundtrip hash；signed APK、source、原 logs及復原材料沒有刪除，見 custody records。

## 裝置實際結果

固定實際安裝：原0.3.9主App未更新；Proof r5與runner r7的安裝／phone APK hashes符合先前綁定。Native run的fixture UID10332與主App UID10246分離；原生及UI instrumentation的adb exits都為0，但各自的 `INSTRUMENTATION_CODE`／案例結果未通過，沒有把adb exit0算PASS。

| 案例 | 實際結果 |
|---|---|
| R01 | PASS：R0零開庫保全；R1自然journal引擎rollback後業務前態相符；另一次commit-before-ACK中斷只讀回一次已提交效果，不replay。 |
| R02、R03、R04 | REFUSAL_PASS：外部錯誤S0零開庫；內部錯誤經實際rollback後S3拒絕；未知／額外側檔保全。 |
| R05_OS、R05_SQLITE | REFUSAL_PASS：真實另一程序OS鎖及SQLite contention；前者0open，後者1open、無recovery，檔案未變；受控SIGKILL的歷史exit與本次worker對應。 |
| R06_FK、PROJECTION、RECEIPT、GRAPH | REFUSAL_PASS：實際recovery_attempted、2次SQLite open，再由現有S3 verifier拒絕；沒有Ready或post-validation mutation，保留恢復前後材料。 |
| R07_MIXED | REFUSAL_PASS，S0拒絕且0open。 |
| R07_RACE | FAIL：worker寫了start／returned FAIL，但沒有到pager crash checkpoint；parent等待逾時。 |
| B1_OWNER、B1_RECEIPT、B1_PENDING | not_run，native suite在R07失敗後保全停止，未把未執行的3項計入通過。 |
| 原App UI | `shortMsg=Process crashed`、`INSTRUMENTATION_CODE: 0`。只有初始DOM／screen／PROCESS及before-ui三檔，沒有ledger、LIFECYCLE、UI_SUITE或after DB；原因仍待postmortem資料。不能補造報告或推定零保存。 |

共12個native parent cases有紀錄，其中11個PASS／REFUSAL_PASS、1個FAIL，另外3項not_run。這11項保留，下一次不重跑整套。native archive裡多數 `crash`／signal6是已授權的故障注入，與R07未達checkpoint及主App未知crash分列。

原App在native執行前、native結束後、UI開始前的DB／receipt hashes仍為既有 `c89f88a5...d42f3f`／`1b9aaba2...fa84c1`，原鎖／檔案身分亦相符。**UI之後沒有成功取得snapshot，因此目前舊資料及新效果的最終狀態仍待只讀觀察；ledger缺席不是零效果證據。**

## R07原因與工程修正

原 `worker()` 在分辨mode之前先 `reopened(root)`；這個constructor會取得合作OS鎖。R07的reader已持該鎖，預定「不合作的競爭producer」因而在準備階段先被擋下，未進pager。這是測試接線問題，沒有反證產品reader拒絕行為。

新增僅在 `cfg(test)`／Android proof feature下的fixture-worker preparation，共用到實際Android worker和新host回歸。**只有固定 `raw_hot_race` negative producer**不取合作鎖；其root仍來自測試package的新fixture，沒有產品handle或新renderer input。其他worker仍完整reopen；產品reader／writer／R0/R1／schema／正式身分與信任根不變。

先保留原constructor行為重現：新回歸命中1，Rust actual exit101，`storage_busy_preserved`；修正後命中1、exit0，真實child寫出自然journal並SIGABRT，reader仍在1次readonly open後拒絕，無rw fallback／recovery，所有材料保留。Raw命令、logs、fixtures在本目錄。Red driver最初一次因既有容器停止而exit1／0 tests，保留；啟動同一既有pinned容器後才執行red。Red metadata的scope誤沿用舊「six callers」字樣，原件未改；實際filter／命中均只有這1個新case，沒有抵算舊六項或重跑整輪基線。

新proof ARM64 library cross compile exit0（完整warnings保留）。**尚未重新建APK或部署此修正**；手機目前仍是Proof r5／runner r7，不能用其舊hash宣稱已包含修正。等UI crash根因確認後，合併必要接線與限定剩餘案例入口，再按既有授權建包／發布／續證。

## UI下一步：只讀postmortem

`Collect-Postmortem.ps1`重新核對已授權serial／user0／API35／ARM64、三個已安裝APK hashes及UID後，僅取得主App與R07 worker的**PID+UID雙重過濾**既有logcat、具名package exit-info及目前檔案觀察。讀目前仍可取得的scope內完整緩衝，不清log；緩衝可能已輪替，空白不等於沒有crash。

若主App已在跑，保留logs但不停止程序、不宣稱quiescent export；未知側檔／身分變化同樣停止。僅在main process缺席、原檔案inode/dev/UID/mode與預期相符、三檔穩定時copy bytes；之後再次核對PID／hash／身分。任何當前DB與baseline差異都等offline分析，不自動restore、replay或解決receipt。

Collector沿用同一no-shell二進位收證wrapper，修正原wrapper只回stdout、help可能在stderr的接線。初稿因此exit1已保留，舊mock負例當時未核對精確原因，未據此宣稱有效覆蓋；修正mock判準後最終4／4（quiescent、live main、unknown sidecar、wrong APK），外層exit0；全部為Linux PowerShell inert fixture，真實device commands0，非Windows canonical／Android PASS。

本輪Cloud未操作手機。正式 `/workspace/r3-governance-source` 的1185檔、index、R3 archive／receipts及implementation／23保全不變。Windows canonical、Pixel7、舊unknown-journal recovery not_run、停止前快照缺件、A離線問答adapter及B真實AI仍分列；不登記approved／completed、接受ADR、merge或release。
