# 13A 第二輪介面修正與驗證

Full 專用分支產品 `1ac2dbc7a05d5b1118073427f22fd3098cbc3e74`。基準畫面 `4c6d22c5f1c7d9d5de9beda21158c9776b74f61b`。保留[本人回報](V15-FULL-13A-R1.md)與[本人查核操作](MANUAL.md)。本輪按回報調整原型呈現。沒有變更資料庫、原生交易、權限或治理工具。

| 回報與原因 | 修正及檢查 |
|---|---|
| 分享說明與版本常駐，正文被往下推 | 兩個授權入口共用[可收合說明](consent.png)。用途、服務、模型、內容及確認操作仍可見。收合與展開都不發送。 |
| 選取列只有固定閱讀標籤 | [收合時取首句](selection.png)，至多 32 個 Unicode 碼點，超過加省略號。用純文字顯示，展開時隱藏摘要。 |
| 日期只監聽 input，部分選擇器只觸發 change，套用缺少回饋 | 兩種事件都更新，套用再讀欄位。[顯示期間與筆數](date.png)。片刻、理解、一起回看都驗證，涵蓋起迄顛倒、零筆和清除。 |
| 以前選取後直接導向編輯 | [先核對所選全文](preview.png)。返回保留勾選。單一片刻可再看 AI 分享內容，須明確同意。選到理解或多個片刻時，只能本機閱讀及編輯。沒有跨經驗傳輸。 |
| 原生出處只存片刻，重讀後遺失一起選的理解 | [詳情依保存版本分組](origins.png)。本次開啟期間，保存成功後以理解版本 ID 記住所選版本，從原生版本讀取當時文字。後續改寫不重綁，刪除後僅顯示移除提示。重整、關閉、舊資料或未能確認保存歸屬時不臆造關係。沒有新增持久化或匯出欄位。 |
| 選更新後送出又強制調整出處 | [先帶入原文](editor.png)，新增與各更新草稿分開，保留原出處版本，另列新片刻數。出處調整可選，取消不動正文。一般更新只提交一次，真正的出處漂移仍須確認，原生拒絕與未知結果查回仍有效。 |

只選理解時可選其中一份修改，新建理解仍需片刻出處。受 13A、11B 與現行 15003 資料契約限制，跨經驗 AI、跨次保存理解間的出處尚未完成。未接觸裝置、私人資料或金鑰，未產生模型費用。未驗實機鍵盤、Android 選日器、Keystore、系統選檔、模型品質。未執行新版 Windows canonical 或交付 APK。無本人通過紀錄。

## 實際結果

[逐項退出碼](exits.txt)。下表修正版最終各項 exit 0。

| 項目 | 結果 |
|---|---|
| 先重現再修正 | [前版](baseline.txt) 8 個失敗，2 個通過，exit 1。[修正後](more2.txt) 18 項通過，含只選理解、引用版本、刪除、重整、拒絕後回到正確片刻。 |
| 型別、單元、Full Vite | tsc 通過，[Vitest 68 檔 634 通過](vitest.txt)。提交後重新建置 17 檔逐一相同。 |
| Chromium 與原生合成 SQLite | [啟動與拒絕匯出](solo2.txt)、[19 頁操作](verify2.txt)，含 32 區段匯出、5 次提交回覆遺失、重複放棄、出處更正與移除、三語、查找、窄螢幕與長文字。Linux 測試執行檔沿用上輪，已核對 src-tauri 無差異。 |
| HTML 直接比對 | [寫片刻的空白及已填狀態](direct2.txt)，320、360、390、412、430 px，10 對圖片逐位元組相同。未重跑上輪全原型矩陣，新互動依本輪回報驗證。 |
| Android | aarch64-linux-android dev 程式庫，122 則編譯警告。[17 個內嵌檔案](embed2.txt)核對通過。程式庫 SHA-256 為 `a90798c1d79e412abe7fa2c70c0e006976c5b5040cde556a6b536c4b82fc705d`。 |

過程中的失敗均保留退出碼。初版測試使用字串判斷換頁，受 CSP 阻擋，改等實際元素。只選理解的測試起初漏取消時間回看的預勾片刻，補操作後驗證。啟動測試一次與其他作業並行時首頁 5 秒內未就緒，單獨用同一份建置及原逾時限制通過。最終測試回放舊版仍有八處失敗，並因舊版沒有理解出處而在展開該列時逾時。未將失敗計入通過。

## 重現

使用[既有 Full 建置條件](../v15-parity/README.md)，BIN 為隔離 Linux 測試執行檔，本次 SHA-256 為 `cdc278765361a849eaacb88a909283788cf5096187d412a960f6a8f94388a415`。OUT 為新的空目錄。

```sh
pnpm exec tsc --noEmit
pnpm test --maxWorkers=1
pnpm exec vite build --mode android-v15-full --outDir "$OUT/web"
python tests/android-full/review_station.py "$BIN" "$OUT/web" --feedback "$OUT/feedback"
python tests/android-full/review_station.py "$BIN" "$OUT/web" --verify "$OUT/native"
python tests/android-full/review_station.py "$BIN" "$OUT/web" --direct "$OUT/direct"
python tests/android-full/review_station.py "$BIN" "$OUT/web"
```

本人要求開啟時才在最後一行加上 `--interactive`。本工作區可沿用 `/workspace/full/parity/core-4c6d22c` 及 `/workspace/full/repair/web2`，先核對上述執行檔及 17 個檔案摘要。
