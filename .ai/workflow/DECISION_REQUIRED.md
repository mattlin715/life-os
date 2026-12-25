# Decision Required

Status: resolved
- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: orchestrator
- Created at: 2026-12-24T16:36:58.716665+00:00
- Updated at: 2026-12-24T16:36:58.716665+00:00

## Decision ID

V15-FULL-11B

## Sprint ID

v15-android-core-experience

## Decision Summary

本次 13A 處置已具備。核定範圍見 a4aea5c355580eac9adbb194c29387c9a6044465 的 docs/validation/v15-11b/README.md、CONTRACT.md 和 VERIFY.md。15004 提議 DDL SHA-256 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2。

## Why Automation Stopped

ADR-0010 及架構 11 要求精確資料、清理、停用回復和驗證方案另行核定。13A-R6 A 只允許本次③④代驗，不含上述實作。

## Relevant Constitution Clauses

docs/00_Constitution.md 的本人自主、AI 權限、隱私、證據與推論分離。

## Relevant Primary Definitions

docs/06_Memory.md、Reflection.md、09_AI.md、10_Privacy.md、架構 11 與 12。

## Relevant ADRs

ADR-0007、0009、0010、0011、0012，已核定 Full 01 A 與 02 A 限定範圍。0013、0014 狀態不動。

## Available Options

A 依上述固定契約僅核准全新隔離合成 15004 的限定工程，含單次比較、限定 3B 和 6A、另行非比較觀點提問與多來源起草、接受、失效、清理和回復。B 保留 15003 及本機並讀，暫不實作。

## Benefits

A 可補上多片刻、帶理解、後來片刻的 AI 入口，並在資料不足時保留本人決定權。B 暫不增加資料及處理用途。

## Risks

資料身分不相容，限定 R1 可能先回寫日誌。接受假設會保存一份當次內容與 AI 原件，來源變動後失去原封包，已送出與匯出的副本不可撤回。

## Reversibility

全新乾淨環境，無資料遷移。停用新功能仍可查回、讀取、匯出、清除及刪除。禁止降版覆寫。

## Data And Privacy Impact

僅合成，無私人內容或新增費用。真實測試另需安全原生 BYOK、已核准額度和逐次明示同意。不得在聊天提供金鑰。

## Orchestrator Recommendation

建議 A，從兩件獨立片刻的有限差異做首個完整切片。通過各自驗證後順序擴展，保留 14B。無須重做已處置的 13A。

## Default Safe Action

未核定維持 B 的限制，不接入擬議 SQL 或外送。

## Blocked Files Or Phases

不改既有資料、正式環境、ADR 狀態、R3 或 M2-D／036。禁止繞過 14B 或自動啟用、合併或發布。

## Exact Founder Response Needed

請回覆「核定 V15-FULL-11B A，限全新合成 15004，保留 14B」或 B，亦可明列不同限制。

## Resolution Status

resolved

## Exact Founder Response

我核定 V15-FULL-11B A，限全新合成 15004，保留 14B。請繼續。

## Selected Option And Authorized Scope

- Selected option: A
- Authorized scope: 依 a4aea5c355580eac9adbb194c29387c9a6044465 的 V15-FULL-11B A、CONTRACT.md 及 VERIFY.md，限全新隔離合成 15004、DDL 374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2。從兩件差異開始，保留 14B、15B、16B，禁止遷移、舊庫、私人資料、額外費用或自動啟用。

## Decided At And Evidence Reference

- Decided at: 2026-12-24T16:44:27.961Z
- Evidence reference: V15-FULL-11B

## Resume Phase

implementation
