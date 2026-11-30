# Engineering Plan

Status: approved

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD reviewed: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest reviewed: ed391a8bfe0af446f5022635cf415976ecfcd8cdbf5e7a5f7103c508eca4d27a
- Created at: 2026-11-29T15:19:13.404008+00:00
- Updated at: 2026-11-29T18:36:33.043671+00:00
- Product Review: approved，限定產品邊界；本計畫已依 Founder 本輪核定。
- Native baseline reference: 54634d87ee91fe660d123b084a55f0bb501362a7

## Approved Product Boundary

沿用 A1–A4、Exact02 與限定 R1。主依據為 docs/handoffs/v15-cloud-20261126/02_DECISION_LEDGER.md、04_CLOUD_ENGINEERING_SCOPE.md 及 originals/exact-design-02/01_CANDIDATE_AND_SCHEMA.md、02_TRANSACTIONS_AND_RECOVERY.md、03_VERIFICATION_AND_STOP.md、04_SQLITE_RECOVERY_ADMISSION.md、05_WRITER_EXTRACTION_PLAN.md。hand-off commit 固定 a9433c4e3a979110e5d159d60e2bfea6a536a1f2；程式固定為 0e8e464c2a6057ec557f315571f3e9e0c80f550f，不改用 latest tip。

PRODUCT_REVIEW.md 依既有 reviewer 原文登記 approved，允許規劃 v5 等價 effects、A 獨立 15001、Tx P／唯一 Tx E、非正文 receipt、限定 R1 合成 host 可行性。本輪 Founder 只授權正式文件及流程登記，保存此 pending plan；未授權 implementation、計畫 approved、產品／工具修改或 Git 寫入。

「禁止真實資料遷移」不排除已核定的 v5 Migration 合成等價回歸。它不增加 A 的 upgrade／import／export／sync，也不重開設計。

非範圍維持完整 A UI、B/C、跨理解來源、AI artifacts 擴張、真實模型／金鑰／資料／profile、真實資料遷移、production activation、Android packaging／裝置／M2-D／036、治理工具修改、ADR 接受及 Git／release。

## Existing Implementation Understanding

schema_v5_experience_write.rs 的 execute_disposable（1626）、execute_direct_fresh（1641）都呼叫 execute_with_adapter（1523），自行 connect、驗證、BEGIN、prepare、commit／rollback、close 及 reopen reconcile。runtime create façade 提交後另從 path 讀回；不能作為 A transaction-local helper，不能先 commit 舊 writer 再補 link。

apply_command（1107）的 Create／Update／Delete 大部分效果已沿傳入 SqliteConnection 執行，是抽取線索，尚未證明可安全用於 15001。prepare_write（1462）、verify_exact_v5_with_origin（346）、verify_experience_database（1442）及下游 origin-specific Pattern／Reflection／Evidence／ContextRecovery checks 必須完整留在 v5 caller。DirectFresh 的 sidecar／readiness／receipt gates 與 Migration 不可混用。

目前 A host、A DDL、private transaction capability、新 receipt 或 R1 產品入口皆未實作。基線通過不等於抽取後等價或 A 完成。

## Affected Modules

下列是未來獨立獲授權後的最小預定面；本輪只寫治理 Markdown，不改它們。

