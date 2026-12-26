# 11B A 查核索引

依[架構 11 評估矩陣](../../architecture/11_Cross_Experience_Reflection_Design_Gate.md#founder-approved-evaluation-matrix)及[本次驗證計畫](../v15-11b/VERIFY.md)整理。下表列出可重現的測試和工程證據邊界。所有通過項目的模型回覆均為離線合成。沒有執行 14B，也沒有用合成通過取代 Android 或服務端結果。

| 要查的情境 | 本次檢查 | 還不能據此判定的部分 |
| --- | --- | --- |
| 只選取、開預覽、取消、拒絕 | comparison、timeline、draft 三條手機流程。取消預覽無 attempt。關閉生成稿不冒充拒絕。只有明確拒絕才有 rejected | 實機背景切換、系統關閉與長時間計時 |
| 同一同意重送、逾時、斷線 | eligibility_one_shot、exact_bounds、disconnect_unknown、orphan_expires。拒絕重送，119／120 秒及會話 24 小時邊界，uncertain 重開後無封包及接受資格 | 實機金鑰變更、真實服務超時、重導、停用與跨用途舊同意的完整矩陣 |
| 來源數、日期、不同事件 | 比較限兩件。重複及變化另外檢查同日不足、跨當地午夜、無效範圍、僅一件有回答、重複版本。改選回答後清掉原確認 | 同一事件換句話說仍須本人判斷。跨時區及日光節約切換時段未實機驗證 |
| 只有理解、帶著理解和後來片刻 | perspective 及 comparison 流程。觀點單獨只供提問，另行核對新片刻及理解。未選母片刻不送。協助起草的理解不再充當本人自寫觀點 | 各入口實機操作與完整三語引導 |
| 支持、反例、沒有結論、錯誤引用 | period_checks、exact_bounds、disconnect_unknown。核對每筆引文、別名、角色、UTF-8 邊界及用途。允許 none 或 insufficient。缺反例須交代未知 | 反例究竟有沒有降低信心、替代解釋品質、敏感或因果推論的所有自然語言變體 |
| 變更發生在送出前或結果後 | source_changes、timeline_consent 驗證過時來源、過時回答與舊影響預覽遭拒。已接受的舊看法失效，舊封包清除 | 實機送出中的競態與遲到回應 |
| 接受、改後接受、個別版本清除、失效後刪除 | accept_edit、purge_one、comparison、timeline。檢查重開、匯出及反覆刪除，刪最後來源後搜尋合成標記。失效項只留本人接受的現行文字和非正文依賴 | 裝置外匯出副本及已送內容無法撤回 |
| 起草與獨立的保存決定 | draft_select、draft、comparison。測試撤銷、未採用即要求保存、兩種作者、選取順序、原目標修訂、保留本機出處、來源或理解刪除、摘要替換、雙掛禁制 | 不宣稱固定示例能證明生成稿品質。歷史內容已刪除時不從其他版本重算或還原原文 |
| 清理及回復 | batch_rollback、orphan_expires、原生程序重啟、64 筆上限、受損鏈拒絕。完整檢查以固定的 Linux 測試程式執行 | Android 真實儲存壓力、實機啟停及 Keystore／SAF |
| 停用、服務、語系與裝置 | 只有非 Android 的測試編譯能產生跨經驗離線示例。ARM64 函式庫與內嵌前端已核對 | 無真實 Gemini 品質成績，S1–S3 及三語本人矩陣仍待驗。Windows canonical 依工程計畫留在完整來源的 validation |

短名對應 [13 項測試全名](comparison.txt)。另見 [Rust 測試](../../../src-tauri/src/full_compare_tests.rs)、[手機流程](phone.txt)、[新建資料庫驗證](schema.txt)和[原生全套紀錄](native.txt)。
