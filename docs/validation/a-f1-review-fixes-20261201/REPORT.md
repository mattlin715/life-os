# A-F1 F1–F3 修正候選 — 2026-12-01（Asia/Taipei）

受審起點 **4c86fef0f02855f9be45c9005e05c3174cf1d8dc**；同一候選 branch `codex/a-f1-host-feasibility-candidate` 追加單一 commit，不改寫既有歷史。狀態為 **修正候選待獨立複審**；不表示完整 A 產品可用／Founder 接受／sprint completed。

## 判定與最小修正

**F1 成立。** 原 `settle_not_applied` 直接 rw open、未重新核對外部 receipt／sidecar／檔案 identity；Tx P 後也未再次檢核該邊界。修正前的 pending settlement 六種變化各發生至少一次 SQLite open，部分還改變 bytes；Tx P→E 六種變化亦違反零開庫／保全。新增 Owner `check_clean`／`open_connection` 統一 poisoned＋preflight；所有 Owner 開庫（含 pending 結案、terminal ack）經相同 gate，寫入開始前再核對。Tx P 關閉後、Tx E 重新開庫前核對，仍只有一個 Tx E connection／一次業務 COMMIT。未知 journal 不轉 rw recovery，也不自動結案 pending。

**F2 成立。** 原 uncertain-COMMIT 分支只接受任一 `committed_*`；合法但指向另一筆理解的 receipt／同 ID 不同正文的圖像都被當成功，讀回失敗後還可提交下一次 mutation。修正為 Tx E 完成完整 S3 後、COMMIT 前捕捉 core＋六張 A table（含 receipt metadata）的確切 logical manifest，僅存在 RAM。`status`／`operations` 在同一 verified read snapshot 比對該預期後像；不符或讀回失敗保留 unknown，阻擋後續 mutation，也不讓其他 terminal ack 改變未釐清的預期圖像。只有讀回／close 成功後才清除預期／unknown。已知完整 rollback＋pending結案與 durable ACK loss 的原流程保留；沒有 payload receipt、持久 replay intent 或重送業務操作。

**F3 部分反證、部分成立。** 受審來源的 `resolved_refs` 已在首版要求一個 start，後續允許無 start；寫入端不需改。精確原路徑：`src-tauri/src/a_f1_transactions.rs`，受審 commit 的 `resolved_refs` 第682–685行；原始測試明列 `writer rejects zero start=true`。缺口在 `verify_graph` 只檢查最多一個 start：形狀合法的首版零 start 被完整 S3 接受。只補首版必須一個 start；不要求首版舊 start 在刪源後仍 bound，不對後續版增加 start 要求。後續無 start、全 removed 後再次修訂均回歸通過。

實際只改三檔：`a_f1_host.rs`（觀察 Owner 實際開庫嘗試數）、`a_f1_transactions.rs`（gate、RAM proof、首版 graph check、受控邊界）、`a_f1_host_tests.rs`（六項新原生回歸）。仍限定 `cfg(all(test,target_os="linux"))` 私有 host；沒有新 app API／IPC／依賴／feature／DDL／治理工具／CI／verifier 修改。

## 先暴露、後修正的原始證據

1. 加入新測試及觀察／故障 seam，尚未加入功能修正。Owner counter 包住實際 SQLx connect；Tx P→E 關閉／重開邊界與 after-pending／after-commit hook 只供合成測試，沒有 admission override。修正前來源留在 regression-before-fix/；不是宣稱零修改的原 commit 直接包含這些 seam。
2. 首次編譯 exit101：測試讀取 private field，改用公開行為斷言；其後 raw fixture 又先碰到 checked-transaction guard，再碰到 immutable trigger。這些測試建置失誤與原 logs／版本均保留，不冒充產品缺陷。受控 raw corruption fixture 最後復原精確 trigger SQL，再通過原 S3，產品 DDL／verifier 未放寬。
3. `regression-before-fix-valid-fixtures`：2 passed／4 failed、exit101；F1 兩組及 F3 完整 graph 缺口已暴露，F2 仍有 fixture錯誤。`f2-before-fix-complete-fixtures`：1 passed／1 failed、exit101；四種 F2 錯配／讀回失敗均完整暴露。ACK loss 正向原本通過。
4. 最小修正後 targeted 六項：6 passed、exit0。最後補充外部 receipt 恢復後只讀證明 durable 結果的斷言，並格式化三檔；最終受影響 host suite **28 passed／1 ignored helper、exit0**。必要 v5 writer caller **22 passed、exit0**。六項已包含在28中，不重複算成34個獨立案例。