| 類別／實際檔案 | 抽取點或用途 |
| --- | --- |
| src-tauri/src/schema_v5_experience_write.rs | validators 約 111–178；current_source 375；Create 的 insert_source_revision／link_user_provenance／create_source 761–902；依賴收集、失效及歷史 parity／刪除 491、635、904、1052；apply_command 1107 三分支；guard 715／736、projection 272 與真正同構 checks。Import 留原 v5 dispatcher。 |
| src-tauri/src/schema_v5_migration.rs | 在既有 crate／private module 邊界接線，保留 user_version=5、SCHEMA_V5_DDL、manifest 與所有 v5 origin gates。必要 private bridge 不曝露任意 SQL 或 path writer。 |
| 擬新增 src-tauri/src/a_f1_host.rs、src-tauri/schema/schema_a_f1.sql | 私有 host-only A adapter、精確 15001 DDL／verifier、admission、固定操作及測試；不是已存在／已批准實作檔案。優先作既有 migration 模組的私有子模組，不加 app IPC、Android entry 或新 public API。 |
| 擬新增 src-tauri/tests/fixtures/a_f1/ 及既有 Rust test 邊界 | 全新合成 fixtures、真實 journal／子程序故障點；helper 可沿原 crate/test executable，若需新 dependency／feature／runner 改動先停報原因。 |
| src-tauri/src/schema_v5_runtime.rs、schema_v5_founder_activation.rs | caller／readback／activation 回歸面；不預設修改業務語意。 |
| src-tauri/src/android_m1.rs、android_m2a.rs、android_m2b.rs、android_m2c.rs、schema_v5_android_reflection.rs | M1 Migration、M2-A/B/C DirectFresh、Reflection 更正失效／刪除 purge／readback 回歸。M2-C 沒有獨立 tests module，不用零命中 filter 代替覆蓋。 |
| src-tauri/src/schema_v5_direct_init.rs、schema_v5_pattern_write.rs、schema_v5_context_recovery_write.rs 及下游 | 核對 exact verifier 的硬綁與可分離 checks；不直接挪用整包 verifier 到 A，不忽略它對 15001 的拒絕。 |

src-tauri/src/lib.rs 僅在既有私有 test 接線確有必要時列入最小影響，不擴大 generate_handler、capabilities、Android/build 註冊。既有 schema_v5.sql、Constitution、Book Zero、immutable handoff、CI／verifier、Cargo／pnpm dependencies／lockfiles 不為通過而修改。

## Proposed Design

### 等價性先行順序

1. 引用已結案、未改程式的 native 基線；本輪不重跑。
2. 後續獲實作授權後，先只抽 v5 Create／Update／Delete effects；原 dispatcher 等價委派。擬用 apply_create_core／apply_update_core／apply_delete_core，名稱不是既有 API。
3. 在 A 尚未建立前，比較 Migration／DirectFresh 的全部舊 gates、manifest、結果／錯誤分類及 callers；新差異導致失敗先停該抽取路徑。不能用第二份 A 變體遮掩等價問題。
4. 等價性通過後，才建立獨立 A contract／exact DDL／verifier、最小 S0–S3 admission，並驗正常 host 操作。
5. 接 Tx P／單一 Tx E、W-01～03、receipt／stale／重入／刪除；再驗真實 journal／跨程序鎖的 R-01～07；其餘 A-X 映射 host 或明列 not_run。
6. A 建立後完成 A／v5 交叉拒絕，才可合併兩階段證據稱完整 W-04 通過。工程候選仍需獨立審閱，不宣布整體 A/v15 可用。

### 私有、同 connection 的 effects

v5 與 A 各自有完整正向前驗，只在已驗 transaction 內構造私有 typed capability／借用。effects 不拿 path、不開連線、不 commit、不接任意 SQL；IPC 或未 gated connection 不得構造它。不用 skip_verify、relaxed flag、新 A origin 或雙 authority 讓 v5 接受 15001。

共享的固定 SQL／checks 必須真的同構；保留 CAS、strict timestamp、作者／前任、history parity、全部 ordinary／historical 相依失效／purge、guard、projection／content／integrity。不能因 A fixtures 預期某表為空而刪掉安全檢查。若借用、guard、DDL 或下游 checks 無法乾淨保持，停止該路徑並列精確差異。

### Tx P、Tx E、查回

