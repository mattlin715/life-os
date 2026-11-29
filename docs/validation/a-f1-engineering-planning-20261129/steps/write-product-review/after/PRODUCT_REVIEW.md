# Product Review

Status: approved

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: chief_product_theorist
- Repository HEAD reviewed: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest reviewed: ed391a8bfe0af446f5022635cf415976ecfcd8cdbf5e7a5f7103c508eca4d27a
- Created at: 2026-11-29T15:16:11.946513+00:00
- Updated at: 2026-11-29T15:16:11.946513+00:00
- Registration provenance: 原工程 session 依 Founder 本輪明確授權，將已提供的 reviewer 結論補成完整 artifact 並官方登記；不是另造一輪審閱、原型走讀或測試。
- Reviewed intake evidence: 8f77fa0ba4bdd20dc3fc928fd768505046530d5f
- Native baseline evidence: 54634d87ee91fe660d123b084a55f0bb501362a7

## Mission Interpretation

A-F1 是離線、全新合成資料的 host 可行性切片。問題是：保留既有 v5 Migration／DirectFresh 的全部 gates 後，A 獨立契約的理解、精確來源、後來片刻關聯、刪除清理及非正文 receipt 能否共用唯一 Tx E；限定 R1 能否按准入、引擎回滾及完整後驗誠實分流。

本次 approved 僅限此產品邊界及進入工程規劃。Founder 本輪只授權 mission ready、登記本 Product Review、進入 engineering_planning、保存 pending Engineering Plan；未授權 implementation 或工程計畫 approved。

## Problem Statement

現有 v5 path-based writer 自行開 connection、驗證及 commit，不能 commit 後再替 A 補 link。A 必須另有精確契約與單一效果交易，且不能藉放寬舊 verifier 取得通過。未知提交與 SQLite journal 需要保全及查回規則，不能轉為自動重送。

## User Value

本人理解是可讀、可修訂、可刪除的本人內容；來源綁定精確版次，後來片刻的導覽關聯不偷偷重寫理解。更正、刪除、失敗及 ACK 遺失均需誠實表達保存結果，不讓 AI 或工具替使用者宣告事實、意義或身份。

## Relevant Primary Definitions

- docs/00_Constitution.md、docs/00_Index.md：沿權威順序與主定義路由；We Build Mirrors, Not Oracles。
- docs/02_Philosophy.md、docs/03_Principles.md：鏡映、可見不確定性及本人主體性；本 mission 不重定義。
- docs/06_Memory.md：保存及歷史內容不自動成為真相或新的推論權限。
- docs/Reflection.md：整理／提問不能升格成權威結論；A 的本人理解不冒充 AI 確認 Evidence。
- docs/09_AI.md、docs/10_Privacy.md：AI 角色、明確同意、最小必要資料與本人控制；無背景 profiling、歷史外送或新 consent 行為。

## Relevant ADRs

- ADR-0007：既有 AI artifacts 的保存與 provenance 界線仍有效；本次不新增 AI 持久化能力。
- ADR-0011：既有 append-only lifecycle、作者／來源與 parent deletion 約束保留。
- ADR-0012：production v5、單一 app-private authoritative store 及平台邊界保留；合成 A 15001 不因此取得 production activation／升級權限。
- ADR-0013 維持 Proposed；ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解，不能用本產品批准接受 ADR 或解除 R3 schema gate。
- docs/architecture/01_Local_Evidence_Store.md、13_Phase_3C_Schema_v5_Migration_and_Cutover_Plan.md、24_Android_M2C_Offline_Synthetic_Daily_Reflection.md 提供既有儲存、驗證及 caller 邊界。

## Current Implementation Context

程式及工具固定為 0e8e464c2a6057ec557f315571f3e9e0c80f550f。A1–A4、Exact02 與限定 R1 已由 docs/handoffs/v15-cloud-20261126/02_DECISION_LEDGER.md 的 D2／D3 核定；不可因 immutable originals 的歷史待審文字重開設計。

