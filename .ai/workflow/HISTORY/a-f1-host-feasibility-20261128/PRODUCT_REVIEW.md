# Product Review

Status: approved

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: chief_product_theorist
- Repository HEAD reviewed: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest reviewed: db42940e8f1538079388754144b54df8b0cf140332609e6ff35ea3be173c316d (pre-Android source; mutable workflow files excluded)
- Created at: 2026-12-02T15:31:47.208930+00:00
- Updated at: 2026-12-02T15:31:47.208930+00:00

Allowed final status: `approved`, `approved_with_conditions`,
`revision_required`, `human_decision_required`, or `rejected`.

## Mission Interpretation

沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 同一mission新增Android階段，完成獨立離線合成候選，不宣稱全A／v15完成。

## Problem Statement

Linux test-only host目前無正式Android/UI/IPC/重啟入口；不是可在裝置操作的App。

## User Value

本人可記片刻、自寫理解、修訂、建立後來片刻並重開讀回；保存與刪除及結案的真實結果可理解。

## Relevant Primary Definitions

docs/00_Constitution.md（We Build Mirrors, Not Oracles）；docs/03_Principles.md（agency／明確操作）；docs/06_Memory.md（本人紀錄與系統產物分界）；docs/Reflection.md（理解可修訂而非身份定論）；docs/09_AI.md；docs/10_Privacy.md。定義路由 docs/00_Index.md，不修改 primary definitions。

## Relevant ADRs

ADR-0007／ADR-0011 的 provenance／lifecycle 邊界、ADR-0012 的 Android 私有儲存身分；ADR-0013 仍 Proposed，ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解；不接受 ADR 或帶入受限 R3 能力。

## Current Implementation Context

沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 既有Linux已接受、F1–F3與數量缺口已關閉；Android r1已由Founder核定並補齊reviewer兩段原文，尚未實作或平台驗證。

## In Scope

1. 固定獨立 Android A 身分 com.lifeos.review.v15.a、feature android-v15-understanding-a、capability v15-understanding-a、schema 15001；只建 fresh synthetic。
2. 可操作片刻 → 自寫理解 → 修訂 → 後來片刻 → 正常重開讀回。理解 author=user；follow-up 原子建立片刻及連結，不暗改 head／refs。
3. 首版有效 start、後續無 start／全 removed 可修訂；1–32 精確來源，removed 計入總數；0／33 拒絕、ordinal 完整。CAS／handle／op_id 拒絕沿用。
4. 刪除影響預覽及 stale 再確認；刪來源清系統指標而保留本人理解；刪理解所有版本／links／結果識別，不刪片刻。
5. Tx P 僅非正文 pending；單一 Tx E 全業務原子；查回一致才顯示已存；unknown 不 replay，not_found 不推定未保存。
6. receipt 最多64未結案、最多1 pending；滿額拒絕新 metadata／業務，明確結清已知 terminal 後才恢復容量；無 TTL 或自動覆蓋。
7. P0 先證重啟准入；P1 native ARM64 非 test 編譯後再接 IPC／UI。每平台有自己的實際證據，不以編譯代實機。
8. **terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。
9. **結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Out Of Scope

不含真實資料／遷移／production、真實模型或金鑰、B/C、跨理解來源、匯出／同步、搜尋／提醒擴充、M2-D／036、治理工具修改、ADR 接受、merge／release。APK 上傳目的地及具名裝置尚未成立，相應操作不執行；不阻擋其他已授權 native／UI 工作。

## Product Constraints

沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 **terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Evidence And Provenance Constraints

author=user、精確source/revision，不將理解當事實／Evidence；每平台分列。Windows canonical、Android OS/VFS／裝置、跨平台斷電耐久性未驗；原 unknown-journal recovery not_run 與新 journal 結果分列；A 專屬問答 adapter 欠項保留。Linux PASS 不抵算 Android 或 Windows。

## Historical Context Constraints

已接受 Linux milestone 原件逐檔保存於本輪 linux-milestone-originals/，hashes 見 LINUX_ORIGINAL_HASHES.json；固定接受／操作證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。R3 disposition 證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；archive／治理 receipts／歷史驗證不改。證據 branch 的 R3 控制面不是正式活動狀態，不重做 start／取消／archive。

## Consent Constraints

僅合成、無網路／真實模型／資料；保存／刪除／terminal結案皆明確操作，未操作不當同意。

## AI-Role Constraints

不呼叫模型、不新增AI artifacts或身份判斷；本人理解不依賴AI。

## Privacy Constraints

receipt不含正文、正文digest、來源集合或replay input；刪除同交易scrub。無backup/restore/transfer，不留下可復原來源內容。

## User-Agency Constraints

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

草稿僅程序內；stale重新確認，不自動重送／重綁／改為別種保存。

## Acceptance Criteria

1. 固定獨立 Android A 身分 com.lifeos.review.v15.a、feature android-v15-understanding-a、capability v15-understanding-a、schema 15001；只建 fresh synthetic。
2. 可操作片刻 → 自寫理解 → 修訂 → 後來片刻 → 正常重開讀回。理解 author=user；follow-up 原子建立片刻及連結，不暗改 head／refs。
3. 首版有效 start、後續無 start／全 removed 可修訂；1–32 精確來源，removed 計入總數；0／33 拒絕、ordinal 完整。CAS／handle／op_id 拒絕沿用。
4. 刪除影響預覽及 stale 再確認；刪來源清系統指標而保留本人理解；刪理解所有版本／links／結果識別，不刪片刻。
5. Tx P 僅非正文 pending；單一 Tx E 全業務原子；查回一致才顯示已存；unknown 不 replay，not_found 不推定未保存。
6. receipt 最多64未結案、最多1 pending；滿額拒絕新 metadata／業務，明確結清已知 terminal 後才恢復容量；無 TTL 或自動覆蓋。
7. P0 先證重啟准入；P1 native ARM64 非 test 編譯後再接 IPC／UI。每平台有自己的實際證據，不以編譯代實機。
8. **terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。
9. **結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Risks

重啟信任、Android paths/locks/VFS/SQLx取消與關閉、真實APK權限均需獨立證明；P0不預設成立。Windows canonical、Android OS/VFS／裝置、跨平台斷電耐久性未驗；原 unknown-journal recovery not_run 與新 journal 結果分列；A 專屬問答 adapter 欠項保留。Linux PASS 不抵算 Android 或 Windows。

## Open Questions

產品方向無新增待決。執行條件：具名裝置與APK上傳目的地尚缺，相應操作不執行；P0技術結論待測。

## Human Decision Required

範圍修訂決策 A-ANDROID-SCOPE-20261202 已由Founder明確核定；本次先以官方human_decision_required/resolve-decision登記真實回覆。未新增產品設計決策。

## Recommendation

依已核定r1及兩段修正通過限定產品邊界；P0至P6順序，按停止條件保全，不將本產品邊界核准當成果接受。

## Review Status

approved。核准依據：本session Founder明確核定Android r1及兩段reviewer修正，並授權正式登記／實作；不是對尚未存在的Android程式或裝置成果的獨立審閱。
