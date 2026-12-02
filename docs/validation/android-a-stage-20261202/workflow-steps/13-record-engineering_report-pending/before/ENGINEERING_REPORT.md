# Engineering Report

Status: completed_with_follow_up

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest implemented: db42940e8f1538079388754144b54df8b0cf140332609e6ff35ea3be173c316d
- Accepted candidate SHA: 82e8b46765042856818f84db20437b0c6af8460d
- Created at: 2026-12-01T15:36:04.705963+00:00
- Updated at: 2026-12-01T15:36:04.705963+00:00

## Implementation Summary

工程交付狀態 completed_with_follow_up，僅限 Founder 明確接受的 Linux x86_64／全新合成 host 候選 `82e8b46765042856818f84db20437b0c6af8460d`。本報告不是 workflow completed、Windows canonical PASS、完整 A／v15 產品完成、production activation、merge/release 或 ADR 接受。

先完成 v5 Create/Update/Delete 的私有同 connection effects 等價抽取，再建立 A 15001 獨立 exact contract、S0–S3 admission、Tx P／單一 Tx E、非正文 receipt 及限定 R1。既有 v5 gates、Import／origin／readiness 與下游 checks 保留。後續 F1–F3 修正及 A-X10 來源數量補證已發布並由 Founder 轉述 reviewer 關閉。