- S3 通過且持同一 native 排他 owner 後，Tx P 的 BEGIN IMMEDIATE 只插入非正文 pending metadata 並 commit；它不寫片刻、理解、關聯或 core guard。未確認 Tx P 結果，不開始 Tx E。
- Tx E 同一 SqliteConnection BEGIN IMMEDIATE，重驗 A exact contract、空 guard、pending/op、完整輸入、來源／目標版次、刪除預覽及 graph，才取得 private core capability。
- moment_create_linked：Create core 加 link；head／refs 不被偷偷改。link 失敗連 Create 一起 rollback，不自動改成單存片刻。
- moment_correct：完整 Update core 的 CAS、失效、provenance、projection；舊 A refs 維持精確舊版，不重綁。
- moment_delete：同交易轉 refs 為 removed、清指標／links／receipt 結果識別，再執行完整 Delete core；StaleRevision／NotFound／失敗使 A 先前清理一起 rollback，不接受 A-only 成功。
- 理解 create／revise／delete 用 A 固定 SQL；刪理解清歷史、refs／links／result IDs，不刪來源片刻／原問答。
- 提交前完成 core 與 A graph 後驗、刪除 scrub、清 guard、pending→committed 一筆 CAS，完整 post-state 驗證後只有一次 COMMIT。Tx E 是唯一業務 durable 邊界。
- durable commit 後由 A gate 查回 receipt 及結果一致才回已存。ACK 遺失不 replay，不能用輸入 digest 重製 request；unknown 保全並阻止新 mutation。

### Receipts 與 concurrency

A receipt 不是 R3 治理 receipt，也不是 v5 initializer／migration receipt。它不保存正文、正文 digest、來源集合、renderer token、預期版次或舊 payload。最多 64 筆未結案、最多一筆 pending、沒有 TTL／覆蓋未知；只有明確核對 terminal 才結案刪除。刪除結果識別同 Tx E scrub，失敗不得提前清。

pending 依 owner 可能 in_progress 或 unknown；not_applied 只在確證 rollback／已排除舊 writer 且完整 S3 證明沒有在途效果時成立。committed 查回區分 current／superseded／deleted／result_removed；not_found 不能推定未保存或允許重送。

A-X04 reviewer 原文：

> 同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。

### 限定 R1

S0 為 bounded、非 SQLite 的路徑／identity／header／receipt／sidecar 預檢，不透過 SQLite catalog／pragma 決定准入。取得既有 OS lock 後重查；既有 profile 不補建或替換 lockfile。

S1 對 Vacant、clean、mixed、未知 journal、WAL／SHM／super-journal、contention 分類；mixed／未知保全，不 open。clean 走 normal-locking read-only/no-create 完整 S3；唯讀途中要求 rollback／出現側檔時停止，不自動切 rw。

S2 只在已核定的受控 A 合成原件、匹配的單一 DELETE journal 及信任條件成立時，以 normal VFS rw/no-create 讓 SQLite engine rollback；不改 pragma／DDL、attach、業務資料或 receipt，不手清／搬 journal，不自動重試。BUSY／LOCKED／corrupt／未知即停。

S3 完整核對 exact schema、identity／manifest、guard、FK／integrity、core provenance／projection、A 六表／links／receipts；全部通過才 Ready。引擎可能先改原件再 S3 拒絕，須記 blocked_after_recovery_attempt 與實際 bytes 變化，保留恢復後現況、不自動修復。不是業務 pending 的 replay，也不是通用備份／跨機 lease 框架。

## Alternatives Considered

- path façade commit 後補 A link：破壞唯一交易，拒絕。
- 複製另一份 core writer、放寬 v5 verifier 或混用 authority：無法證明等價且易漏 gates，拒絕。
- 先做 UI／IPC／Android feature 註冊：不是驗 host 原子性所需，排除。
- 以假 journal、process Mutex／lockfile 存在、mock DB 代替真實鎖／崩潰：不能證明契約，排除。
- generic backup／自動修復／TTL 清 unknown：超出限定 R1 及 agency／receipt 規則，排除。
- 保持私有固定 effects、獨立 exact gates、最小合成 host 切片：作為待審方向，尚未實作。

## Data Lifecycle Impact