受審 native 基線完整 SHA 為 54634d87ee91fe660d123b084a55f0bb501362a7，參照 docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md、REPORT.md、BASELINE_RESULTS.json、commands.jsonl 及 logs/。固定未修改程式在 Cloud 的 Debian 12 x86_64 rootless Docker，以 Rust／Cargo 1.96.1、Node 24.18.0、pnpm 11.10.0 完成 12 次既有 native 命令、146 次測試執行，exit 均 0；包含跨 feature 重複驗證，不是 146 個不同案例。本次不重跑或重新產生輸出。

原環境 exit 101 仍保留，完整 log SHA-256 bb24c3b017eefe59528850aafb5c61dce71e6cd65c09d3235170b45c624e00eb。新環境修正了缺失系統依賴；沒有修正產品程式來取得 PASS。此基線不是 writer 抽取後等價性、A runtime、新 W/A-X/R1 案例、Windows canonical 或 Android 驗證。

## In Scope

僅既定 A-F1：私有 transaction-local Create／Update／Delete effects 與真正同構 checks；v5 等價性先行；A 15001 獨立 exact DDL／verifier、最小 host admission／固定操作；Tx P／單一 Tx E；非正文 receipts；限定 R1 的全新合成 fixtures 及故障／中斷驗證。

本次實際操作只保存與登記治理 artifacts，停在 pending 工程計畫，不執行上述產品切片。

## Out Of Scope

不重開 A1–A4、Exact02、限定 R1。不做完整 A UI、B/C、跨理解來源、AI artifacts 擴張、真實模型／金鑰／資料、真實資料遷移、升級、匯出／同步擴張、APK/AAB／installer／簽署／裝置／emulator／M2-D／036、治理工具修改、R3 再處置、ADR 接受、Git stage／commit／push、merge／release。

「禁止真實資料遷移」不排除已核定的 v5 Migration 合成等價回歸；這是文字澄清，不需重開設計。

## Product Constraints

- 本人理解 author=user；可修訂的版本鏈不轉成身份結論。導覽 link 不等於新增理解來源；明確修訂才加入 later source。
- A 與 v5 契約各自 exact、交叉拒絕；不向 v5 accepted list 加 15001，不以 skip verifier／relaxed flag 或雙 authority 取得通過。
- A-X04：同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。
- W-04：建立 A 前，先通過 v5 抽取等價性及適用 caller 回歸；建立 A 契約後，再完成 A／v5 交叉拒絕，才能宣稱完整 W-04 通過。
- Tx P 只保存非正文 pending；Tx E 的 core mutation、A graph、scrub、receipt transition 與後驗同 connection、一次 COMMIT；不能先舊 writer commit 再補關聯。
- 至多 64 筆未結案 receipts、同時最多一筆 pending，無背景 TTL、覆蓋未知或 payload replay。ACK 遺失只能查回；not_found 不是未保存的證明。
- 限定 R1 只處理符合既有信任模型的受控 A 合成原件；引擎可能先修改原件再被 S3 拒絕，必須披露並保留。

## Evidence And Provenance Constraints

原 reviewer 結論由 Founder 在本 session 提供，受審 intake SHA 為 8f77fa0ba4bdd20dc3fc928fd768505046530d5f。原文如下；最後一段記載的是該結論提供時的狀態，本次另有明確登記授權，不能改寫原文為已完成操作：

> A-F1 intake 證據一致性與實際 mission 的產品邊界審閱通過。 沒有需要退回修補的缺陷，也沒有新增 Founder 產品設計決策需求。
>
> 產品判斷： mission 正確維持 v5 等價性、A 獨立契約、單一 Tx E、非正文 receipt 與限定 R1。工程計畫應明寫：「禁止真實資料遷移」不排除已核定的 v5 Migration 合成等價回歸；這是文字澄清，不需重開設計。
>
> 限制仍保留：遠端即時工作樹、實際操作次數與單 writer 依工程紀錄；格式誤判的完整 raw error 未保存，不能宣稱獨立重驗。產品實作、Windows／Android 等驗證仍未完成。
>
> 本次結論尚未登記為 workflow 的 PRODUCT_REVIEW。正式狀態仍為 intake／draft；不自動標記 ready、推進 phase 或授權實作。

