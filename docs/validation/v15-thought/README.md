# 單一片刻的問答、回應與理解

13A 第三輪修正。修正版產品 `04ba736006e8794ab9c6f5fa686aca72d56ab21d`。前版產品 `1ac2dbc7a05d5b1118073427f22fd3098cbc3e74`，原生查核程式沿用 4c6d22c。見[本人回報](V15-FULL-13A-R2.md)、[本人操作](MANUAL.md)。

## 三個原因

1. 查核程式把每次確認都交給只接受 question 的測試入口。第一次問答已可寫入隔離原生資料庫，第二次 feedback 卻在確認後遭拒。13A 從未連到 Gemini，這次失敗不能用來判斷 Gemini 可用性。離線測試現在從核對過的單一封包取得精確引文，支援提問、對回答的觀察、對補充的回應，以及確認保留參考。沿用單次權杖、同意、原生內容驗證、失效和交易。測試適配僅編入非 Android 測試，畫面和合成文字均標明離線。未新增正式模型、離線回退或真實費用。
2. 原畫面同時列出每筆問答和每次理解修訂，即使後者沒有任何問答。沒有 AI 參考時又一律顯示「當時沒有保留 AI 的觀察與回應」。現在[片刻的思考紀錄](entry.png)依回答版本排除重複列，保留不同輪次與實際進行中的草稿。單純寫下的理解仍列於相關理解。確認送出後若未取得回應，保留已存回答並說明沒有自動重送。
3. 問題與回答和另外保留的 AI 觀察有不同的保存條件。[理解的出處](origin.png)分開呈現有依據的欄位。已保留的 AI 參考由 Full 唯讀查詢增加 answer_revision，取自既有 bound 依賴，依精確片刻版本及回答版本查回。修改、移除或換出處時不重綁到其他回答。直接寫理解或未勾選保留時，沿用本次工作階段的精確 ID，未建立新的持久關係。重整後原問答仍可從片刻查看。既有無連結資料不以時間、文字或僅有一筆猜測。

## 邊界

未修改 15003、交易、receipt、匯出格式、正式傳輸或憑證。多份片刻或理解的共同 AI 分析仍未完成。Phase 4 及 11B 必須等待 13A 五項實際查核，保留 14B。離線工程查核無法證明真實模型分析品質、裝置操作、Android 系統返回或付費可用性。未交付中途 APK，沒有新 Windows canonical 或 Founder 接受。

## 重現

使用[既有合成條件](../v15-parity/README.md)。先在測試輸出以外準備空目錄，HOST 為尚不存在的隔離目錄，TAURI 指向已鎖定 tauri-2.11.5，BIN 為下列 host.sh 產生的 Linux 測試程式，WEB 為新的 Vite 輸出。舊版對照需使用舊版執行檔和前版 WEB。

```sh
bash tests/android-full/host.sh "$HOST" "$TAURI"
pnpm exec tsc --noEmit
pnpm test --maxWorkers=1
pnpm exec vite build --mode android-v15-full --outDir "$WEB"
python tests/android-full/review_station.py "$BIN" "$WEB" --thoughts "$OUT/thoughts"
python tests/android-full/review_station.py "$BIN" "$WEB" --verify "$OUT/native"
python tests/android-full/review_station.py "$BIN" "$WEB" --feedback "$OUT/feedback"
python tests/android-full/review_station.py "$BIN" "$WEB"
python tests/android-full/review_station.py "$BIN" "$WEB" --direct "$OUT/direct"
```

僅應本人要求才加 --interactive 開啟視窗。本工作區可使用 /workspace/full/thought/core 與 /workspace/full/thought/web3。啟動前以查核程式和網站檔案摘要核對。

## 驗證結果

[退出碼](exits.txt)保留失敗、過程建置及最終各項。先在 R2 舊版重現，[16 項觀察中有 13 項失敗](baseline.txt)，都發生在本次回報的路徑。短版修正走讀 33 項通過後，增加原回答更正及換出處的四項檢查。

| 項目 | 修正版結果 |
|---|---|
| [本輪操作](solo.txt) | 單一片刻 37 項。包含[再一起看看](followup.png)、未保留、手動保留、重整、同一片刻不同輪次、拒絕、補充、失聯不重送、更正後參考失效及換出處不傳遞回答。 |
| [原生與前端](builds.txt) | Linux Rust 292 通過，6 個測試輔助入口依既有設定忽略。TypeScript、Full Vite 通過，提交後重建逐檔相同。Vitest 68 檔 634 項通過。 |
| [上輪操作](feedback3.txt) | 18 項。選取、範圍、核對、引用與編輯回歸。 |
| [原生走讀](verify3.txt)和[啟動檢查](smoke3.txt) | 19 頁，32 區段匯出，5 種失聯，來源漂移與清除，拒絕、跳過、三語、窄螢幕。未外送。 |
| [直接比對](direct3.txt) | 寫片刻的空白與填寫狀態，在 5 種寬度共 10 對 PNG 逐位元組相同。未宣告所有頁面與原件一致。 |
| [Android ARM64](embed3.txt) | 重編 dev 程式庫，122 則警告。核對 17 項嵌入資產。 [查核站 SHA-256](STATION.sha256) 另列原始檔案。 |

擴充走讀在與原生測試、前端測試並行時，重整後等首頁超過 5 秒。上輪操作在與原生測試並行時，初次載入也有一次超過 5 秒。保留失敗，待其他工作結束後分別單獨執行相同建置、資料和時間限制。未降低驗證標準。並行負載下的載入延時仍是限制。
