# Founder 本輪授權（session 直接引文）

> 以 `4c86fef0f02855f9be45c9005e05c3174cf1d8dc` 為受審起點，在既有授權內處理上述 F1–F3。先加入可暴露問題的原生回歸，再做最小修正；若能反證某項，交回精確程式路徑與原始測試結果。
> F1 覆蓋 pending 後 receipt／側檔／身分變化，確認零開庫保全；F2 覆蓋形狀合法但與預期效果不符、讀回失敗及 ACK 遺失，不 replay；F3 覆蓋首版零 start 拒絕，以及後續無 start／全 removed 仍可修訂。
> 只重跑受影響測試及必要 caller 回歸，不重跑已結案治理、基線或原型走讀。保留 unknown-journal 原件及 not_run，不擴充能力。維持 implementation／sequence 7；依既有候選 Git 授權追加 commit，交回完整 SHA、diff、原始 logs 與測例映射，停止待複審。

這是先前限定實作／合成驗證／候選 Git 授權的延續，不構成成果接受、ADR接受、phase推進或產品範圍擴張。原核定計畫與授權見 parent candidate 的證據目錄。本輪未執行 workflow 命令。
