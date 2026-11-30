# A-F1 工程候選結果 — 2026-11-30（Asia/Taipei）

停止於 **A-F1 工程候選待獨立審閱**。已有 Linux host 合成候選與工程自身未修改原型走讀證據；不是 A 產品完成或 sprint completed。兩個真中斷 journal（u_delete／moment_delete）的恢復路徑維持 **blocked_preserved / not_run**，沒有刪側檔、放寬 admission 或重播業務操作。

## 來源、核定與控制面

程式基準固定 `0e8e464c2a6057ec557f315571f3e9e0c80f550f`；正式受審計畫 `c0c0b4640121a7f12bc2ac51b3f2c44164c9dbec`，原授權及官方操作原件在 operations/。原工程 checkout `/workspace/r3-governance-source` 由官方命令依序登記 plan approved（seq6）、進入 implementation（seq7），兩次 exit0，原 event prefix 完整。此後沒有 workflow mutation，沒有修改活動 ENGINEERING_REPORT 來宣稱通過。

發布使用獨立 checkout／新 branch `codex/a-f1-host-feasibility-candidate`；該 branch 的 `.ai/workflow` 仍是程式基準中的 R3 `human_decision_required / sequence 56`，**不是目前活動 implementation / sequence 7**。operations/ 內 state/events 只是只讀證據副本，不可回填／執行來重做 R3 或 A。不要在候選 branch 執行 workflow。

既有 reviewer receipt 固定 commit `cbc5e2c3f0707520fb980e152892e36859e8782f` 的原 bytes 已核對 SHA-256 `feda1adb196035cc3b314418e97d3ed79253230988724c295d071a72f29e089f`；本輪不再重查。Founder 既有「理解符合期待」只針對交接理解，不是成果接受或實作授權。實作依另行明確核定計畫及候選 Git 授權，兩者分開引用。

## 實際差異

六個 tracked Rust 檔與四個新增 source/schema 檔見 SOURCE_BINDING.json／TRACKED_PRODUCT_DIFF.patch。先從 v5 writer 機械抽取 Create/Update/Delete 私有 core，保留原 verifier、lifecycle、reconcile、Import 與 v5 caller gates；在 A 存在前先跑完適用146次 caller 回歸。A 不加入 v5 accepted list，不雙寫 authority。

A 為 `#[cfg(all(test,target_os="linux"))]` 的 private host feasibility 模組，沒有公開 App／IPC／產品 UI。獨立 A 15001 database_contract、精確 object manifest、理解 head/revisions/refs、metadata-only receipt。完整 S3 納入 v5 core／四類 artifact projection／歷史空範圍／lineage／provenance／A graph，沒有略過舊 checks。四個 artifact writer 的修改僅開放私有 pure-check visibility。

Tx P 只保存非正文 pending metadata；單一 Tx E connection 同交易處理 core/A/guard/receipt 與 postchecks。native RAM handle 凍結輸入，同 handle 相同輸入並發共享結果；異輸入、舊 handle、op_id 重送與 stale CAS 分開拒絕。未知 ACK 只能查狀態／明確結案，沒有自動 replay。typed operations/status/read 皆通過 admission，read-only BEGIN 提供一致 snapshot；關閉 SQLx worker 前持有 OS lease。

初始化只在新合成私有 profile，hard-link no-replace 發布 DB／receipt，對已存在 target／mixed 保全拒絕。限定 R1 僅既有 trusted synthetic capability、正常 VFS engine rollback 後完整 S3；不改 journal_mode／locking_mode／synchronous，不做一般備份 restore。SQLite lock／真程序中斷均用隔離合成 fixture，沒有真實資料遷移。

## 觀察與驗證

工程自身 W1–W11 完成，74 組 PNG／HTML／文字，249 action records（含24次中斷後 UI replay、6次操作錯誤）保留。既有 Chromium 156.0.8078.79＋Playwright1.62.0、sandbox 開啟；namespace/seccomp 證據另在 walkthrough/diagnostics/。無安裝、無停用 sandbox、無外部模型連線。WALKTHROUGH.md 是實作前的原始觀察，其「擬 A／尚未 native」屬當時時間點；本報告才描述後續工程實際結果，不回寫原始觀察。

純 v5 抽取先行12命令146次執行；A 之後 caller12命令146次執行、Cargo全exit0；後者外部計數器 exit3 的假零判斷保留並獨立更正。兩階段和跨 feature 重複都不合併成不同案例數。最終 A attempt-08 為22 passed、0 failed、1 ignored helper、exit0。final A 真子程序中斷33 SIGABRT＋2 SIGKILL；handoff只讀完整性29files exit0。所有命令／exits／raw logs／source bindings 在索引；早期exit101與失敗輸出保留，不以最終成功覆寫。

**不宣稱完整 A-X03 恢復全通過。** Tx P 後七種操作 clean reopen；Tx E 前五種已識別 hot journal rollback 到 exact pregraph。u_delete／moment_delete 的原 journal header 不完整，零 SQLite open 保全，after=null。相應路徑停止，無恢復後圖像、無 journal cleanup、無自動重試。見 TEST_MAPPING.md 及 final AX03 graph/admission/raw bytes；整組測試 exit0 是因安全拒絕 assertion 成立。

## 保全與未決事項

PRESERVATION.json：原 HEAD／branch／index 不變；655受保護檔、17既有未追蹤檔、5個活動 mission/review/plan/state/events hashes 不變，1140其他 tracked檔未變。R3 archive／governance receipts、歷史驗證與未決 schema 原封保留。實際差異僅本輪10 source/schema檔和新交付目錄。沒有改工具、CI、verifier、lockfiles、ADR 或 production入口。

固定 native image `sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65`（Debian12 Linux x86_64 rootless Docker）；Rust/Cargo1.96.1、Node24.18.0、pnpm11.10.0沿用基線，GLib2.74.6／GTK3.24.38／WebKitGTK2.50.6。Node／pnpm不在本輪重跑檢查。原環境GLib缺件exit101仍引用 baseline SHA `54634d87ee91fe660d123b084a55f0bb501362a7`，不改寫為通過。

Windows canonical／Android／斷電耐久性等仍 not_run；A專屬離線問答adapter未實作、UI/IPC未實作，其他精確限制見 FAILURES_AND_LIMITATIONS.md。不接受或改狀態任何 ADR；ADR-0013 Proposed／R3schema未解。不登記 completed，不推進 workflow，不宣稱 Founder 接受。後續獨立審閱應先評估兩個停止的 journal 路徑、v5抽取等價、S3完整性、SQLx lease/close及receipt狀態契約。
