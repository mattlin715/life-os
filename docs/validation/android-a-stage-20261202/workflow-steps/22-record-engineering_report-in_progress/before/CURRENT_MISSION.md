# Current Mission

Status: ready

- Sprint ID: a-f1-host-feasibility-20261128
- Mission title: A-F1｜已接受Linux host里程碑與Android A合成候選
- Origin: founder_request
- Base branch: develop (metadata only)
- Starting commit: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Accepted Linux source milestone: 82e8b46765042856818f84db20437b0c6af8460d
- Background: 已接受 Linux milestone 原件逐檔保存於本輪 linux-milestone-originals/，hashes 見 LINUX_ORIGINAL_HASHES.json；固定接受／操作證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。R3 disposition 證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；archive／治理 receipts／歷史驗證不改。證據 branch 的 R3 控制面不是正式活動狀態，不重做 start／取消／archive。
- Problem: Linux test-only host尚非Android App；新階段先證重啟准入及native編譯。
- Intended outcome: 獨立離線合成Android A候選，片刻→自寫理解→修訂→後來片刻→重開讀回，含刪除預覽與receipt。
- Initial scope: 沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 P0-P6依ENGINEERING_PLAN；兩段terminal修正原文如下。
- Explicit non-scope: 不含真實資料／遷移／production、真實模型或金鑰、B/C、跨理解來源、匯出／同步、搜尋／提醒擴充、M2-D／036、治理工具修改、ADR 接受、merge／release。APK 上傳目的地及具名裝置尚未成立，相應操作不執行；不阻擋其他已授權 native／UI 工作。
- Relevant Book Zero definitions: docs/00_Constitution.md（We Build Mirrors, Not Oracles）；docs/03_Principles.md（agency／明確操作）；docs/06_Memory.md（本人紀錄與系統產物分界）；docs/Reflection.md（理解可修訂而非身份定論）；docs/09_AI.md；docs/10_Privacy.md。定義路由 docs/00_Index.md，不修改 primary definitions。
- Relevant ADRs: ADR-0007／ADR-0011 的 provenance／lifecycle 邊界、ADR-0012 的 Android 私有儲存身分；ADR-0013 仍 Proposed，ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解；不接受 ADR 或帶入受限 R3 能力。
- Relevant architecture documents: docs/architecture/01_Local_Evidence_Store.md; docs/architecture/24_Android_M2C_Offline_Synthetic_Daily_Reflection.md; docs/handoffs/v15-cloud-20261126/02_DECISION_LEDGER.md; originals/exact-design-02/01_CANDIDATE_AND_SCHEMA.md; 02_TRANSACTIONS_AND_RECOVERY.md; 03_VERIFICATION_AND_STOP.md; 04_SQLITE_RECOVERY_ADMISSION.md; 05_WRITER_EXTRACTION_PLAN.md.
- Relevant code areas: src-tauri/src/a_f1_host.rs、a_f1_transactions.rs、a_f1_host_tests.rs；schema_v5_migration.rs／schema_v5_experience_write.rs私有接線；lib.rs、擬新增android_v15_a.rs；Cargo.toml必要feature/runtime接線；src/main.tsx、vite.config.ts、擬新增src/android-v15-a/；A專用Tauri/capability/隔離Android建包設定、scripts/及必要測試/文件。schema_a_f1.sql契約不變，CI/verifier/lockfiles/工具鏈檔不改。
- Constraints: 只停止受影響路徑並保全：來源／sequence／hash 漂移、pending／preparing／單 writer 衝突；需要新增信任 sidecar／第二 DB、放寬信任模型或 R1、手工 journal 修復；無法維持同 connection 唯一 Tx E／完整 verifier／鎖及關閉順序；指定工具不可得或需更新基礎依賴／lockfiles／CI／verifier；產品語意、能力或上位決策變更。其他不依賴阻擋的範圍可續作，不自行擴權。
- Current owner: orchestrator; phase is authoritative in WORKFLOW_STATE.json, not this historical metadata.
- Created at: 2026-11-28T17:53:52.448Z
- Updated at: 2026-12-02T15:31:47.208930+00:00

## Accepted milestone and current authority

已接受 Linux milestone 原件逐檔保存於本輪 linux-milestone-originals/，hashes 見 LINUX_ORIGINAL_HASHES.json；固定接受／操作證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。R3 disposition 證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；archive／治理 receipts／歷史驗證不改。證據 branch 的 R3 控制面不是正式活動狀態，不重做 start／取消／archive。

Founder授權原文及補件保存於本輪 AUTHORIZATION.md；本ready僅表示mission記錄完整。新Product Review/Plan必須依官方順序重新登記，不沿用舊approved。

## Reviewer corrections (verbatim)

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Platform and remaining items

Windows canonical、Android OS/VFS／裝置、跨平台斷電耐久性未驗；原 unknown-journal recovery not_run 與新 journal 結果分列；A 專屬問答 adapter 欠項保留。Linux PASS 不抵算 Android 或 Windows。
