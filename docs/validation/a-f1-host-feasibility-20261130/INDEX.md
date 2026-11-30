# A-F1 host feasibility 候選證據索引

**A-F1 工程候選待獨立審閱**；不是產品完成。兩個 Tx E unknown journal 恢復 not_run、保全停止，詳見結果報告。Windows canonical 等未驗限制不變。

| 內容 | 入口 |
| --- | --- |
| 工程結果、來源／活動控制面區分 | [ENGINEERING_RESULT.md](ENGINEERING_RESULT.md) |
| 測例映射、限定 R1 與 blocked 分支 | [TEST_MAPPING.md](TEST_MAPPING.md) |
| 全結果、實際名稱與中斷統計 | [RESULTS.json](RESULTS.json) |
| 12 組原生 caller 命令／features／命中／exits | [NATIVE_COMMANDS.md](NATIVE_COMMANDS.md) |
| 原始失敗及未驗／缺件 | [FAILURES_AND_LIMITATIONS.md](FAILURES_AND_LIMITATIONS.md) |
| 實作授權與理解確認分列 | [AUTHORIZATION_AND_UNDERSTANDING.md](AUTHORIZATION_AND_UNDERSTANDING.md) |
| source10檔與受審完整SHA | [SOURCE_BINDING.json](SOURCE_BINDING.json)／[TRACKED_PRODUCT_DIFF.patch](TRACKED_PRODUCT_DIFF.patch) |
| 原 checkout 保全 | [PRESERVATION.json](PRESERVATION.json) |
| 自身 W1–W11、三表及回述 | [walkthrough/WALKTHROUGH.md](walkthrough/WALKTHROUGH.md) |
| 249原始操作與74組PNG／DOM／text | [walkthrough/actions.jsonl](walkthrough/actions.jsonl)／[walkthrough/evidence/](walkthrough/evidence/) |
| sandbox實際畫面／commandline | [walkthrough/diagnostics/](walkthrough/diagnostics/) |
| A前純v5抽取證據 | [v5-extraction/PHASE_ONE_RESULTS.json](v5-extraction/PHASE_ONE_RESULTS.json)／[v5-extraction/logs/](v5-extraction/logs/) |
| A各次測試／caller原始輸出與exits | [a-host/logs/](a-host/logs/)／[a-host/commands.jsonl](a-host/commands.jsonl) |
| 計數誤判原件及更正 | [a-host/MATRIX_RESULTS.parser-original.json](a-host/MATRIX_RESULTS.parser-original.json)／[a-host/MATRIX_RESULTS.corrected.json](a-host/MATRIX_RESULTS.corrected.json) |
| 最終真中斷DB/journal／逐檔hash／child命令 | [a-host/evidence/attempt-08/](a-host/evidence/attempt-08/) |
| NULL receipt 原始失敗DB／首次 unknown journal | [a-host/evidence/attempt-03/](a-host/evidence/attempt-03/)／[a-host/evidence/attempt-05/](a-host/evidence/attempt-05/) |
| 正式計畫approved／implementation進入的既有原件 | [operations/steps/](operations/steps/)／[operations/logs/](operations/logs/) |
| 既有固定native環境依據／Docker入口 | [environment/](environment/)／[v5-extraction/START_CONTAINER_COMMAND.json](v5-extraction/START_CONTAINER_COMMAND.json) |
| 全部新增／修改檔、大小、hash | [FILES.json](FILES.json)／[SHA256SUMS](SHA256SUMS) |
| 原始bytes逐份複製核對 | [EVIDENCE_COPIES.json](EVIDENCE_COPIES.json) |

候選 branch 活動 `.ai` 仍為基準R3 seq56，並非正式 checkout 的 implementation seq7；本目錄僅保存操作副本，不可複製回填或在候選重做 workflow。Git candidate parent 固定0e8e464c2a6057ec557f315571f3e9e0c80f550f。Commit自身SHA及實際push結果由交付回覆提供（不可能將自己的SHA嵌入同一commit）。

保留所有原始測試命令logs及失敗；為避免重複巨型包，發布final attempt08全部binary快照、attempt03原始缺陷、attempt05首次unknown journal；其他中間成功attempt的重複DB快照仍留原session，未發布，不宣稱本包包含它們。早期失敗source版本／測試原件也保存；沒有重製原始操作輸出。Snapshot中的 dev/inode 等是原平台觀察值，Git下載後不會保留檔案系統identity／mode600，因此不能把下載副本直接當活動profile接管。所有fixture皆為合成資料。

固定舊基線／原exit101： https://github.com/mattlin715/life-os/blob/54634d87ee91fe660d123b084a55f0bb501362a7/docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md 。本次原型完整性只讀驗證在 operations/logs/handoff-integrity-final.*，不是native或Windows canonical PASS。

打包逐份 bytes／113 個 snapshot manifests 與最後保全檢核：[PACKAGING_CHECK.json](PACKAGING_CHECK.json)。在 repository root 可用 `sha256sum -c docs/validation/a-f1-host-feasibility-20261130/SHA256SUMS` 檢查 source10檔及所有交付檔（manifest排除自身）；這是完整性檢查，不是 workflow 或產品驗證。兩個本輪測試容器已正常 stop（exit0），image/cache/原始證據保留，未處理舊基線環境。