本人理解 append revision、精確 refs、明確 follow-up link；更正來源不重綁舊 refs。刪源轉非內容 removed 並清系統副本與指標；本人理解文字可保留。刪理解清全部 revisions／links／results，不刪片刻／問答。程序草稿不持久化，重啟只讀已存與可查 metadata，無 replay。實際 native 證明仍待後續實作。

## SQLite Or Migration Impact

A 15001、單一 authoritative A DB、獨立 contract／manifest／verifier；不得加入既有 v5 accepted list 或雙寫 authority。core table／guard／trigger 的精確相容性仍待證。現有 v5 Migration 合成回歸保留；沒有真實資料遷移、A upgrade／import 或 production profile 啟動。限定 R1 僅 engine rollback，不變成一般 restore。

## Provenance Impact

維持原有 source revision／作者／前任、legacy／normalized 歷史 parity、ordinary dependencies、失效與 parent-delete 行為。理解 author=user，refs 指精確來源版次，link 不成為 Evidence。沒有將 AI 候選升格為本人確認內容；A 不新增 AI artifact 持久化。

## Historical Context Impact

不開啟新歷史分析或跨理解來源。原 v5 歷史清理／一致性 checks 即使在合成 A 中預期空也必驗；R3 未決 schema、事件與驗證留原 archive，不被 A 產品批准解決或繼承。

## Consent Impact

無新的 consent 政策或背景處理。本人明確操作、stale 重新確認、刪除告知與 terminal 結案語意沿用。本人自寫摘錄可能保留於理解的既有告知不改，不能宣稱刪源會刪掉所有本人文字。

## Provider Transmission Impact

none：範圍為離線合成 host，無模型／API key／provider 呼叫、歷史外送或 debug payload 傳輸。既有 caller 回歸不授權連網 Pilot 或真實模型。

## Import And Export Impact

無 A 理解匯出／匯入、升級／同步擴張。v5 Import 分支留原 caller，含 batch rollback 回歸；它不成為 A import 入口。既有片刻 export 範圍／刪除不得復現內容的限制不變。

## Test Strategy

### 已保存基線，不在本輪重跑

完整受審 SHA：**54634d87ee91fe660d123b084a55f0bb501362a7**。

https://github.com/mattlin715/life-os/blob/54634d87ee91fe660d123b084a55f0bb501362a7/docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md

程式基準仍 0e8e464c2a6057ec557f315571f3e9e0c80f550f；Linux Debian 12 rootless Docker；Rust/Cargo 1.96.1、Node 24.18.0、pnpm 11.10.0；GLib 2.74.6、GTK 3.24.38、WebKitGTK 2.50.6。容器已停止，image／套件版本／原命令／完整 logs／hashes 在該 commit 的證據目錄。

共同原命令前綴為 cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml，各 filter 後接 -- --nocapture。

| 組合 | filter／feature 參數 | 命中／通過 | exit |
| --- | --- | ---: | ---: |
| default | schema_v5_migration::experience_write::tests | 22／22 | 0 |
| default | schema_v5_migration::tests | 23／23 | 0 |
| default | schema_v5_migration::runtime::tests | 8／8 | 0 |
| default | schema_v5_migration::direct_init::tests | 2／2 | 0 |
| default | schema_v5_migration::android_reflection::tests | 14／14 | 0 |
| default | android_m1::tests | 6／6 | 0 |
| default | android_m2a::tests | 8／8 | 0 |
| default | android_m2b::tests | 4／4 | 0 |
| 明示 desktop | --features desktop-schema-v5；schema_v5_founder_activation | 9／9 | 0 |
| default+Founder | --features founder-schema-v5；schema_v5_founder_activation | 9／9 | 0 |
| default+Founder | --features founder-schema-v5；schema_v5_migration::runtime::tests | 8／8 | 0 |
| no-default | --no-default-features；sqlite::tests | 33／33 | 0 |

