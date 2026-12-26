# 11B A 單次傳送與回覆核對

產品來源 be6114907555cca8c050f09434038ad89bf06fbd，前一階段 f8b05f89a91923375843c429fe6f898b3ce17b31。依 [V15-FULL-11B A](../v15-15004/V15-FULL-11B.md) 限全新合成 15004。延續[前一份覆蓋表](../v15-11b-drafting/COVERAGE.md)，這次補送出前後、晚到回覆、失敗與查閱紀錄。14B 未開啟。沒有用裝置、私鑰、真實服務、私人內容或費用。

## 發現與處理

原先有確切的額度錯誤時，傳送紀錄仍可能停留在結果未知。原生回覆拆解只取第一段文字，未驗證回覆角色。離線示例又直接交給內層解析器，無法測到外層錯誤。原手機提示把額度錯誤和保存問題放在一起。

現在 [原生傳送](../../../src-tauri/src/full_exchange.rs) 保管揭露時的同一份 UTF-8 本文。消耗同意後先提交 uncertain，再重驗來源、設定、同一筆嘗試、時限、前景授權與送出的位元組。每次只能取用一次。等待服務時不持有資料庫交易或會話鎖。回覆與呈現前再次核對，舊令牌不能撤銷新選取。Android 在失去前景資格後仍可用相符令牌取消。實際網路路徑仍固定 Gemini、HTTPS、禁重導、禁代理、禁自動重試、25 秒上限。單片刻保留原有回覆解析。

| 已觀察的條件 | 處理 |
| --- | --- |
| 預覽後取消、設定先變動或授權不符 | 無外送。未消耗時無傳送紀錄。已消耗後在交付前失去前景資格可記 cancelled |
| 收到 401／403、429、重導或其他非 200 | 紀錄 failed，畫面區分拒絕存取、額度和服務失敗。沒有替代服務 |
| 交付後斷線、未取得確定結果 | 保持 uncertain，提示請勿重送。舊令牌不能再送 |
| 外層模型、角色、候選數、停止狀態、封鎖標記、文字段數或界限不符 | 拒絕回覆。檢查 65536 bytes 外層、32768 bytes 本文與有回報的用量。內層仍逐一檢查用途與引文 |
| 等待期間來源、前景或選取變動 | 不呈現或接受晚到內容。可核對到原會話的來源或前景變動記 stale。會話已撤銷時不推斷本人拒絕或送出失敗 |
| 沒有假設、回覆無效、本人主動拒絕 | 分別記 none、invalid、rejected。都沒有留下候選原文與封包。三語紀錄分開顯示 |

## 驗證

- [先重現](red.txt)。新增原生案例在只抽出共用呼叫邏輯、尚未修正時兩項失敗，exit 101。舊前端接新版合成服務時，額度不足仍出現保存提示，exit 1。期間編譯一次因 Rust 借用衝突 E0505 失敗，已修正。測站參數名稱與命令參數衝突造成兩次啟動失敗，修正測站後才記錄舊提示。
- [原生與建置](checks.txt)及[專項名稱](comparison.txt)。固定一份 Linux 測試執行檔，在測試前後核對摘要，並比對隔離抽取來源、Tauri 2.11.5 runtime 範圍和鎖檔。6 個 ignored 是隔離工具入口。ARM64 僅編譯函式庫並核對[內嵌資產](assets.txt)。[SQL 驗證](schema.txt)含 51 個預期拒絕。DDL 與舊身分檔案不變。
- [手機流程](phone.txt)。Chromium 使用本機攔截、禁止外部請求、新合成庫。送出測試依序模擬 429、403、307、斷線、錯誤角色、沒有假設、本人拒絕。每次重新選取並明示確認。每筆後檢查匯出與既有紀錄，重載後核對三語，另直接檢查原生命令拒絕。沒有把單片刻 AI 參考預設勾選延伸為跨經驗同意。
- 重現時沿用 [host.sh](../../../tests/android-full/host.sh) 的隔離抽取與鎖定依賴。以 pnpm exec vite build --mode android-v15-full 產生靜態檔，使用下列指令。每個選項使用各自的新合成根。PHONE_BIN 是 Linux 測試程式，WEB_DIST 為該版輸出目錄。

~~~sh
"$PHONE_BIN" --test-threads=2
python tests/android-full/schema.py
for mode in transport comparison draft timeline thoughts feedback verify
do
  python tests/android-full/review_station.py "$PHONE_BIN" "$WEB_DIST" --"$mode" "$OUT/$mode"
done
pnpm exec tsc --noEmit
pnpm test --run --maxWorkers=1
~~~

## 尚待查核

只有非 Android 測試編譯可使用離線傳送示例。HTTP 狀態與前景變動使用合成輸入，未量測真實網路、伺服器、生命週期、Keystore 或 SAF。用量欄位只能協助拒絕超限回覆，不能證明外送前 tokenizer 上界。真實模型相容性、語意判斷、敏感推論和反例品質均待驗。語言核對限傳送紀錄。三語揭露、同意、本人完整矩陣及 S1–S3 仍待驗。保持 Android 跨經驗功能關閉，未進入 14B。完整來源的 Windows canonical 與 APK 依核定工程計畫留待後續。
