# A-F1 限定 Linux host 接受及官方操作證據

專用發布 branch：codex/a-f1-linux-host-acceptance-evidence-20261201；精確parent／產品候選：82e8b46765042856818f84db20437b0c6af8460d。正式操作發生於2026-12-01，原始時間／bytes不改；本次僅發布既有材料。**發布不構成這兩次操作結果接受。** Founder先前對限定Linux產品成果的接受，與本操作結果審閱分開。

## 最小發布清單

| 內容 | 原件／索引 |
| --- | --- |
| Founder實際成果接受及操作授權原文 | [AUTHORIZATION.md](AUTHORIZATION.md)；另見工程報告末節 |
| 本次獨立Git發布授權 | [PUBLICATION_AUTHORIZATION.md](PUBLICATION_AUTHORIZATION.md) |
| 已登記工程報告原bytes | [ENGINEERING_REPORT.md](ENGINEERING_REPORT.md)、[原準備hash](PREPARED_REPORT.sha256) |
| 操作前實際來源／單writer／保全檢查 | [PREFLIGHT.json](PREFLIGHT.json) |
| 操作前state/events（implementation／7） | [before/](before/)；含原pending報告、Git狀態及hash清單 |
| 報告登記後state/events（implementation／8） | [after-record/](after-record/) |
| transition後state/events（validation／9） | [after/](after/) |
| 實際命令、cwd、時間、exits與原始stdout/stderr | [logs/](logs/)；write-report是Markdown寫入，不是第三個官方命令 |
| 原事件前綴／逐步投影核對 | [checks/](checks/) |
| 原最終操作結果與保全 | [FINAL_RESULT.json](FINAL_RESULT.json)、[PRESERVATION.json](PRESERVATION.json) |
| 原始bytes來源對照、逐檔大小與hash | [EVIDENCE_COPIES.json](EVIDENCE_COPIES.json)、[FILES.json](FILES.json)、[SHA256SUMS](SHA256SUMS) |
| 缺件與最初診斷誤判限制 | [DIAGNOSTIC_NOTES.md](DIAGNOSTIC_NOTES.md)及下節 |

兩個官方命令原件：

1. node scripts/ai-workflow.mjs record-artifact --artifact engineering_report --status completed_with_follow_up --expected-sequence 7；exit0，seq7→8。
2. node scripts/ai-workflow.mjs transition --to validation --expected-sequence 8；exit0，seq8→9。

before/ENGINEERING_REPORT.md是寫入前pending原件；登記命令前已完成新的報告，根目錄ENGINEERING_REPORT.md是其原bytes，直到validation都相同。state/events seq7的兩份原快照bytes相同，因此只發布一份。原始logs與JSON不修改路徑／內容；來源位置與本包對應詳見EVIDENCE_COPIES.json。

## 控制面及範圍

正式 `/workspace/r3-governance-source` 仍validation／sequence9；repository_verify及manual_ui保持not_run，Theory Alignment Review保持pending。只有ENGINEERING_REPORT.md、WORKFLOW_STATE.json、EVENTS.jsonl在原操作中改變；655保護檔、十個產品來源、工具、原index與R3 archive/receipts均未變。本次發布未再次操作它們。

本branch的活動 `.ai/workflow` 繼承parent中的基準R3 human_decision_required／sequence56，**不是正式validation9**。docs中的before/after是操作證據副本，禁止回填、重做R3／start或拿證據branch當活動控制面。候選來源及原工程報告引用既有三批固定證據，不複製大型source／測試DB結果包。

本包沒有Theory Alignment Review草案或approved登記；草案只在回覆。canonical Windows、Android／裝置／斷電耐久性及原unknown-journal recovery not_run不改判。沒有新操作結果接受、completed、archive、ADR接受、merge或release。

## 缺件與可聲稱範圍

- 兩個官方命令的stdout／stderr原檔均為零bytes：原命令成功時沒有輸出，不是遺失；exit JSON與前後事件／state提供實際結果。
- 最初只讀程序掃描誤將自身父bash列為workflow程序，原trace只留session工具輸出，沒有獨立raw log；DIAGNOSTIC_NOTES.md如實保存此限制，不補造stderr。正確分類後preflight無其他workflow operator；不宣稱跨機lease。
- 早期原型初始化、舊intake格式誤判等較早缺件仍依既有候選報告披露，不由本包重製或補寫。未執行的Windows／manual UI驗證沒有可發布PASS原件。
- 較完整的本機逐步重複快照與任務腳本不是最小包必要材料，未重複發布；本包包含所需7／8／9三個state/events映像及所有實際命令logs。

在repository root只讀執行 `sha256sum -c docs/validation/a-f1-linux-host-acceptance-20261201/SHA256SUMS` 可核對本目錄原件與新增索引；這是完整性檢查，不是重跑原操作／產品驗證。FILES.json不包含自己與manifest，manifest包含FILES.json、排除自己。原件已逐一與本機既有SHA256SUMS核對及byte比較。