既有證據：
- [原工程候選與走讀](https://github.com/mattlin715/life-os/blob/4c86fef0f02855f9be45c9005e05c3174cf1d8dc/docs/validation/a-f1-host-feasibility-20261130/INDEX.md)
- [F1–F3 修正、原始失敗與更正](https://github.com/mattlin715/life-os/blob/5e9ec73685310fefc77d7535c65965c74fa13f04/docs/validation/a-f1-review-fixes-20261201/INDEX.md)
- [來源數量補證與最終來源綁定](https://github.com/mattlin715/life-os/blob/82e8b46765042856818f84db20437b0c6af8460d/docs/validation/a-f1-source-count-20261201/INDEX.md)

本次只補本報告及官方登記／transition。正式 checkout 起始為 implementation／sequence7；操作後活動狀態以官方 state/events 為準，目標只到 validation／sequence9。實際命令與結果保存 repo 外 `/workspace/a-f1-linux-host-acceptance-20261201/`，不複製大型結果包。

## Existing System Areas Inspected

AGENTS.md、AI_CONTRIBUTOR_GUIDE.md、Engineering Harness、核定計畫 c0c0b4640121a7f12bc2ac51b3f2c44164c9dbec、v15 handoff／Exact02、下列 v5 writer／migration／pure checks、私有 A host/tests、官方 workflow 程式／契約／範本。既有原型走讀與 reviewer receipt 證據沿固定來源引用，不重查 receipt、不重跑走讀或驗證。

正式工具與候選中的 scripts/ai-workflow.mjs、ai-workflow-governance.mjs、WORKFLOW_CONTRACT.json、scripts/verify.ps1 bytes 已對照相同；本次未修改它們。

## Files Added

相對程式基準 0e8e464c2a6057ec557f315571f3e9e0c80f550f 的四個產品新增檔：
- src-tauri/schema/schema_a_f1.sql
- src-tauri/src/a_f1_host.rs
- src-tauri/src/a_f1_transactions.rs
- src-tauri/src/a_f1_host_tests.rs

候選的三批 docs/validation 工程／修正／來源數量證據保存在各固定發布 commit，並非聲稱已複製到本正式 checkout。本次新增操作證據只存 repo 外，不新增 repo 檔或 Git 寫入。

## Files Modified

相對程式基準的六個既有 Rust 檔：
- src-tauri/src/schema_v5_experience_write.rs
- src-tauri/src/schema_v5_migration.rs
- src-tauri/src/schema_v5_context_recovery_write.rs
- src-tauri/src/schema_v5_evidence_write.rs
- src-tauri/src/schema_v5_pattern_write.rs
- src-tauri/src/schema_v5_reflection_write.rs

其中四個 artifact writer 只調整私有 pure-check visibility；未弱化 checks。初版後 F1–F3 修改 A host／transactions／tests，來源數量補證只加 tests。本次操作只改 .ai/workflow/ENGINEERING_REPORT.md，state/events 僅交官方入口更新；其他既有差異保留。

## Files Deleted

none。未刪產品、歷史驗證、journal、archive、receipts 或唯一復原材料。

## Behavior Changed

A 僅為 cfg(all(test,target_os="linux")) 私有合成 host，沒有 app／IPC／Android 入口。新增理解首版／修訂／讀回／刪除、精確來源與 follow-up link；同一 Tx E 處理 core/A/guard/receipt/postchecks。

F1 讓每次 Owner 開庫（含 pending 結案與 terminal ack）先重新核對 receipt／sidecar／identity；Tx P 與 Tx E 間核對。F2 以 RAM-only exact postimage 證明提交結果，錯配／讀回失敗保留 unknown、阻擋 mutation，不 replay。F3 補齊完整 graph 首版 start 檢查，不改原已有效的 writer 限制，後續無 start／全 removed 仍可修訂。來源數量既有實作未變，新測試確認 removed 計入1–32上限。

## Data Model Impact

合成 A user_version15001、獨立 database_contract、DDL/object/empty-data manifest 及理解／refs／links／operation receipt 六表；不把15001加入既有v5 accepted list、不雙寫authority。單一 authoritative A DB；沒有公開通用 SQL、任意 path、replay payload 或通用備份框架。

## Migration Impact

沒有真實資料遷移、升級、import／sync／production profile activation。已核定 v5 Migration／DirectFresh 的合成等價回歸保留；禁止真實資料遷移不排除此回歸。限定 R1 只有合格合成原件的 SQLite engine rollback，不是 restore 或業務重送。

## Provenance Impact

理解 author=user、append revisions／精確前任與來源版次。link 不當作 Evidence、來源更正不重綁 refs。v5 作者／lineage、ordinary／historical 清理與投影 checks 保留，A 空範圍亦實驗證。沒有把 AI 推論升格為本人確認內容。

## Historical Context Impact

沒有新歷史分析／跨理解來源或背景 profiling。R3 archive／governance receipts／事件／歷史驗證不變；R3 schema仍未解、ADR-0013仍Proposed。A不繼承R3的PASS或產品權限。

## Consent Impact

沒有新增 consent 政策或外送權限。保存／刪除／stale重新確認／terminal結案維持明確操作；刪源清系統副本與指標，不替本人刪改其自寫理解／摘錄。下列 Founder 接受僅針對合成 Linux host 成果，並非任何真實資料授權。

## Provider Transmission Impact

none。沒有模型、API key、真實 payload 或 provider 呼叫。候選不註冊連網／Key／B功能；host回歸不授權真實模型測試。

## Tests Added

A host 原有 W-01～04、R-01～07、A-X01～10 可驗部分、初始化10個真中斷點及 read snapshot tests；F1–F3 六項回歸；最後加入兩項 A-X10 source-count native tests，各含0／32／33三子案例。

新建32合法current source revisions逐一讀回／重開；修訂32＝1removed＋31bound；修訂33＝1removed＋32bound，證明removed計入總數。四個拒絕皆精確a_source_count，業務圖不變，合法receipt metadata變化分開核對。完整名稱／映射與raw logs在固定證據索引。

## Tests Executed

以下全為既有執行紀錄，本次未重跑：

| 階段／filter | 實際結果 | exit |
| --- | --- | ---: |
| A建立前純v5抽取，12組caller命令 | 146次執行通過，含跨feature重複 | 0（各Cargo） |
| A建立後12組caller命令 | 146次執行通過；外部父計數器exit3原件與更正另存 | 0（各Cargo） |
| 初版A host attempt08 | 22passed／1ignored helper；兩個unknown journal僅保全拒絕 | 0 |
| F1–F3後受影響host | 28passed／1ignored helper | 0 |
| F1–F3後必要v5 writer caller | 22passed | 0 |
| A-X10來源數量targeted | 2passed，六子案例 | 0 |
| A-X10後完整受影響A host | 30passed／1ignored helper | 0 |

共同Cargo前綴：cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml；實際feature/filter／Docker invocation、命中、exits、完整原始stdout/stderr及hashes見既有RESULTS.json／logs。最新兩個filter分別schema_v5_migration::a_f1_host::tests::ax10_source_count、schema_v5_migration::a_f1_host::tests，後接 -- --nocapture。targeted2已含於host30，不相加為不同案例；zero-match binaries不計PASS。

原exit101（GLib、receipt NULL缺陷、測試編譯／fixture失誤、unknown journal blanket預期）、計數誤判與修正理由均保留原記錄，不改寫歷史輸出。

## Verification Results

repository verification：not_run；manual UI：not_run，與操作前state完全保留。本次僅官方artifact／transition自帶的契約檢核，沒有執行canonical verifier、原生測試、Node檢查或已結案治理／走讀驗證。

canonical仍為 powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1。Linux測試不抵算Windows canonical。現行程式要求fresh passed（matching實際HEAD及非workflow工作樹digest）才可進theory_alignment_review或completed；報告層completed_with_follow_up不能繞過。

舊4c86fef0f02855f9be45c9005e05c3174cf1d8dc的u_delete／moment_delete零header journal維持blocked_preserved、recovery:not_run，未開啟恢復或刪除原件。後續5e9ec73685310fefc77d7535c65965c74fa13f04與82e8b46765042856818f84db20437b0c6af8460d的另一批合成fixture結果分列，不回填舊原件。14個recovered_proven包含7個Tx P正常重開與7個Tx E可辨識journal恢復，不誤稱14次engine rollback。

## Manual Verification Required

工程自身未修改v15原型W1–W11走讀已留74組PNG／DOM／文字、249 action records，含24次中斷replay與6次操作錯誤，sandbox開啟；這不是A實作的Founder manual UI PASS。Windows canonical、完整UI／Android實機／背景與重開、跨平台斷電耐久性均待各自範圍及平台核定，不使用僅適用Windows/mock/synthetic/current-user安裝旅程的scoped-manual adapter來註冊Linux接受。

## Documentation Updates

已發布工程結果、測例映射、raw logs、source bindings／hashes與限制於上述三個固定候選證據目錄；不回寫immutable originals或原始操作輸出。本次補本ENGINEERING_REPORT，嵌入實際Founder接受與操作授權原文、Reviewer結論引用及source/control區分；repo外保存逐步官方操作證據。

## ADR Impact

沒有新增或接受ADR，沒有重定義Constitution／Book Zero／Product Harness政策。ADR-0007／0011／0012邊界保留；ADR-0013仍Proposed，R3未決schema不因本成果接受解除。

## Deviations From Plan

工程可行性受審範圍內無新增產品方向。v5等價性先於A；host-only、A與v5分離、單一Tx E及限定R1保留。原unknown journal分支按規定停止／保全、不為PASS放寬；後續不同journal可恢復結果另列。原來源數量專項not_run已由82e8b46765042856818f84db20437b0c6af8460d補證，舊報告不改寫。A專屬離線問答adapter未接入，該相容路徑仍停；不能用既有v5問答caller通過抵算A問答能力。

## Known Limitations

只有Linux x86_64合成host證據，模組test-only。完整A UI／IPC、Android建包／裝置／OS/VFS、app_data_dir／真時鐘整合、A專屬離線問答adapter、跨平台斷電耐久性、強制SQLx close failure／async cancellation等仍未交付或not_run。RAM exact proof不承諾程序遺失後仍有未持久化正文／圖像；重啟不replay。單writer操作不擴張成跨機lease。

舊intake格式誤判完整raw error、早期CUA初始化原始獨立log、舊Docker top獨立shell log等已披露缺件限制保留，不以新輸出補造。原始錯誤／計數與更正均依固定報告區分。

## Remaining Risks

Windows canonical尚未證明，因此目前官方流程只到validation，不能以Founder限定接受或報告completed_with_follow_up自動跨越fresh verification gate。後續正式Theory Alignment Review須完成其artifact，既有F1–F3／邊界問題關閉不是該artifact自動approved。任何來源／hash／sequence漂移或未知操作結果保全停止；沒有本次completed／archive／恢復／新mission／Git操作授權。

## Git State

正式checkout：/workspace/r3-governance-source；實際branch codex/r3-gov-01-governance-candidate；HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。受接受候選的獨立發布branch codex/a-f1-host-feasibility-candidate、SHA82e8b46765042856818f84db20437b0c6af8460d；十個產品來源bytes與正式工作樹完全相同，不把正式HEAD假填成候選SHA。

登記前實際working_tree_digest：db42940e8f1538079388754144b54df8b0cf140332609e6ff35ea3be173c316d；原index SHA-256：d2ceef7b81c0ba078a450407125cfd575afa01e71e73c4de2bf4bf9ae69e08c7。無staged diff，原有14個tracked差異（8workflow＋6Rust）、21個untracked檔（4A來源＋17R3材料）保留。655份history／archive／receipts保護檔hash一致；無pending／preparing，未觀察其他workflow操作程序。這是本地操作前觀察，不宣稱跨機lease。

原state的repository坐標是seq7時點舊摘要；本次由官方入口自動記錄目前真實坐標，不手改state/events。候選發布branch的活動.ai仍是基準R3 human_decision_required／seq56，不能當成正式A-F1控制面或回填。本次不stage／commit／push，不切換branch、merge／release或製造新成果SHA。

## Engineer Completion Status

completed_with_follow_up。這是被接受的限定Linux合成host工程交付狀態，不是workflow終態。repository verification與manual UI保留not_run；本次只獲准官方登記本報告並進validation，後續canonical／正式理論審閱／Sprint Report／completed／archive均不自動授權。

## Existing Independent Review References

以下為 Founder 在本 session 提供的 reviewer 結論原文引用，非另造 reviewer 簽章或正式 THEORY_ALIGNMENT_REVIEW approved：

> Reviewer 已對 `5e9ec73685310fefc77d7535c65965c74fa13f04` 關閉 F1–F3，限定 Linux host 修正複審通過。

> Reviewer 已關閉 `82e8b46765042856818f84db20437b0c6af8460d` 的來源數量邊界缺口，F1–F3 維持關閉。

## Exact Founder Limited Acceptance And Operation Authorization

以下是本次實際核定原文，接受與操作授權分段保留。此時間僅為本報告登記時間，不推定原訊息發送時間。

> 我接受候選 `82e8b46765042856818f84db20437b0c6af8460d` 的 A-F1 限定 Linux x86_64 合成 host 成果，包括已關閉的 F1–F3 及來源數量邊界補證，接受既有證據所列限制與舊 unknown-journal recovery not_run。此接受不包含 Windows canonical、Android／裝置、完整 A 產品能力、production、ADR 接受、workflow completed、merge 或 release，也不單獨授權任何操作。 &#x20;

> 授權原工程 session 在 `/workspace/r3-governance-source` 重新核對來源與候選 `82e8b46765042856818f84db20437b0c6af8460d` 的綁定、implementation／sequence 7、既有差異、保全、單 writer 及 pending／preparing 衝突後，補齊 ENGINEERING_REPORT.md，保存本次限定接受原文及既有審閱引用，誠實標記 `completed_with_follow_up`。使用官方入口登記工程報告，再進入 validation，保存實際命令、exits、前後 state／events 與 hashes。

> repository verification 與 manual UI 保留 not_run；不重跑驗證、不登記理論審閱 approved、不進 completed、不 archive、不修改產品或工具、不新增 Git 寫入。來源漂移、衝突或結果不明即保全停止。
