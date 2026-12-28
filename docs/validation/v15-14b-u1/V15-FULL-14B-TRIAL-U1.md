# Decision Required

Status: resolved
- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-28T08:01:39.755Z
- Updated at: 2026-12-28T08:01:39.755Z

## Decision ID

V15-FULL-14B-TRIAL-U1

## Sprint ID

v15-android-core-experience

## Decision Summary

僅針對已綁定 vc22 的本人查核裝置，是否允許簽署及交付一次保留原查核狀態的 vc23 修正更新。

## Why Automation Stopped

現有核定僅允許乾淨安裝。vc22 檢查固定版號與安裝時間相等，啟用證明綁定 vc22。不能自行變更身分門檻或重設原有查核。

## Relevant Constitution Clauses

docs/00_Constitution.md 的本人自主、隱私、證據及可追溯邊界。

## Relevant Primary Definitions

docs/06_Memory.md、Reflection.md、09_AI.md、10_Privacy.md 及架構 11、12。

## Relevant ADRs

ADR-0005、0007、0010、0014。原 11B、14B-TRIAL、15B、16B 其餘限制不變。

## Available Options

A 只准本人在同一台已綁定查核裝置安裝一次同包名、同簽章、原資料及原額度的 vc23 更新。B 保留 vc22 並停在本機操作，不發新版。

## Benefits

A 可用新合成案例驗證問答回饋與分項錯誤提示，保留原本的紀錄。B 無更新風險。

## Risks

原地更新更動已安裝程式，無法保證可安全降版。原授權、密封用量、版本或簽章有任何不確定即停止。已外送內容無法撤回。

## Reversibility

可以不安裝或停用外送。不得卸載、重裝、清資料、降版、重發啟用碼、更換裝置或補回額度。

## Data And Privacy Impact

限原安裝的全新合成 15004。只讀驗證原 vc22 授權，沿用原時鐘、待核對狀態及已耗用次數。不得在新安裝啟用。期限不延長，總計最多 48 次，額外費用為零，每次由本人另行同意。

## Orchestrator Recommendation

建議 A。先獨立驗證更新身分與狀態延續、故障拒絕、原資料與簽章，再沿用 owner-only 交付新版。本人先核對上次用量，僅可另用新合成案例，原請求不重送。

## Default Safe Action

vc22 限定原安裝。未核定前不更改建置或授權邊界、不交付或安裝更新。

## Blocked Files Or Phases

受阻項目為 vc23 更新專用的身分驗證、簽署、發放與真機複驗。跨片刻外送及正式 14B 仍關閉。保護其他裝置及舊版。

## Exact Founder Response Needed

請指定是否核定 V15-FULL-14B-TRIAL-U1 A，或選 B 停在本機查核。

## Resolution Status

resolved

## Exact Founder Response

**核定 V15-FULL-14B-TRIAL-U1 A，請繼續。**

## Selected Option And Authorized Scope

- Selected option: A
- Authorized scope: 僅限 7e2a9cead2cc08d19316d80c15af0737055c73ca 的 docs/validation/v15-14b-feedback/README.md U1 A。同安裝同簽章 vc22 至 vc23，保留原 15004、金鑰、密封授權、待核對、時鐘與已耗額度，零費用逐次同意，保留正式 14B。

## Decided At And Evidence Reference

- Decided at: 2026-12-28T08:16:30.998Z
- Evidence reference: V15-FULL-14B-TRIAL-U1

## Resume Phase

implementation
