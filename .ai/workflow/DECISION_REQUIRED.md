# Decision Required

Status: resolved
- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-29T00:35:34.022Z
- Updated at: 2026-12-29T00:35:34.022Z

## Decision ID

V15-FULL-14B-TRIAL-U2

## Sprint ID

v15-android-core-experience

## Decision Summary

是否准許本人在原 vc23 查核裝置更新一次至 vc24，查核等待提示、單次提問所附的思考方向及寫理解時的參考區。

## Why Automation Stopped

U1 A 僅核定 vc22 更新到 vc23。再次更新要變更版本身分檢查，原授權並未涵蓋。畫面與原生回歸可以先做，不能自行簽發或延長試驗。

## Relevant Constitution Clauses

docs/00_Constitution.md 的本人自主、隱私、證據及可追溯邊界。

## Relevant Primary Definitions

docs/06_Memory.md、Reflection.md、09_AI.md、10_Privacy.md 及架構 11、12。

## Relevant ADRs

ADR-0005、0007、0010、0014。原 11B、14B-TRIAL、15B、16B 其餘限制不變。

## Available Options

A 限原 vc23 本人查核安裝，由本人更新一次至同包名同簽章 vc24。只調整必要的更新門檻並驗證、建包、簽署及以原 owner-only 資料夾交付。B 保留 vc23，不發更新，限本機查看。

## Benefits

A 可由本人實測 Gemini 同一次回覆給出可選方向、可見等待與原地對照。B 不變更已安裝版本。

## Risks

無法保證可降版。過期、身分或資料連續性不明即停。生成內容可能不適用或被拒收，外送不能撤回，拒收也會占用額度。

## Reversibility

本人可不安裝或停止外送。不得卸載、重裝、清資料、降版、重發啟用碼、更換裝置、重設或補回額度。

## Data And Privacy Impact

原 ARM64 安裝與合成 15004，不新增外送欄位、跨程序草稿或方向保存。繼承原金鑰、密封授權、待核對、時鐘與已用次數。原截止台灣時間 2027 年 1 月 3 日 23:33，總計最多 48 次，額外費用為零，每次均由本人同意。

## Orchestrator Recommendation

建議 A。先驗證原狀態延續、錯誤來源拒絕、簽章與資產，再受限交付。先核對先前用量與紀錄，只用新合成例，不重送原內容。

## Default Safe Action

未核定不修改安裝檢查、不交付新版、不代為呼叫 Gemini。

## Blocked Files Or Phases

vc24 更新檢查、建包、簽署、發放與本人真機查核。跨片刻外送與正式 14B 仍關閉。

## Exact Founder Response Needed

請核定 V15-FULL-14B-TRIAL-U2 A 或選 B 保留 vc23。

## Resolution Status

resolved

## Exact Founder Response

**核定 V15-FULL-14B-TRIAL-U2 A，請繼續**

## Selected Option And Authorized Scope

- Selected option: A
- Authorized scope: 僅限 de560f5d75e5cdfca91b50219d46c77575043f0e 的 docs/validation/v15-14b-u2-proposal/README.md U2 A。本人原裝置同簽章 vc23 至 vc24 一次，保留原合成 15004、金鑰、密封授權、待核對、時鐘、期限與已耗額度。總計 48 次，逐次同意、零額外費用，僅原 owner-only 交付。保留正式 14B 與跨片刻外送門檻。

## Decided At And Evidence Reference

- Decided at: 2026-12-29T10:38:00.961Z
- Evidence reference: V15-FULL-14B-TRIAL-U2

## Resume Phase

implementation
