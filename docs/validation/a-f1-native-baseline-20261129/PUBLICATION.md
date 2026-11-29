# A-F1 native 基線證據發布索引

狀態：**native 基線結果待獨立審閱**。發布不構成成果接受或工程計畫 approved。

- Repository: https://github.com/mattlin715/life-os
- 專用 branch: `codex/a-f1-native-baseline-evidence-20261129`。
- 唯一 parent／來源基準：`0e8e464c2a6057ec557f315571f3e9e0c80f550f`。
- 本次僅發布既有證據，沒有重跑測試、環境安裝或 workflow；原始報告／logs／hashes 保留 bytes。

## 讀取入口

- [原始結果報告](REPORT.md)
- [原始證據索引](INDEX.md)
- [原始完整命令與結果](BASELINE_RESULTS.json)、[命令紀錄](commands.jsonl)
- [原始環境紀錄](ENVIRONMENT.json)、[來源綁定](SOURCE_BINDING.json)
- [原始保全比對](PRESERVATION.json)
- [診斷限制與缺件](DIAGNOSTIC_NOTES.md)
- [原 exit 101 的同 bytes log 副本](prior-attempt/baseline-experience-write.log)
- [12 份測試 log 清單及逐檔複製比對](PUBLICATION_CHECKS.json)
- [完整新增檔案清單](FILES.md)
- [原始證據 hashes](SHA256SUMS)、[本發布目錄 hashes](PUBLISHED_SHA256SUMS)

## 控制面及平台界線

證據 branch 的 `.ai/workflow` 完整保留 parent 的 R3 處置前狀態（sequence 56），只是基準來源，不能當作目前活動 intake。原工程 checkout 保持 A-F1 intake／draft、sequence 1，工程計畫 pending；本次沒有複製回填或操作控制面。

12 次既有 Cargo 測試命令共 146 次測試執行，保留 default／明示 desktop／default+Founder／no-default 的各組結果及跨 feature 重複計數，不稱為 146 個不同案例。零命中 binaries 未計入 PASS。原 exit 101、盤點 exit 2 與診斷限制均保留；未保存的原始輸出沒有補造。

Windows canonical、filters 外其他 Rust cases、Android／裝置及 A-F1 新能力仍未驗。沒有接受 ADR、修改產品來源、啟動 mission 或登記 approved。

## 本次發布授權

使用者本輪明確授權以指定基準建立上述 branch，只將既有 native 基線報告、環境、命令／結果、12 份原始測試 logs、保全比對、診斷限制及 hashes 保存於本目錄，stage／commit／push；不得重跑測試、操作 workflow、修改產品來源／控制面或 develop／main、merge／release。此段為發布範圍紀錄，不是新的產品或流程授權。

新增的 PUBLICATION.md、PUBLICATION_CHECKS.json、FILES.md、PUBLISHED_SHA256SUMS 僅為發布索引及複製驗證，不冒充原始測試證據。原 logs 的絕對路徑及 UTC 時間照原 bytes 保存；可透過本索引與 copy map 找到相應的 repository 內檔案。
