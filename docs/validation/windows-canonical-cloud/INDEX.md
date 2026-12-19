# Windows Canonical Cloud Verification

**正式 repository verification 已登記 passed／exit 0，停在 validation／35。** 活動 sprint 為 `a-f1-host-feasibility-20261128`，review cycle 2/3。正式 Theory Alignment Review、Sprint Report 仍 pending，manual UI 仍 not_run。未進入理論審閱或終態。此分支根目錄的 .ai 是歷史 R3／56，不能拿來恢復活動工作樹。

[最終狀態](formal/35/WORKFLOW_STATE.json) · [事件](formal/35/EVENTS.jsonl) · [正式工程報告](formal/34/ENGINEERING_REPORT.md) · [保全對照](preservation.json) · [來源重建與免費條件](SOURCE.md) · [本目錄雜湊](SHA256SUMS)

## 三次獨立的標準 GitHub-hosted Windows 執行

各 run 都是新 VM，attempt 均為 1，沒有重用先前執行記號。正式命令始終為 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`。下表分列原命令、執行後來源檢查與整體 job。

|來源版本、run 與執行 commit|canonical exit|後驗 exit|job 結果與證據|
|---|---:|---:|---|
|25 · [50491489088](https://github.com/mattlin715/life-os/actions/runs/50491489088) · [5e685c77de2a006ec497d6177522fd74e7b1ee91](https://github.com/mattlin715/life-os/commit/5e685c77de2a006ec497d6177522fd74e7b1ee91)|1|0|failure · [來源核對](runs/50491489088/attestation.json) · [stdout](runs/50491489088/decoded/stdout.log) · [stderr](runs/50491489088/decoded/stderr.log)|
|30 · [50492738759](https://github.com/mattlin715/life-os/actions/runs/50492738759) · [c52d4fd5ba1043aec9fe80e7963d8344e5d6a194](https://github.com/mattlin715/life-os/commit/c52d4fd5ba1043aec9fe80e7963d8344e5d6a194)|0|1|failure · [來源漂移](runs/50492738759/attestation.json) · [stdout](runs/50492738759/decoded/stdout.log) · [stderr](runs/50492738759/decoded/stderr.log)|
|34 · [50495564430](https://github.com/mattlin715/life-os/actions/runs/50495564430) · [1483269f8408ff2ba89aa501c61e859443150b04](https://github.com/mattlin715/life-os/commit/1483269f8408ff2ba89aa501c61e859443150b04)|0|0|success · [來源核對](runs/50495564430/attestation.json) · [stdout](runs/50495564430/decoded/stdout.log) · [stderr](runs/50495564430/decoded/stderr.log)|

### 失敗如何收斂

1. 首次 [99 項工作流程測試中 47 項通過，52 項失敗](runs/50491489088/counts.json)。Windows 的自我終止回報 status 1 與 signal null。原測試只接受 POSIX SIGKILL。未執行的後續步驟不計入。官方登記 failed。合成子程序新增 test-only 觀測，保留真實終止。要求 PID、信號及精確斷點符合且呼叫未返回，拒絕一般錯誤、退出碼替代與不符的紀錄。POSIX 分支維持原斷言。保留 [Linux 5 項直接回歸](checks/linux-probe/stdout) 與 [倉庫契約](checks/linux-caller/stdout)。
2. 第二次 [原命令全部步驟執行](runs/50492738759/counts.json)，但後驗在 src-tauri/gen/schemas/capabilities.json 首次不符時中止，沒有將該次登記 passed 或捏造非零 canonical exit。對照 [原清單](formal/revision2/before.json) 與既有 v15-understanding-a.json，僅補 Tauri 生成的 Android main 空權限條目。既有內容逐 byte 保留，推導結果與本次 Windows 後驗實測雜湊、既有正常版建包目錄原檔相同。未重新建包。保留 [桌面投影契約](checks/desktop-projection/stdout) 及 [Founder 契約](checks/founder-projection/stdout)。
3. 第三次完整執行在 Windows Server 2022 Datacenter x64 10.0.20348、映像 20261213.394.1。Windows PowerShell 5.1.20348.6016 執行原命令。PowerShell Core 7.6.11 用於環境準備。Node 24.18.0、pnpm 11.10.0、Rust／Cargo 1.96.1、Git 2.56.1.windows.2、Visual Studio 17.14.37930.15。詳 [job 日誌](runs/50495564430/job.log)、[結果](runs/50495564430/decoded/result.json) 與 [命中數](runs/50495564430/counts.json)。

|最終 Windows 實測|通過命中|
|---|---:|
|Workflow 契約|100|
|Founder dogfooding／Founder v5／ordinary v5|31、1、3|
|Android M1／M2-A／M2-B／M2-C|9、11、11、21|
|Vitest|63 份檔案，613 項|
|Rust default|274 + 12 + 8|
|Rust no-default SQLite 拒絕|33|
|Rust desktop-schema-v5 啟動|10|
|Rust founder-schema-v5 啟動／runtime|10、8|

共 27 個驗證步驟。上述為各命令實際命中，跨 feature 會重複，空的 binary、doc 或 filtered target 在 counts.json 逐項保留，不以零命中抵算。另核對 64 筆真實子程序終止觀察，已含在 workflow 測試中。TypeScript、前端建置、Rust checks、工作流程檢查、空白、編碼、敏感檔名、Markdown 與 Constitution diff 皆完成。Rust 對 EMPTY_V4_BASE_SCHEMA 的未使用警告保留。

## 正式登記及保全

- 25 → [26](formal/26/WORKFLOW_STATE.json) 登記首輪失敗。27 → 28 走第一個有界修訂，29 登記更正報告，30 回到 validation。31 → 32 走第二個有界修訂，33 登記更正報告，34 回到 validation。
- 最終 run 的三次核對均符合 1,246 份檔案、Git 完整歷史、控制面與正式 digest `a0d535f01c3cd201e604ad86c420ff29237cb0c49ae1201b89a8c1d9a0d27679`。回到 Cloud 單一 writer 再核對既有 index、無衝突、未變的來源及事件後，執行 [record-verification](formal/logs/op35/command.json)，再核對 [validate](formal/logs/validate35/stdout.log) 與 [status](formal/logs/status35/stdout.log)，均 exit 0。
- [正式 35 清單](formal/35/manifest.json) 相對正式 25，1,241 份不變，兩份工程修正、工程報告、state 與 events 各有變更。34 到 35 只有 state 與 events 變動。所有正式操作均經原入口，十筆新事件逐步核對舊前綴。各序號 [快照](formal) 及 [命令與 exits](formal/logs) 分列。R3 保全 17/17。正式 HEAD、branch、index 維持原值。未更動版本政策、裝置、APK、資料契約、ADR、治理狀態機或原 verifier。
- 本次授權限專用分支。公開倉庫使用免費標準 runner，三次 Actions artifacts 查詢皆 0。未使用額外付費服務、付費儲存、私人鏡像上傳或新增權限。權限查詢 403 及執行中日誌暫不可用均未當成驗證結果。CLI 的日誌暫時下載位置受限，改用 GitHub 連接器讀回已完成的工作日誌。job.log 為連接器回傳文字以 UTF-8 保存，原 stdout／stderr 則以紀錄的位元組長度及 SHA-256 校驗。
- 每個 runs 子目錄含 run、jobs、artifacts 摘要、工作日誌、解碼後原輸出、計數及來源核對。可於隔離資料夾使用 [decode.py](../../../windows-cloud/decode.py) 讀取 job.log 到未存在的目的地，按 [counts.py](counts.py) 核對分組。無需觸發新執行。SHA256SUMS 涵蓋本目錄除自身外的檔案，讀取 Git 原始 bytes，避免自動換行轉換。
- 來源工具的 Linux 回歸分為 [25](checks/handoff/stderr)、[30](checks/handoff30/stderr)、[34](checks/handoff34/stderr) 三批，各 5 項。測試涵蓋未知檔、硬連結、bytes 漂移、staged 差異、非零退出及日誌缺損。僅用於移交工具。保留正式測試原始輸出中的換行及尾端空白。
