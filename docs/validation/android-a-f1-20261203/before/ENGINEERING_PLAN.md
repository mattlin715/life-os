# Engineering Plan

Status: approved

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD reviewed: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest reviewed: db42940e8f1538079388754144b54df8b0cf140332609e6ff35ea3be173c316d (pre-Android source; mutable workflow files excluded)
- Created at: 2026-12-02T15:31:47.208930+00:00
- Updated at: 2026-12-02T15:31:47.208930+00:00

Allowed final status: `approved`, `revision_required`, or
`human_decision_required`.

## Approved Product Boundary

沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 Android產品範圍由Founder核定；新PRODUCT_REVIEW先pending再按實際核准登記approved，舊host approved不能沿用。

1. 固定獨立 Android A 身分 com.lifeos.review.v15.a、feature android-v15-understanding-a、capability v15-understanding-a、schema 15001；只建 fresh synthetic。
2. 可操作片刻 → 自寫理解 → 修訂 → 後來片刻 → 正常重開讀回。理解 author=user；follow-up 原子建立片刻及連結，不暗改 head／refs。
3. 首版有效 start、後續無 start／全 removed 可修訂；1–32 精確來源，removed 計入總數；0／33 拒絕、ordinal 完整。CAS／handle／op_id 拒絕沿用。
4. 刪除影響預覽及 stale 再確認；刪來源清系統指標而保留本人理解；刪理解所有版本／links／結果識別，不刪片刻。
5. Tx P 僅非正文 pending；單一 Tx E 全業務原子；查回一致才顯示已存；unknown 不 replay，not_found 不推定未保存。
6. receipt 最多64未結案、最多1 pending；滿額拒絕新 metadata／業務，明確結清已知 terminal 後才恢復容量；無 TTL 或自動覆蓋。
7. P0 先證重啟准入；P1 native ARM64 非 test 編譯後再接 IPC／UI。每平台有自己的實際證據，不以編譯代實機。
8. **terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。
9. **結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Existing Implementation Understanding

a_f1_host.rs為migration私有Linux test模組；VerifiedCore橋亦test-only；Tokio dev dependency；SyntheticProfile identities為RAM，無重啟入口。Tx/receipts/schema可沿用，必須保持完整獨立驗證。

## Affected Modules

src-tauri/src/a_f1_host.rs、a_f1_transactions.rs、a_f1_host_tests.rs；schema_v5_migration.rs／schema_v5_experience_write.rs私有接線；lib.rs、擬新增android_v15_a.rs；Cargo.toml必要feature/runtime接線；src/main.tsx、vite.config.ts、擬新增src/android-v15-a/；A專用Tauri/capability/隔離Android建包設定、scripts/及必要測試/文件。schema_a_f1.sql契約不變，CI/verifier/lockfiles/工具鏈檔不改。

## Proposed Design

P0 重啟准入：先寫跨新程序回歸，不沿用初始化程序 RAM 的 SyntheticProfile／identities。原生固定 app 身分／私有信任根、bounded 非 SQLite receipt/header/檔案檢查、既有 OS 鎖與重驗、完整 S3；同 UID 任意／root／非合作替換仍在既有信任模型外，不宣稱抗該威脅。不以 renderer path、可複製 receipt 或新增 marker 作信任來源。先證 clean restart，再依限定 R1 證 journal 分流；無法成立則保全該路徑，不假定 P0 pass。Android 平台特有根／SELinux／VFS 證據未有裝置時仍 not_run。

P1 Android native：最小擴展 test-only cfg／私有 VerifiedCore 接線、固定 A feature 與 Android entry；Tokio 現為 dev dependency，評估既有 runtime 或接線已鎖定 Tokio，無升版／lock 更新。ARM64 cargo check/build 必須是真正 non-test target，無 default desktop／Pilot/online 混入。

P2 IPC：A 專用 typed DTO／固定 commands／native 時鐘亂數及 app_data_dir。沒有通用 SQL／路徑／provider/key API。保留 F1 每次開庫前檢查、F2 exact effect 查回與 RAM proof、不 replay、F3 及 source count。測試 hook 不發布進正式 handler。

P3 UI：A 專用 Vite/React entry、片刻／理解列表／編輯、精確來源、follow-up、刪除預覽／stale、保存結果；不載入 desktop 或 Pilot 的 storage/provider 表面。草稿僅程序內，不做 durable recovery。前端與 native 重複驗輸入，各自保留正式拒絕語意。

P4 receipt／生命週期：依兩段 reviewer 原文獨立呈現業務保存與結案結果；pending 只在排他、舊 writer／在途交易排除與 S3 後按契約 resolve，不是純 status 偷寫。64/65及一 pending、ACK失敗/遺失、terminal後新handle合法新操作；背景／返回／Activity重建／程序終止／async cancel／SQLx close與OS鎖涵蓋所有連線。

P5 APK：A 專用 config/capability/package/JNI/離線 assets，隔離生成／建包；不覆寫M2C/Pilot。檢查真實合併manifest/handler、app ID、ARM64 library、embedded assets、簽章與不預期能力。允許隔離review簽章，不用production keys；私鑰不進Git。目的地未指定只保存本地APK，不上傳。

P6 裝置：具名遠端ARM64實體裝置及ADB／畫面／logs／安裝授權實際成立後才操作；完整旅程、刪除、receipt、正常重開及受控中斷。Pixel7／Zenfone10分台，先一台不代宣兩台，無裝置明列not_run。

