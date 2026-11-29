# 正式工程計畫證據發布索引

狀態：**正式工程計畫證據已發布，待獨立審閱**。發布不構成工程計畫接受或 implementation 授權。

本次發布日期：2026-11-30（Asia/Taipei，依本輪 client 日期）；branch／證據目錄的 20261129 後綴沿用 Founder 指定，不改原始操作日期或 UTC 時間。

- Repository: https://github.com/mattlin715/life-os
- Branch: `codex/a-f1-engineering-plan-evidence-20261129`
- 唯一 parent 基準：`0e8e464c2a6057ec557f315571f3e9e0c80f550f`

## 完整正式文件

- [正式 Product Review：限定產品邊界 approved](after/PRODUCT_REVIEW.md)
- [正式 Engineering Plan：pending](after/ENGINEERING_PLAN.md)
- [正式 Mission：ready](after/CURRENT_MISSION.md)
- [原始操作結果報告](REPORT.md)
- [原始操作證據索引](INDEX.md)
- [原始正式操作授權](AUTHORIZATION.md)

## 控制面必須區分

1. **發布 branch 的 `.ai/workflow`**：完整保留 parent 的基準來源，R3 `android-pilot-byo-gemini-r1`、human_decision_required／sequence **56**。它不是目前活動控制面，不用它重做取消、封存、start、恢復或回填。
2. **正式原工程 checkout** `/workspace/r3-governance-source`：最後正式操作為 A-F1 `a-f1-host-feasibility-20261128`、engineering_planning／sequence **5**；mission ready、Product Review 限定 approved、Engineering Plan pending。見 [操作後 state](after/WORKFLOW_STATE.json) 與 [操作後 events](after/EVENTS.jsonl)。
3. 本目錄 before/、after/、steps/、prepared/ 都是證據快照，不是另一套活動 workflow。prepared/ 是作者準備稿；正式最終文件以 after/ 為準。

本次發布未執行任何 workflow 命令，未更動正式控制面。原始報告中的「未 commit／push 本輪結果」記載正式操作當時的事實；此發布另外獲授權，以獨立 checkout 僅保存證據，沒有改寫原文。

## 命令、序號、保全及 hashes

- [實際操作命令與 exits](commands.jsonl)、[完整原始 logs](logs/)
- [機器可讀操作結果／保全比對](RESULT.json)、[前檢及工具 hashes](PREFLIGHT.json)
- [初始 mission／state／events](before/)、[最終 mission／state／events](after/)、[逐步 before/after](steps/)
- [原始證據逐檔 hashes](SHA256SUMS)
- [發布複製比對、零位元組 log 清單](PUBLICATION_CHECKS.json)
- [完整新增檔案清單](FILES.md)、[發布目錄 hashes](PUBLISHED_SHA256SUMS)

正式操作只追加四筆事件，sequence 1→2→3→4→5；原事件前綴、655 個 HISTORY／治理 receipts、其他既有變更及 Git index 依原始保全紀錄保持。四個成功 mutation 本身沒有 stdout/stderr，0-byte logs 原樣保存，不補寫成功訊息。完整命令／exit／state/event 快照照原證據保留。

## 已知限制及未驗事項

原始文件中的限制不改：intake 格式誤判未保存完整 raw error；native 診斷的 docker top 僅有工具回應轉錄、無獨立原始 shell log；正式操作初始的一次只讀環境工具錯誤未啟動 shell，沒有 command exit／shell log。這些缺件如原報告記載，不重新生成或補造。

native 基線完整受審參照為 `54634d87ee91fe660d123b084a55f0bb501362a7`：[既有 native 證據索引](https://github.com/mattlin715/life-os/blob/54634d87ee91fe660d123b084a55f0bb501362a7/docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md)。原 exit 101 及 native 原始 logs 以該證據包為準。本包 before/native-* 是當時只讀取得的參照副本，原相對路徑及內容未改。

Windows canonical、Android／裝置、跨平台斷電耐久性、A 新能力未驗；沒有把既有 Linux baseline 升格為這些 PASS。A-X04／W-04 修正文句及相關範圍完整保留；工程計畫仍 pending。

## 本次發布授權

本 session 使用者本輪提供的授權範圍：

> 授權工程以 `0e8e464c2a6057ec557f315571f3e9e0c80f550f` 為基準，建立 `codex/a-f1-engineering-plan-evidence-20261129`，僅將本次正式 Product Review、pending Engineering Plan、實際授權、操作前後 mission／state／events、命令與 exits、保全清單及 hashes 保存於 `docs/validation/a-f1-engineering-planning-20261129/`，stage／commit／push，交回完整 SHA。
>
> 使用既有證據並保留原始 bytes；不重跑 workflow 或測試，不修改真實控制面、產品或工具，不登記工程計畫 approved、不進入 implementation、不改寫既有歷史、不修改 develop／main、不 merge／release 或接受 ADR。發布不構成工程計畫接受。

新增 PUBLICATION.md、PUBLICATION_CHECKS.json、FILES.md、PUBLISHED_SHA256SUMS 僅是本次發布索引與複製驗證；不是新原始操作輸出。沒有重跑 workflow／測試、安裝環境、修改產品／工具、接受 ADR 或開始 A-F1 實作。
