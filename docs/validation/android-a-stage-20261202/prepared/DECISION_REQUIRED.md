# Decision Required

Status: open

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-02T15:31:47.208930+00:00
- Updated at: 2026-12-02T15:31:47.208930+00:00

## Decision ID

A-ANDROID-SCOPE-20261202

## Sprint ID

a-f1-host-feasibility-20261128

## Decision Summary

沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。 同mission保留Linux milestone並增列Android P0-P6。

## Why Automation Stopped

舊approved僅host範圍；現有phase validation9不能直接寫Android產品，必須正式登記已取得的Founder新範圍授權。

## Relevant Constitution Clauses

docs/00_Constitution.md（We Build Mirrors, Not Oracles）；docs/03_Principles.md（agency／明確操作）；docs/06_Memory.md（本人紀錄與系統產物分界）；docs/Reflection.md（理解可修訂而非身份定論）；docs/09_AI.md；docs/10_Privacy.md。定義路由 docs/00_Index.md，不修改 primary definitions。

## Relevant Primary Definitions

docs/00_Constitution.md（We Build Mirrors, Not Oracles）；docs/03_Principles.md（agency／明確操作）；docs/06_Memory.md（本人紀錄與系統產物分界）；docs/Reflection.md（理解可修訂而非身份定論）；docs/09_AI.md；docs/10_Privacy.md。定義路由 docs/00_Index.md，不修改 primary definitions。

## Relevant ADRs

ADR-0007／ADR-0011 的 provenance／lifecycle 邊界、ADR-0012 的 Android 私有儲存身分；ADR-0013 仍 Proposed，ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解；不接受 ADR 或帶入受限 R3 能力。

## Available Options

A：同mission修訂範圍，經human decision回product_review/engineering_planning；B：維持host validation待Windows及收尾後另開mission。Founder已選A，保留原gate。

## Benefits

A可先進Android工程而不偽造Windows PASS；B有獨立mission但須等正式idle。

## Risks

A須明確撤下新範圍不適用的舊approved；B延後Android工程。P0技術前提均需證明。

## Reversibility

保留所有原件與事件前綴，未執行Android業務；若受阻保全，不取消或idle reset。

## Data And Privacy Impact

不含真實資料／遷移／production、真實模型或金鑰、B/C、跨理解來源、匯出／同步、搜尋／提醒擴充、M2-D／036、治理工具修改、ADR 接受、merge／release。APK 上傳目的地及具名裝置尚未成立，相應操作不執行；不阻擋其他已授權 native／UI 工作。

## Orchestrator Recommendation

A，依Founder已明確核定，兩段reviewer原文一併納入。

## Default Safe Action

未能核對來源/授權/sequence時保全停止，不手改控制面。

## Blocked Files Or Phases

舊host scope之後的Android產品修改，直到新Product Review/Plan正式核准及implementation。

## Exact Founder Response Needed

本輪AUTHORIZATION.md已保存Founder實際核定及兩段補件；不需重複例行批准。

## Resolution Status

open

## Exact Founder Response

Required after resolution; official resolve-decision will populate this section.

## Selected Option And Authorized Scope

Required after resolution; official resolve-decision will populate this section.

## Decided At And Evidence Reference

Required after resolution; official resolve-decision will populate this section.

## Resume Phase

product_review