這是對 reviewer 原文的正式登記，不偽造 reviewer 簽章、未保存的 raw error、走讀或原始操作輸出。native 發布中的盤點 exit 2、更正及 docker top 缺獨立 shell log 的限制照原證據保留。對跨 session 路徑及即時單 writer 的查核，僅聲明各操作當時的工程紀錄。

## Historical Context Constraints

R3 已獨立 cancelled／archive，完整證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；R3 取消不等於 schema 解決、功能完成、產品方向否決或能力授權。原 archive／receipts、事件與歷史驗證不修改，不繼承其 PASS。

證據 branches 的活動控制面仍是其 parent 的處置前 R3；原工程 checkout 才是本次 A-F1 活動控制面。環境切換不得重做取消、封存、start 或手改 state/events。

## Consent Constraints

不改既有 consent／disclosure，不外送歷史 context。新 A 本人內容只在合成 fixtures 規劃，無真實使用者同意或資料移轉。本人理解可能留有本人自寫摘錄的既有告知語意不變；刪源不代表刪除本人理解文字。

## AI-Role Constraints

本輪無模型呼叫或 AI 內容持久化。A 的本人理解、AI feedback、Evidence／Reflection 保持分界；不診斷、不提供身份定論，不以靜默／未操作當拒絕或同意。

## Privacy Constraints

receipts 不含正文、正文 digest、來源集合或可 replay input；刪除時同交易清結果識別與系統副本／引用指標。保留的核心 tombstone 不提供來源正文復原能力。未結案／unknown 不以 TTL 清除。此合成容量方案不是新的正式隱私政策。

## User-Agency Constraints

保存、修訂、刪除及 terminal receipt 結案均須符合明確操作。stale／unknown 顯示誠實結果，不自動重送、切到另一種保存路徑、重綁來源或修補理解。

## Acceptance Criteria

1. v5 Migration／DirectFresh 的原 verifier、manifest、origin、readiness、guard、projection、provenance 與 uncertain-commit 語意在抽取前後等價。
2. A 獨立契約完整正向驗證，與 v5 交叉拒絕；本人理解首版／修訂／讀回／刪除及精確 refs／link 具可驗結果。
3. W-01～03 證同一 Tx E 原子性、rollback、durable commit-before-ACK 查回及 receipt scrub；W-04 依兩階段完成。
4. A-X01～10 分配 host 可驗範圍，尤其 A-X04、receipt states、64／pending 邊界、stale 與刪除；UI／裝置部分明列 not_run。
5. R-01～07 用真實 SQLite journal、跨程序 OS lock／終止，按 S0／S1／S2／S3 分流；未知與後驗失敗保全，不偽造 journal。
6. 每項證據列來源、平台、命中數、命令、exits 與完整失敗；Linux 不抵算 Windows canonical／Android／斷電耐久性。

## Risks

單一 Tx E、15001 與 core SQL 相容性、private transaction capability、完整下游 checks 的抽取、未知提交及恢復後拒絕均仍須工程驗證。host 結果不足以啟用 Android；真實資料、production activation 與破壞性遷移未授權。

## Open Questions

沒有新增 Founder 產品設計決策需求，沒有退修缺陷。上述工程可行性及平台缺口留待之後獨立核准的實作／驗證，不藉本件宣稱已完成。既有原型走讀／Founder 理解回述前置沿用原流程；本登記不補造或聲稱另做了一次走讀，也不重開已核設計。

## Human Decision Required

false。沒有新增 decision IDs。既有 R3 schema 未解與 ADR-0013 Proposed 保留在其歷史與治理邊界；本批准沒有解除它們。

## Recommendation

依 reviewer 結論及 Founder 本輪明確授權，登記限定產品邊界 approved，進入 engineering_planning，保存 pending Engineering Plan 待獨立審閱。不得自動進入 implementation 或將計畫標為 approved。

## Review Status

approved。僅產品邊界；不構成工程計畫核准、產品實作授權、Windows／Android 驗收或成果接受。
