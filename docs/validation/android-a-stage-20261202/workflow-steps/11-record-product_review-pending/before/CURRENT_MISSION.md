# Current Mission

Status: ready

- Sprint ID: a-f1-host-feasibility-20261128
- Mission title: A-F1｜離線合成 host 交易與限定 R1 可行性
- Origin: founder_request
- Base branch: develop
- Starting commit: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Background: R3 已獨立 cancelled／archive，證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；此後官方 start 一次建立本 mission。既有 intake 證據 8f77fa0ba4bdd20dc3fc928fd768505046530d5f 已完成限定產品邊界審閱。
- Problem: 在不削弱 v5 gates 的前提下，規劃 A 獨立契約、來源／理解／關聯／receipt 的唯一 Tx E 及限定 R1 的合成 host 可行性；尚未實作。
- Intended outcome: Mission 的既定後續目標是可獨立審閱的 A-F1 host 工程候選；本輪僅完成 ready、Product Review 正式登記、engineering_planning 及 pending Engineering Plan，停待工程計畫審閱。
- Initial scope: 私有 v5 Migration／DirectFresh 等價 effects、A 15001 exact verifier／最小 host 操作、Tx P／單一 Tx E、非正文 receipts、限定 R1 與合成測例之工程規劃。未取得後續實作授權前不改產品來源。
- Explicit non-scope: 不重開 A1–A4／Exact02／限定 R1；不實作產品或改治理工具、接受 ADR、重做 R3、操作模型／金鑰／真實資料、真實資料遷移／升級／匯出／同步、UI／Android 建包／裝置／B/C／M2-D／036；不登記工程計畫 approved、不進 implementation，不 stage／commit／push／merge／release。
- Relevant Book Zero definitions: docs/00_Constitution.md; docs/00_Index.md; docs/02_Philosophy.md; docs/03_Principles.md; docs/06_Memory.md; docs/Reflection.md; docs/09_AI.md; docs/10_Privacy.md. No definitions or behavior policies changed.
- Relevant ADRs: docs/adr/ADR-0007-persist-reviewed-ai-artifacts-with-provenance.md; docs/adr/ADR-0011-establish-append-only-artifact-lifecycle-and-portable-provenance.md; docs/adr/ADR-0012-android-app-private-schema-v5-storage-and-stable-identity.md. ADR-0013 remains Proposed; ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA remains unresolved. No ADR acceptance is authorized.
- Relevant architecture documents: docs/architecture/01_Local_Evidence_Store.md; docs/architecture/13_Phase_3C_Schema_v5_Migration_and_Cutover_Plan.md; docs/architecture/24_Android_M2C_Offline_Synthetic_Daily_Reflection.md; docs/handoffs/v15-cloud-20261126/02_DECISION_LEDGER.md; 04_CLOUD_ENGINEERING_SCOPE.md; docs/handoffs/v15-cloud-20261126/originals/exact-design-02/01_CANDIDATE_AND_SCHEMA.md; 02_TRANSACTIONS_AND_RECOVERY.md; 03_VERIFICATION_AND_STOP.md; 04_SQLITE_RECOVERY_ADMISSION.md; 05_WRITER_EXTRACTION_PLAN.md.
- Relevant code areas: src-tauri/src/schema_v5_experience_write.rs; schema_v5_runtime.rs; schema_v5_direct_init.rs; schema_v5_migration.rs; associated activation／Reflection／M1／M2-A／B／C callers. New A host module paths in the pending plan are proposals, not implemented files.
- Constraints: Follow AGENTS.md and .ai/workflow/WORKFLOW.md. This ready status grants no implementation authority.
- Current owner: senior_product_engineer
- Current phase: engineering_planning
- Created at: 2026-11-28T17:53:52.448Z
- Updated at: 2026-11-29T15:21:56.916422+00:00

## Current authorization and stop

Founder 本輪明確授權：

> 授權原工程 session 在核對來源及 intake／sequence 1 後，補齊並標記 mission ready，保存完整 PRODUCT_REVIEW，依 reviewer 已審結論登記限定產品邊界 approved，使用官方入口依序進入 engineering_planning。保存包含 A-X04、W-04 修正及本次 native 基線參照的 ENGINEERING_PLAN，維持 pending。
>
> 保留原事件、R3 archive／receipts 與既有變更，保存實際操作證據。不得登記工程計畫 approved、進入 implementation、修改產品或工具、接受 ADR、執行 Git 寫入或重跑已結案驗證。漂移、衝突或操作結果不明即保全停止。

- 原工程 checkout：/workspace/r3-governance-source；實際 branch：codex/r3-gov-01-governance-candidate；HEAD 固定 0e8e464c2a6057ec557f315571f3e9e0c80f550f。Base branch develop 為 integration metadata，不代表切換 branch。
- 起始狀態已核對 intake／draft、sequence 1。後續 sequence／phase 僅由官方 record-artifact／transition 更新；不手改 state/events。
- 只保存及登記本輪 artifacts；工程計畫維持 pending，停止於「正式工程計畫待審」。

## Existing decisions and precise clarifications

- A1–A4、Exact02、限定 R1 沿用既有核定，不重開或擴大。
- 「禁止真實資料遷移」不排除已核定的 v5 Migration 合成等價回歸。
- A-X04：同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。
- W-04：建立 A 前，先通過 v5 抽取等價性及適用 caller 回歸；建立 A 契約後，再完成 A／v5 交叉拒絕，才能宣稱完整 W-04 通過。
- 既有 ENGINEER 的原型走讀／Founder 理解回述前置沿用；不以 R3 治理審閱或本登記冒充其證據。

## Existing baseline and limits

- 引用完整受審 native 證據 SHA：54634d87ee91fe660d123b084a55f0bb501362a7，docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md、REPORT.md、BASELINE_RESULTS.json。
- 固定程式在 Linux rootless Docker 的 12 次 native 命令、146 次測試執行通過；保留跨 feature 重複計數及原 exit 101，未修改程式求通過。本輪不重跑。
- 此為抽取前基線，不是 A／新 W／R1 完成；Windows canonical、Android／裝置、人工 UI、跨平台斷電耐久性仍未驗。

## Intake history and R3 separation

原始 start 與 draft 完成紀錄保留於 8f77fa0ba4bdd20dc3fc928fd768505046530d5f；原始 draft bytes 另在本輪操作證據 before/CURRENT_MISSION.md 保存。原授權當時僅允許 start 一次及 draft intake，該歷史不改寫為已允許實作。

R3 archive／兩個治理 receipts 與歷史驗證保留；取消不代表功能完成、PASS、方向否決、schema 解決或 ADR-0013 接受。本 mission 不繼承其產品權限。證據 branch 的基準控制面仍是處置前 R3，不得拿來重做取消、封存、start 或回填活動 state/events。
