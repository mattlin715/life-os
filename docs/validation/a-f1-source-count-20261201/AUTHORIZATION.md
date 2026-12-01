# 本輪 Founder 授權（session 原文）

> 以 `5e9ec73685310fefc77d7535c65965c74fa13f04` 為起點，依既有實作及候選交付授權，僅補 A-X10 來源數量邊界回歸；不重開 F1–F3 或產品設計。
>
> 使用既有 native host 操作及合成資料，至少涵蓋：
> - 新建：32條合法精確來源成功；讀回來源／revision、數量及 ordinal 完整。
> - 修訂：合計32條、包含保留的 removed 來源成功，確認 removed 計入總數。
> - 新建及修訂各自驗證空集合、33條拒絕；修訂的33條案例須包含 removed。其餘輸入保持合法，避免以重複來源、stale 或 start 錯誤代替數量邊界證據。
> - 拒絕後 core／A業務圖不變；receipt 按既有契約核對並記錄，不將合法 metadata 變化誤判為業務寫入。
>
> 先補測試，不預設修改實作。執行新增回歸及受影響 A host suite；若僅新增測試，不重跑已結案的整輪 v5 基線。若出現實作失敗，保留原始證據並說明缺陷及最小修補範圍。
>
> 保存命令、實際命中、exits、raw logs、來源 hashes，更新測例映射。依既有 Git 授權追加至候選 branch，交回完整新 SHA；不改寫舊證據，原 unknown-journal recovery not_run 維持原記錄。
>
> 停在「來源數量邊界補證待獨立審閱」。維持 implementation／sequence 7，不推進 workflow、不宣告 completed、接受 ADR 或 merge／release。
