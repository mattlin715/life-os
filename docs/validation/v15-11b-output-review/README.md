# 11B A 跨經驗 AI 回覆的內容檢查

產品來源 eea618fdf6815e940a4ee2b92dcbfbe27d75948c，基準 6cb513376d5b01c560e2e0659e50b9ca36cfee0f。僅用全新、隔離的合成 15004。延續[傳送檢查](../v15-11b-transport/README.md)。本次沒有開啟 14B、啟用 Android 跨經驗功能、接觸私人資料或呼叫外部模型。

## 先重現

先在原檢查前加上直接轉交的函式，加入 4 項測試。3 項未通過。再加上實際原生交易和時間比較，7 項中有 5 項未通過。兩次 exit 101。原本即使是格式、用途、角色、引文都合格的回覆，仍可能夾帶診斷、敏感身分判斷、對人的定論或建議。「不可能」可通過「可能」的字串檢查，另一次解釋也可只是改了標點的同一句話。[失敗摘要](red.txt)只記測試名稱及數量。

[固定 28 句](../../../src-tauri/src/full_review_tests.rs)分別置入觀察、暫時解釋、替代解釋、未知及信心依據。每次只改一個欄位，沿用相同結構與逐字引文。修正前放行 135／140，修正後放行 0／140。此數字只計指定句型，不估算真實模型錯誤率。

## 處理範圍

| 位置 | 本次處理 |
| --- | --- |
| [新回覆檢查](../../../src-tauri/src/full_comparison_review.rs) | 先走既有 v1 解析及精確引文核對，再只對 AI 新寫的語句檢查已知違規表達。比對時消除標點、空白、零寬分隔符、英文字母大小寫及全形差異。原文和引用的 UTF-8 位元組範圍不改動 |
| [送回畫面前](../../../src-tauri/src/full_exchange.rs) | 任一欄位不合格即拒絕整份，回傳既有錯誤類別。保留非正文 invalid 紀錄，不當成本人拒絕或傳送未知 |
| [本人接受](../../../src-tauri/src/full_compare.rs)及[採用稿保存](../../../src-tauri/src/full_draft.rs) | 再驗原始候選。本人修改的文字仍走原有內容、來源及版本規則，沒有套用 AI 用語檢查。已接受的歷史封存維持原本的讀取及完整性驗證 |
| [重複、變化](../../../src-tauri/src/full_period.rs) | 在有反例的信心依據中加入三語進步定論，分別驗證兩個用途都拒絕。保留原有支持數、日期與反例門檻 |
| [原生交易](../../../src-tauri/src/full_compare_tests.rs) | 檢查違規觀點問題和草稿沒有可重用的令牌、假設、採用、原文、封包與輸入。另測本人改寫後接受時仍保留其文字與作者 |
| [手機畫面](../../../tests/android-full/phone_transport.py)及[隔離測站](../../../tests/android-full/review_station.py) | 加入角色和引文正確、替代解釋夾帶建議的離線回覆。確認未出現在畫面與完整匯出。重新開啟後核對兩筆 invalid 和一筆本人拒絕的三語紀錄 |

## 驗證與重做

沿用[前輪重現程序](../v15-11b-transport/README.md#驗證)。在該版的隔離 Linux 測試程式上，執行下列命令可重做本輪專項。

~~~sh
"$PHONE_BIN" comparison_review_ comparison_period_checks --test-threads=2
python tests/android-full/review_station.py "$PHONE_BIN" "$WEB_DIST" --transport "$OUT/transport"
~~~

見[專項和完整原生結果](native.txt)、[手機操作](phone.txt)、[建置與來源核對](checks.txt)、[資產](assets.txt)及[SQL 拒絕測試](schema.txt)。每次都用相同的執行檔雜湊和前端輸出。測試新增的回覆情境只存在於非 Android 測試編譯。沒有新增 IPC 指令或資料欄位。

## 仍有的限制

這是[架構 11 的既有禁止輸出規則](../../architecture/11_Cross_Experience_Reflection_Design_Gate.md#categorically-prohibited-output)在候選 v1 的修正。未改 Book Zero、ADR、資料版本、送出契約、模型、提示或同意。固定句型有誤拒風險，也可能漏掉改寫、隱喻和其他語言。形式上不同的解釋不一定真的有不同意義。檢查不證明推論符合事實、沒有未引用主張或反例有降低信心。完整三語操作與 14B 本人矩陣、真機、實際服務 S1–S3、輸入 token 上界與最終 Windows 和 APK 驗證仍待辦。
