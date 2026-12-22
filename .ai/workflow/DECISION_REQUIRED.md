# Decision Required

Status: resolved
- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-21T16:10:25.776416+00:00
- Updated at: 2026-12-21T16:10:25.776058+00:00

## Decision ID

V15-FULL-01

## Sprint ID

v15-android-core-experience

## Decision Summary

請核定 docs/adr/ADR-0014-proposed-v15-isolated-review.md 的獨立合成身分、精確本機資料、匯出、單片刻 AI 及已審保存規則，並確認未來觀點白名單與逐項批選方向。見 c3efab736e03bf90b08c3aade58e519ed2cf8d44 的 docs/validation/v15-full/README.md。

## Why Automation Stopped

15001 固定舊身分、七種收據、純本人作者且不含完整匯出。舊 R1 限 A。3B 沒有包含一般本人理解。原授權要求保留上述決策與 13A、11B 的順序。

## Relevant Constitution Clauses

docs/00_Constitution.md 的本人決定、鏡子原則、證據與推論分離、最小揭露及隱私。

## Relevant Primary Definitions

docs/06_Memory.md、Reflection.md、09_AI.md、10_Privacy.md，架構 11、12、16，Design Review 02 與 Exact 02。

## Relevant ADRs

ADR-0005、0007、0009、0010 第 84–92 行、0011 第 70 行與 0012。0013 保持 Proposed。0014 待核。

## Available Options

A 採 ADR-0014 所列 15002 與新身分限定 R1。B 採相同契約但 R0，可能熱日誌即封鎖開庫。C 保留現狀。A、B 可同時核定 3B 限純本人現行自寫理解作觀點及 6A 列明逐項可排除的明確批選方向，不含 Phase 4 核定。

## Benefits

單一 owner、明確作者、一次一用途、獨立 AI 保存決定及精確依賴。避免任何舊 App 資料、簽章或憑證共用。

## Risks

R1 在外部准入之後，可能於內部契約最終可讀前由 SQLite 原地復原，仍可能遭 S3 拒絕。R0 可能使合成庫於意外中斷後不可用。外部處理不可保證撤回。

## Reversibility

可關閉服務及停止新寫入，查回和清理須保留。無遷移、降版、覆蓋、清資料或卸載。已消耗的網路請求不自動重試。

## Data And Privacy Impact

僅 com.lifeos.review.v15.core 合成資料。核定後仍限本人原生安全入口及明示當次送出，拒絕內容不持久化。無憑證、費用或舊裝置授權擴張。

## Orchestrator Recommendation

A，限定於 06a508ba9f95105fd39d7ae93a908a6a2b706bc9 中 proposal.py 與 local.sql 生成的 739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845。先完成 Phase 3 及單片刻，再依 13A 人工查證結果另提 11B 精確核定。

## Default Safe Action

等待明示決定，維持保護邊界。不得開始受限 writer、外送、簽發中間 APK 或推定核定。

## Blocked Files Or Phases

Full 專用原生開庫、持久化、匯出 IPC、單片刻 AI 服務與已審保存。Phase 4 仍受 13A、11B、14B 等保留門檻限制。無完整交付或驗收。

## Exact Founder Response Needed

請回覆「核定 V15-FULL-01 A，同意上述 3B 與 6A 限定方向。保留 13A、11B 與 14B 門檻」，或明確指定 B、C 或不同限制。請勿在聊天提供金鑰。

## Resolution Status

resolved

## Exact Founder Response

核定 V15-FULL-01 A，同意上述 3B 與 6A 限定方向。保留 13A、11B 與 14B 門檻。授權繼續執行 Full Experience Mission。

## Selected Option And Authorized Scope

- Selected option: A
- Authorized scope: V15-FULL-01 A at 672815a, fresh com.lifeos.review.v15.core synthetic 15002 (739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845), scoped R1, local data, export, single-experience BYOK and reviewed retention. Limited 3B and 6A direction only. Preserve 13A, 11B and 14B, old STOPs and separate explicit consent.

## Decided At And Evidence Reference

- Decided at: 2026-12-21T16:24:32.166Z
- Evidence reference: Direct Founder chat V15-FULL-01 following 672815a3d47787d1e2e61120ae0e7517c83b7e1f

## Resume Phase

implementation
