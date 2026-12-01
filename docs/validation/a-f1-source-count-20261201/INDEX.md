# A-X10 來源數量邊界補證索引

起點：`5e9ec73685310fefc77d7535c65965c74fa13f04`。只新增測試與本目錄，原實作不變；停止於「來源數量邊界補證待獨立審閱」。

- [報告](REPORT.md)／[授權原文](AUTHORIZATION.md)
- [更新測例映射](TEST_MAPPING.md)：新建／修訂各0、32、33，修訂含removed。
- [實際命令、命中、exits、案例與hashes](RESULTS.json)／[完整raw logs](logs/)
- [targeted六子案例及原始DB快照](evidence/targeted/)／[完整suite內六子案例及快照](evidence/host-suite/)
- [單一測試檔diff](DIFF.patch)／[來源綁定](SOURCE_BINDING.json)／[完整測試source hashes](FINAL_SOURCE_HASHES.json)
- [保全](PRESERVATION.json)／[原始bytes複製核對](EVIDENCE_COPIES.json)
- [本機所有fixture保存清單與發布選擇](LOCAL_EVIDENCE_MANIFEST.json)
- [變更／新增檔清單](FILES.json)／[SHA256SUMS](SHA256SUMS)

舊來源數量not_run的歷史報告不回寫；本目錄是其後的新增證據。[前輪F1–F3證據](../a-f1-review-fixes-20261201/INDEX.md)與[原候選證據](../a-f1-host-feasibility-20261130/INDEX.md)保留。原兩個unknown-journal recovery仍not_run；本次新fixture結果分列於RESULTS.json。

發布全部命令／raw logs與兩次執行的AX10原始case／before-after DB／逐檔hashes；完整suite其他既有case的重複DB快照仍保留本機，逐檔列在LOCAL_EVIDENCE_MANIFEST.json，不聲稱已全部重複發布。本目錄沒有source壓縮包或重製舊操作輸出。

正式checkout仍implementation／sequence7；發布branch `.ai`為基準控制面，不能當活動狀態或回填。source/hash檢查可在repo root只讀執行 `sha256sum -c docs/validation/a-f1-source-count-20261201/SHA256SUMS`；這不是native測試或workflow命令。manifest排除自己，FILES.json排除自己及manifest。Git下載不保留原inode/private modes，不得接管fixture。

完整候選SHA及實際commit/push結果由交付回覆提供，不嵌入自身commit。沒有merge／release／ADR接受或completed。
