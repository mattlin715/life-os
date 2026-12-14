# 證據索引

以下每個檔案的原／公開 hashes 及 byte-exact/derived 狀態見 [mapping](ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json)。不要把 redacted command、摘要或後來分析當作原始輸出。

| 原始 ZIP | SHA-256 | 成員數 | 原清單核對 |
|---|---|---:|---:|
| 首次初始化及早期失敗 | e67f9090948e32e091bf1198a91e020aa83831da0db2e51fa73dab0642d32ee6 | 348 | 266 次逐檔 |
| 第 04 段 guard 停止 | d451ea2f91a589f14bf390e3c745cd9be5af540aaab6bc25184e4d65205ea155 | 39 | 38 次逐檔 |
| 第 05 段唯讀擷取 | 009b0544341f318518b82f7bd6eef8f70bd945bacddcd16196fcc53ef65cf04c | 106 | 105 次逐檔 |

原清單可能涵蓋重複檔或副本，數量是核對次數，不說成獨立案例／測試數。

## 主要檔案

- [首次空 DB](device/first-init/life-os-fresh-20261215-015206-232/03b-readonly-native-snapshot/fresh-before-save.db)
- [首次 fresh receipt](device/first-init/life-os-fresh-20261215-015206-232/03b-readonly-native-snapshot/fresh-before-save.receipt.json)
- [首次 native 身分](device/first-init/life-os-fresh-20261215-015206-232/03b-readonly-native-snapshot/identities-before-export.stdout)
- [第 04 段原停止紀錄](device/phase04/04-save-cold-reopen/STOP.json)
- [目前保存 DB](device/phase05/05-readonly-after-process-change/current-saved.db)
- [目前 fresh receipt](device/phase05/05-readonly-after-process-change/current-saved.receipt.json)
- [目前 FLOCK 原輸出](device/phase05/05-readonly-after-process-change/current-owner-fdinfo-261.stdout)
- [目前 stat 原輸出](device/phase05/05-readonly-after-process-change/current-saved-identities-before.stdout)
- [目前 PID logcat 原輸出](device/phase05/05-readonly-after-process-change/current-app-logcat.stdout)
- [DB/native 獨立分析](analysis/received-phase05/DB_AND_NATIVE_ANALYSIS.json)
- [使用者操作／讀回確認轉錄](analysis/received-phase05/USER_CONFIRMATION_TRANSCRIBED.txt)
- [後續確認 supplement](analysis/received-phase05/USER_CONFIRMATION_SUPPLEMENT.json)

## 命令、失敗與原件

- [COMMAND_RESULTS.json](COMMAND_RESULTS.json)：119 筆 command/result 的公開路徑，116 exit0、3 exit1；原生失敗與 PowerShell helper 例外分開。
- [device/first-init/](device/first-init/)：前檢、更新/clear、首次 launch、03b、原 blank READY guard、兩張原黑圖及早期 unauthorized 輸出。
- [device/phase04/](device/phase04/)：程序改變時的 9 筆唯讀查詢與 STOP；尚未進 force-stop/start。
- [device/phase05/](device/phase05/)：25 筆唯讀查詢、完整 DB/receipt/lock、前後 stat/hashes/names。
- [console/](console/)：使用者上傳 console 的公開 redacted 副本；已明列非原始 bytes。
- [execution-helpers/](execution-helpers/)：提供過的 Windows 腳本與 static-review；只作當時命令意圖對照，含 placeholders，**不要重新執行**。
- [analysis/](analysis/)：當時保存的分析與後續確認，保留歷史 pending，不以後來結論改寫它們。

## 授權、保全及可獨立核對範圍

- [Founder 原文轉錄](FOUNDER_AUTHORIZATION_AND_CONFIRMATIONS.txt)：本輪發布、既有資料清除、Windows ADB 選擇、保存及系統強制停止後讀回確認。
- [來源與 APK 綁定](SOURCE_AND_APK_BINDING.json)、[正式 checkout 前檢](PREFLIGHT.json)、[保全後核對](PRESERVATION_AFTER.json)。candidate 控制面為歷史 R3，正式工作仍 implementation/sequence23。
- [公開方式](PUBLICATION_POLICY.json)、[原 ZIP hashes](ARCHIVE_REFERENCES.json)、[逐來源檔對照](ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json)。完整 ZIP 不公開，原件仍在使用者 Windows／工程 repo 外。
- [公開檔案校驗](SHA256SUMS)、[新增清單](CHANGED_FILES.txt)。原 Windows manifests 只針對原檔；公開衍生檔應使用此目錄校驗。
- [唯讀審閱 helper](review-helpers/audit_published_evidence.py)：Python stdlib，可在此目錄執行 `python review-helpers/audit_published_evidence.py .`；不接觸裝置、workflow、Git 或測試 runner，只核對已發布檔案與合成 DB。結果只屬證據一致性，不是裝置重新驗證或完整 P0 PASS。

缺件：保存後/停止前 DB 快照、手動 stop/start 的同期 ADB 命令、部分 PowerShell 例外 raw 檔、聊天照片原件 bytes。沒有重新產生任何缺少的原始輸出。完整未驗限制見 REPORT.md。
