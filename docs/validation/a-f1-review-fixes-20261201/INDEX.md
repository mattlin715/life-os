# A-F1 F1–F3 複審索引

受審起點：`4c86fef0f02855f9be45c9005e05c3174cf1d8dc`。本次為同一候選branch追加commit；停止待獨立複審，正式workflow仍implementation／sequence7。

- [結果與精確判定](REPORT.md)
- [授權](AUTHORIZATION.md)
- [測例映射](TEST_MAPPING.md)
- [所有實際命令、命中、exits及raw log hashes](RESULTS.json)
- [完整原始logs](logs/)
- [三檔實際diff](DIFF.patch)／[來源綁定](SOURCE_BINDING.json)
- [修正前source／各次測試建置更正](regression-before-fix/)／[首輪修正source](after-fix-attempt-01/)
- [原始故障／最終F1–F3／新journal快照](evidence/)
- [保全](PRESERVATION.json)／[執行前hashes](before/ALL_HASHES.json)
- [原始bytes複製核對](EVIDENCE_COPIES.json)／[所有本機測試snapshot保存清單與發布選擇](LOCAL_EVIDENCE_MANIFEST.json)
- [新增／修改檔案清單及hashes](FILES.json)／[SHA256SUMS](SHA256SUMS)

先讀RESULTS中 `original_unknown_journal_cases`：舊兩個zero-header journal的recovery仍not_run，原件繼承自parent commit完全不變。`new_AX03_run`是新bytes的新執行，14 recovered_proven，不回填舊結論。前一輪完整證據索引在 [既有目錄](../a-f1-host-feasibility-20261130/INDEX.md)，本輪未改寫任何舊報告或原始logs。

發布所有本輪命令與原始logs、所有修正前故障快照、最終F1–F3快照及本輪不同journal的對照原件；未重複發布首輪成功targeted快照或完整host suite其他既有測例的重複DB bytes，這些仍保存本機並列完整hashes。沒有source壓縮包，也沒有以摘要補造原始輸出。

在repository root執行 `sha256sum -c docs/validation/a-f1-review-fixes-20261201/SHA256SUMS` 可只讀核對三個來源檔與本目錄全部檔案（manifest排除自己）。hash清單不聲稱下載後能保留原inode／private mode，因此不得接管這些fixture為活動profile。

候選branch的 `.ai`仍為基準R3處置前控制面，不是正式implementation7。禁止從證據checkout重跑workflow／回填state/events。完整候選SHA與commit/push實際結果在交付回覆，不可能寫入同一commit自身。