每次實際 command、cwd、UTC時間、exit、完整 stdout/stderr 與 SHA 在 RESULTS.json／logs/。零命中的其他 binaries 不算 PASS。最初 Docker 容器尚未 ready 的 exec exit1 亦留原件；待確認 running 後才重試，有別於測試失敗。沒有重跑 Node、已結案治理／原基線矩陣或走讀。

## 舊 unknown journal 與本次新執行分開

parent candidate 的兩份 unknown journal 原件與 `recovery:not_run` 完全不變：u_delete 78488 bytes、前8bytes全零、SHA d6d7554b235e8bf8b3eb1a43be402bcd6c94468009f521e067c7b77d69a1a45e；moment_delete 53864 bytes、前8bytes全零、SHA 05dbf9d3c9086d6263b5563702385566fb59c6d12dd2ceca866a8921cce37677。沒有開啟或恢復這些舊 profile、刪 journal 或回寫其 graph。

本次新合成執行在 Tx P 關閉、Tx E 重開後，這兩種操作產生了另一份帶合法 magic 的 native hot journal（分別82432／60928 bytes），所以本次 AX03 14個分支為 recovered_proven。這是不同 bytes／不同執行，不是舊未知 journal 已修復或改判；舊兩項 not_run 持續保留。`preflight` 函式 bytes 與受審來源完全相同；新 F1 的 zero-header journal 負向仍零開庫保全。新舊 journal hashes 與 graph 原件分開列在 RESULTS.json。

## 保全、平台與停止

本次沿用原固定 Debian12 Linux x86_64 rootless image sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65、離線 lockfiles、Rust/Cargo1.96.1。實際 OS／UID／工具／GLib2.74.6／GTK3.24.38／WebKitGTK2.50.6 見 environment.log；Node24.18.0僅版本盤點，pnpm11.10.0沿用既有基線，本輪未使用。沒有安裝、改環境安全設定或改 runner。測試容器已 stop exit0，原件／image／cache留存。

PRESERVATION.json 比較原 checkout 1167個檔案，只有三個授權來源檔變動，其他1164檔完全相同，655保護檔不變；原 index hash不變，mission/state/events與R3 archive／receipts未改。正式 `/workspace/r3-governance-source` 維持 **implementation／sequence7**。其 Git HEAD仍為0e8e464c2a6057ec557f315571f3e9e0c80f550f、候選工作來源與受審SHA逐檔匹配後才修改；未切換正式 checkout。

獨立發布 checkout 沿既有候選commit追加。發布 branch 的活動 `.ai/workflow` 仍為程式基準的 R3 human_decision_required／sequence56，不能當作正式 implementation7、也不能回填操作。Windows canonical、Android build/device/OS/VFS、跨平台斷電耐久性、完整 A UI／IPC、A專屬離線問答 adapter，以及 parent報告所列未驗限制不變。原 GLib exit101 仍引用54634d87ee91fe660d123b084a55f0bb501362a7的原始證據，不以本次 Linux通過抵銷。

RAM exact proof 不承諾程序遺失後仍有未持久化的預期正文／圖像；重啟仍只依原 admission／metadata-only receipt 契約、不 replay。本輪未證明對不遵守 OS owner 的惡意並行檔案替換能達到跨系統呼叫的原子性；測例證明的是已觀察邊界的零開庫保全，沒有新增 lease／通用備份能力。強制 close failure、async cancellation及其他 parent not_run未補驗。

ADR-0013仍Proposed、R3 schema仍未解；沒有接受ADR、推進workflow或completed。停止於 **A-F1 工程修正候選待獨立複審**。
