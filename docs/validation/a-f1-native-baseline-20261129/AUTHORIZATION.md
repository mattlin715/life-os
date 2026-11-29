# Native baseline 本輪授權

使用者於本 session 明確核定：

> 授權建立或選用具備既有 CI native 開發套件及必要相依的 Linux x86_64 Cloud 環境，僅執行固定來源 `0e8e464c2a6057ec557f315571f3e9e0c80f550f` 的既有 native 基線。沿用 Rust／Cargo 1.96.1、Node 24.18.0、pnpm 11.10.0 與現有 lockfiles；允許取得指定來源、環境套件及鎖定依賴。
>
> 保留原工程 checkout 與全部失敗證據。新環境不得接管、複製回填或操作活動 workflow，不得修改產品來源、features、CI、verifier、工具鏈檔或 lockfiles，不得 stage／commit／push、接受 ADR 或開始 A-F1 實作。停止於「native 基線結果待獨立審閱」。

執行要求：先確認開發 metadata，再執行原 writer 命令；編譯前置通過後執行已列適用 native caller 回歸；不重跑 Node 檢查、不修改程式求通過，原 exit 101 另存，不覆寫。
