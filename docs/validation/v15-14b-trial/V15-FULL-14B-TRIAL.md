# Decision Required

Status: resolved
- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-27T15:32:49.000Z
- Updated at: 2026-12-27T15:32:49.805735+00:00

## Decision ID

V15-FULL-14B-TRIAL

## Sprint ID

v15-android-core-experience

## Decision Summary

受限查核發放例外，固定提案為 0fa0dda09d3f12385a4fea70be9ecfdba035de72 的 docs/validation/v15-11b-trial/TRIAL.md。

## Why Automation Stopped

既有工程計畫限制完整候選前的交付。需要本人明確授權單機受限查核，正式啟用門檻不變。

## Relevant Constitution Clauses

docs/00_Constitution.md 的本人自主、隱私與證據邊界。

## Relevant Primary Definitions

docs/06_Memory.md、Reflection.md、09_AI.md、10_Privacy.md、架構 11 及 12。

## Relevant ADRs

ADR-0005、0007、0010、0014。既有核定的 11B、15B、16B 不擴張。

## Available Options

A 依固定提案限本人發放與查核。保留原限制時不發放。

## Benefits

本人可在安全接入後核對實際費用、同意、來源和模型品質。

## Risks

金鑰需安全保管。已送內容無法撤回。必須拒絕到期、超額、未知資格及非指定裝置。

## Reversibility

停用、清除金鑰、服務端撤銷，不讀寫舊版或遷移資料。

## Data And Privacy Impact

全新隔離合成 15004，原生輸入憑證，單次預覽明示同意才外送。僅免費合格帳戶。

## Orchestrator Recommendation

依 A 先開本人單筆測試，跨片刻先證明本機 token 上界並通過各自工程門檻。

## Default Safe Action

未取得核定不開立查核版或放寬 Android 限制。

## Blocked Files Or Phases

私人資料、非本人裝置、計費、正式 14B 啟用、合併與發布不在範圍內。

## Exact Founder Response Needed

請指定是否核定 V15-FULL-14B-TRIAL A 及適用限制。

## Resolution Status

resolved

## Exact Founder Response

我核定 V15-FULL-14B-TRIAL A，依提案限定範圍建立及交付本人查核版，限全新合成 15004、單一乾淨 ARM64 裝置、7 天、最多 48 次 Gemini 生成嘗試、額外費用為零。授權補足官方公開分詞器及建置環境。API Key 由本人在 App 輸入，每次外送仍須本人同意。保留 14B 正式啟用門檻，請繼續執行。

## Selected Option And Authorized Scope

- Selected option: A
- Authorized scope: 限 0fa0dda09d3f12385a4fea70be9ecfdba035de72 的 TRIAL.md，僅本人全新合成 15004、單一乾淨 ARM64、7 天、48 次生成嘗試、零額外費用。原生接入及每次同意，保留正式 14B。

## Decided At And Evidence Reference

- Decided at: 2026-12-27T15:32:50.230Z
- Evidence reference: V15-FULL-14B-TRIAL

## Resume Phase

implementation