Linux x86_64既有native環境優先；Rust/Cargo1.96.1、Node24.18.0、pnpm11.10.0；既有lockfiles。Android ARM64 target；完整固定JDK21、SDK36、build-tools36.0.0、NDK30.0.16248370、Gradle8.14.3、AGP8.11.0、Kotlin1.9.25為既有建包依據；實際發行版／版本先核對保存，不浮動stable或更換基礎框架。指定版本不可得或需超範圍則停該路徑。現有runtime不是完整JDK，SDK/NDK/裝置可用性尚未證實。

## Alternatives Considered

拒絕僅移除cfg、沿用M2C writer後補link、renderer路徑／receipt自授權、新信任sidecar、純Web模擬當Android證據、等待Windows才做所有Android工作。採native窄化接線、同Tx、先P0/P1再UI。

## Data Lifecycle Impact

fresh synthetic限定；理解版本鏈、exact refs、removed與followup、刪除清理不變；草稿程序內。

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## SQLite Or Migration Impact

無遷移；v5/15001交叉拒絕。Tx P非正文、唯一Tx E；R1只限既有信任模型/S0-S3，engine可能改原件後拒絕，保存實際bytes。無pragma放寬、sidecar/第二DB/手清journal。

## Provenance Impact

不改author/source/revision/CAS/link語意；receipt無正文/digest/input，F2 exact proof僅RAM，不持久化replay。

## Historical Context Impact

已接受 Linux milestone 原件逐檔保存於本輪 linux-milestone-originals/，hashes 見 LINUX_ORIGINAL_HASHES.json；固定接受／操作證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。R3 disposition 證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；archive／治理 receipts／歷史驗證不改。證據 branch 的 R3 控制面不是正式活動狀態，不重做 start／取消／archive。

## Consent Impact

無新同意政策；合成操作明確確認，terminal結案與業務保存分開呈現。

## Provider Transmission Impact

none：A離線feature無provider/key/network命令，不載入Pilot online；實際APK與handler另驗。

## Import And Export Impact

none：無import、backup/restore/transfer或理解export，無真實資料。

## Test Strategy

P0先增加能暴露新程序無profile capability的回歸及S0零開庫／保全負例；P1 native ARM64 compile與feature互斥。P2/P3/P4映射 A-X01～10；W-01～04保留唯一Tx E／v5等價及交叉拒絕；R-01～07平台分列。A-X04：同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。W-04：建立 A 前，先通過 v5 抽取等價性及適用 caller 回歸；建立 A 契約後，再完成 A／v5 交叉拒絕，才能宣稱完整 W-04 通過。
只重跑差異影響的A host／v5 caller／IPC／UI，不重跑已結案治理／原型走讀／整輪基線來充數。每次保存完整argv/cwd/env/版本、命中、exit、raw logs/hash及前後source hashes；零命中不算PASS、重複執行不算獨立案例。
receipt必要案例：64可保留、65拒絕且無新增metadata/業務、結清一terminal才可新操作；pending/unknown/in_progress不可結案；確證未提交與已提交ACK遺失分流、not_found不推未存；新handle合法新操作不可誤禁。

## Repository Verification Strategy

正式canonical仍為 powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1；Windows未可用保持not_run，不作Android技術前置，不記Linux/Android為repository_verify passed。新差異各平台證據獨立，未來理論審閱/completed gate不變。

## Manual UI Verification

Owner=Founder指定的裝置操作者／工程實際觀察者，證據明分代報與直接操作。無具名可用裝置則Android not_run；瀏覽器UI不替代APK操作。不得套用Windows專用scoped manual登記為Android。

## Rollback Or Recovery Strategy

只用新合成fixtures，拒絕/未知保全原件；不手改state/events、不重跑結果不明命令、不重放業務、刪journal、pm clear或拷回舊DB求PASS。官方操作逐步保存before/after/argv/exits/hashes；環境及build局部隔離。只停止受影響路徑並保全：來源／sequence／hash 漂移、pending／preparing／單 writer 衝突；需要新增信任 sidecar／第二 DB、放寬信任模型或 R1、手工 journal 修復；無法維持同 connection 唯一 Tx E／完整 verifier／鎖及關閉順序；指定工具不可得或需更新基礎依賴／lockfiles／CI／verifier；產品語意、能力或上位決策變更。其他不依賴阻擋的範圍可續作，不自行擴權。

## Documentation Impact

本輪正式mission/Product Review/Engineering Plan/Report、範圍決策、必要Android架構/runbook/測例映射與證據索引；immutable originals、舊logs/報告/接受原文不覆寫。

## ADR Impact

無新ADR是本方案判斷，因沿用既定契約與語意；若實際需改信任/高位決策則停止提案，不接受ADR。ADR-0007／ADR-0011 的 provenance／lifecycle 邊界、ADR-0012 的 Android 私有儲存身分；ADR-0013 仍 Proposed，ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解；不接受 ADR 或帶入受限 R3 能力。

## Risk Level

high：持久資料准入、交易/結案及Android程序中斷具未知；fresh synthetic與分段證據限制影響，不宣稱production安全。

## Escalation Decision

只停止受影響路徑並保全：來源／sequence／hash 漂移、pending／preparing／單 writer 衝突；需要新增信任 sidecar／第二 DB、放寬信任模型或 R1、手工 journal 修復；無法維持同 connection 唯一 Tx E／完整 verifier／鎖及關閉順序；指定工具不可得或需更新基礎依賴／lockfiles／CI／verifier；產品語意、能力或上位決策變更。其他不依賴阻擋的範圍可續作，不自行擴權。

本版Status pending直到按Founder修正版核准正式登記；本次執行授權已明確取得，非缺裝置即停全部工程。

## Current Plan Approval

approved：Founder已明確核定本修正版工程計畫及執行範圍；P0必須先通過，平台not_run與停止條件保留。新PRODUCT_REVIEW現已正式approved；不沿用舊host核准。