146 是跨 feature 執行次數，不是 146 個不同案例；filtered-out zero binaries 不算另一組 PASS。原 exit 101 完整 log（SHA-256 bb24c3b017eefe59528850aafb5c61dce71e6cd65c09d3235170b45c624e00eb）、環境盤點 exit 2 與更正、docker top 缺獨立原始 shell log 均保留。intake 格式誤判的完整 raw error 未保存，不能宣稱獨立重驗或補造。

### 後續有新程式差異且另獲授權後的測例

- W-01：Create core 後／link 前失敗，全 core/A/guard 回滾，Tx P 可查但無 committed。
- W-02：refs/link/receipt scrub 後 Delete core 失敗，全舊資料回滾；stale preview／NotFound 不得 A-only 成功。
- W-03：graph／receipt 已寫、COMMIT 前失敗全回滾；durable COMMIT 後 ACK 遺失只查回一次結果。有 journal 先走 admission。
- W-04 reviewer 原文：建立 A 前，先通過 v5 抽取等價性及適用 caller 回歸；建立 A 契約後，再完成 A／v5 交叉拒絕，才能宣稱完整 W-04 通過。
- R-01：真 hot journal，R0 零 open 保全；合格 R1 engine rollback、S3 完整成功才 Ready；無側檔 commit-before-ACK 另測。
- R-02：外部錯 contract／manifest／identity，S0 不 open／不建檔。
- R-03：外部合格、內部錯，允許已核 R1 先 rollback 再 S3 拒絕，記修改後保全，無 Tx P/E 或結案。
- R-04：未知 journal／額外 sidecar／WAL／SHM／super-journal，零 open、保全。
- R-05：第二程序 OS lock 拒絕，不進 SQLite；另驗合法 open 後 BUSY／LOCKED 停止，無清鎖或規避。
- R-06：rollback 後 FK／projection／receipt／A graph 失敗，保留 recovered bytes，不做自動修復。
- R-07：mixed 不 open；clean read-only 要求恢復或側檔出現則停，不自動切 rw。
- A-X01／02：理解兩版／精確 refs／作者／fallback 不持久化；新 moment+link 同交易，head/refs 不偷偷改，AI calls=0。
- A-X03：u_create／u_revise／moment_create_linked／u_delete／moment_delete 在 Tx P/E 各點中斷；無孤兒、部分清理、正文 metadata 或 replay。
- A-X04：依前述 reviewer 原文驗同 handle 同輸入共享一次 effect，與異輸入／舊 handle／op_id／stale 拒絕分開。
- A-X05／06：完整 receipt states、superseded／removed、not_found 不推未存，64／一 pending／無 TTL／明確結案及同交易 scrub。
- A-X07／08：refs 不重綁、刪源後理解可改、影響集合漂移重新預覽、刪理解完整 purge 而來源／原問答保持；host 可驗讀回不復活。
- A-X09／10：程序內草稿、重啟無 replay、UTF-8／cursor／跨理解與來源限制；依字典標題上限 256 bytes，512-byte 為超限拒絕案例。UI／背景／裝置部分 not_run。

上述新增案例與抽取後回歸全部尚未執行。真實 SQLite、真 journal、真跨程序 lock／受控子程序終止不可由 mock 或同名假檔替代；每次保留 before/after、原命令／平台／實際命中／exit／完整失敗及修正理由。

## Repository Verification Strategy

本輪僅執行官方 workflow 的當前前後契約檢核，保存正式操作證據，不重跑已結案 native／Node 測試。未來工程差異依原 repo 適用命令驗證；不改 CI、verifier、features、工具鏈檔或 lockfiles 取得 PASS。

canonical 仍是 powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1，留待合格 Windows 前置獨立執行；當前 not_run。Linux tests 不改名為 canonical PASS。不可把 native 證據寫成 state.verification.repository_verify passed，或用其解開其他 phase／schema gate。

## Manual UI Verification

本輪只有文件／官方治理登記，不涉及 UI 實作，無新增 UI 驗收。本計畫未聲稱走讀、完整 A 使用旅程或 Founder 人工 UI acceptance 已完成。既有原型走讀／理解回述依原 ENGINEER 前置核對原證據；後續真正 UI／裝置驗收由 Founder 按另授權範圍執行，host contract 不代替。

