# Native 基線交付索引

固定來源 `0e8e464c2a6057ec557f315571f3e9e0c80f550f`；停止於 native 基線結果待獨立審閱。

- [結果報告](REPORT.md)
- [授權原文](AUTHORIZATION.md)
- [來源綁定](SOURCE_BINDING.json)
- [實際環境／image／工具](ENVIRONMENT.json)
- [實際測試命中與結果](BASELINE_RESULTS.json)
- [後續矩陣原命令](NATIVE_COMMANDS.json)、[矩陣結果](MATRIX_RESULTS.json)
- [全部已記錄設定／測試命令與 exits](commands.jsonl)
- [完整原始 logs](logs/)
- [補足環境後 writer log](logs/writer-after-environment.log)
- [原 exit 101 log 的相同 bytes 副本](prior-attempt/baseline-experience-write.log)
- [本輪診斷更正](DIAGNOSTIC_NOTES.md)
- [來源／原工作樹／舊證據保全](PRESERVATION.json)
- [Tauri 自動生成 schema 輸出](GENERATED_SCHEMA_OUTPUTS.json)
- [執行前](before/)、[執行後](after/) hash 快照
- [交付檔 SHA-256](SHA256SUMS)

不另造大型壓縮包。source.tar／source 原件依 SOURCE_BINDING.json 與 source-hashes 綁定；工具／image／target／cache 保留在本 Cloud，SHA256SUMS 不逐一列龐大工具與編譯快取。沒有發布 Git 或 image。
