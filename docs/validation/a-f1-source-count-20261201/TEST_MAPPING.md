# A-X10 來源數量邊界補證

本表只補原報告明列未驗的來源數量，不回寫舊證據、不重開 F1–F3。原規範為每版1–32來源，removed亦計入總數；原型／產品設計未變。

兩個新增 native test，完整前綴 `schema_v5_migration::a_f1_host::tests::`：

- `ax10_source_count_create_32_exact_readback_and_0_33_refusal`
- `ax10_source_count_revise_32_including_removed_and_0_33_refusal`

| 子案例／case JSON | 輸入組合 | 必要斷言與實際結果 |
| --- | --- | --- |
| AX10-create-32 | 32個不同、active、精確current source revisions；1 start＋31 later | 成功；32個source/revision及ordinal1–32逐一相等；新理解revision與回傳相同；關閉Owner再正常admit重讀完全相等；committed_current。 |
| AX10-revise-32 | Keep1–32：1 retained removed start＋31 bound | 成功；seq2，全部refs與上版精確一致（removed無source/revision ID）；正常重開相等；committed_current。 |
| AX10-create-0 | 空集合；合法正文／標題、新handle | begin接受，submit精確a_source_count；業務圖不變；一筆新not_applied metadata。空集合必然也無start，此處不以start錯誤作數量證據。 |
| AX10-create-33 | 33個不同active/current source revisions；1 start＋32 later | 精確a_source_count；不是重複來源／stale／start錯誤；業務圖不變，僅新增合法not_applied receipt。 |
| AX10-revise-0 | 最新head/revision、合法正文／標題、新handle、空集合 | 精確a_source_count；沒有stale；業務圖不變，僅新增合法not_applied receipt。 |
| AX10-revise-33 | Keep1–32（含1 removed）＋Add第33個獨立active/current source，role=later | 合計33＝1removed＋32bound；保留原唯一start，無重複Keep／source。精確a_source_count；若忽略removed將錯誤接受，因此此項直接證明removed計數。 |

setup只用既有Owner begin/submit及全新合成Moment。先獨立檢查33個source IDs互異且current revisions有效；修訂刪除其中原start以產生removed，再Keep原ordinal，沒有raw DML偽造來源狀態。正式資料、workflow與產品實作未碰。

拒絕前後以既有 `product_digest` 比較core operation_manifest及A五張業務表；另比對所有既有receipt metadata不變，且恰多一筆not_applied，kind／prepared_at／settled_at正確、結果IDs為null，再由status查回。完整S3在既有read_connection執行。DB原始bytes確實改變，是合法receipt metadata交易；不把它報成業務寫入或「全DB零寫入」。before/after DB及HASHES原件另存。

targeted與完整host suite各自執行上述六子案例；是兩個native test各含三子案例，不是六個獨立native test。targeted的2項已含在host suite30項，不能加總成32個不同測試。所有case JSON分別在evidence/targeted及evidence/host-suite，不互相代替。