## Rollback Or Recovery Strategy

本輪 artifact／transition 的序號與 hashes 逐步核對；命令非零、結果不明、來源漂移或競爭 writer 一律保全停止，不盲目重跑、不手改 state/events，不擴張 R3 專用 recovery 授權。

未來 A 合成 fixture 依 Tx P/E rollback 與限定 R1 分流，unknown 保留 pending／原件，失敗／衝突不刪唯一復原材料。不以刪 journal、重新初始化、第二次業務 commit、拷回舊 DB 或泛化 restore 框架假裝成功；恢復不能自動啟動 mission 或產品能力。沒有宣稱跨平台斷電耐久性。

## Documentation Impact

本輪只更新 CURRENT_MISSION.md、PRODUCT_REVIEW.md、ENGINEERING_PLAN.md，state/events 由官方命令更新；操作證據另存 repo 外。不改產品主定義、ADR 狀態、immutable originals、舊 archive／receipts／驗證或工具。

未來獲准實作後才按實際差異保存工程報告、測例結果、tracked diff＋所有新增檔與 hashes、平台 not_run 及最小相關事實文件；不回寫舊報告為 PASS，不做未授權 Git 發布。

## ADR Impact

本次文件及流程登記不需新增或接受 ADR，沒有重定義 Book Zero 或改 production 儲存決策。未來 v5 私有等價抽取屬既有邊界內工程細節。A 獨立合成契約不自動取得 ADR-0012 production v5／profile 權限；如果正式治理要求新的 ADR，提出 Proposed 需求並停止受 withholding 的部分，不能自任接受或以設計核定代替 ADR status。

ADR-0007／0011／0012 的 provenance／lifecycle／平台邊界不放寬；ADR-0013 維持 Proposed，R3 schema 未解，不被本 Product Review 或 Linux 基線解決。

## Risk Level

high（未來儲存及恢復工程）：跨 core/A 的原子性、完整 exact 檢查抽取、未知提交與恢復後拒絕涉及資料一致性；必須實證才能稱候選可行。當前僅受限文件／治理登記，不把該風險轉成已獲實作權限。

## Escalation Decision

目前沒有新增 Founder 產品設計決策或 ADR 接受需求，沿用 reviewer 結論；本計畫 pending，待獨立工程審閱與後續明確實作授權。

精確停止條件：來源／工具／受保護 hashes／sequence 漂移，pending／preparing／receipt 或單 writer 衝突；v5 新回歸失敗；無法守同 connection／私有 capability／完整 checks；A DDL／trigger 與 core SQL 不相容；離線問答需額外未證抽取；未知 commit／journal／sidecar／lock 或 S3 失敗；需要真實資料、production／Android entry、新依賴／feature／工具鏈／CI／verifier 變更或新的上位決策。一律停相應路徑、保留原件與證據，提出具體缺口，不造旁路或擴大範圍。

工程計畫仍 pending；停止於「正式工程計畫待審」，不實作。

## Founder Implementation Authorization — 2026-11-30

Founder 本輪核定 c0c0b4640121a7f12bc2ac51b3f2c44164c9dbec 的本計畫，授權官方登記 approved／進入 implementation，執行限定 A-F1 與合成 host 驗證；必須先證 v5 抽取等價性再接 A，遵守原停止條件。另授權從程式基準 0e8e464c2a6057ec557f315571f3e9e0c80f550f 建立 codex/a-f1-host-feasibility-candidate，只發布本輪適用來源、測試、必要文件與證據。不得改 develop/main、改寫候選歷史、merge/release、接受 ADR、操作真實資料或裝置，不自動 completed 或宣告 Founder 接受。

前文的 pending／僅文件登記／尚未授權等句，保留為受審計畫原登記時的歷史敘述；本節是最新有效授權，不更改受審設計。停止於「A-F1 工程候選待獨立審閱」。
