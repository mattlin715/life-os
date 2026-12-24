# 第五輪查核 · 任一標籤與匯出閱讀

產品 8a8a18509e3d50bec614abee5b4381b58000a6a4。前一輪產品 48ed1a701db269dbcdcdcf256102ffc6c784160c。[操作步驟](MANUAL.md) · [換機評估](TRANSFER.md) · [第四輪回報原件](V15-FULL-13A-R4.json)。原件以保留換行的 JSON 字串陣列保存，依序串接 lines，UTF-8 編碼後可核對 sha256。

## 重現與修正

使用第三筆「無標籤的片刻 AA AAA」排除靠正文命中的情形。第一筆有主題 AA、情緒、關係及一組價值衝突，第二筆只有主題 AAA。[前版](baseline.txt)在兩個入口都能以任一單項找出第一筆。沒有重現同一個片刻只有主題及情緒失敗的情形，不能據此推定本人當時的具體原因。

| 案例 | 前版 | 本版 |
|---|---|---|
| 回看與一起回看分別單選四類，日期包含該筆 | 8 次各命中 1 筆 | 8 次各命中 1 筆 |
| AA 或 AAA 分別單選 | 每次只列精確相符的一筆 | 同左 |
| 同選 AA 和 AAA | 兩入口皆 0 | 兩入口皆 2 |
| 同選第一筆情緒和第二筆主題 | 兩入口皆 0 | 兩入口皆 2 |
| 第一筆四類一起勾 | 1 筆 | 去重後 1 筆 |
| 單選四類，日期排除第一筆 | 0，缺少具體說明 | 保留日期限制，顯示原因，可主動展開日期 |

原生 match_terms 對整個陣列取交集。依第四輪本人指定的多選結果，手機查找逐一查詢精確標籤，再按片刻版本取聯集。保留原生交集查詢，價值配對始終視為一個標籤，正反順序均可。只有全部查詢成功才顯示新結果。取消或中斷保留原結果。查詢次數隨勾選數量增加，未量測大量標籤實機延遲。

日期、關鍵字、略過狀態仍然生效。畫面依略過、日期、關鍵字順序計算未列出的原因，避免重複計數。按提示放寬範圍不會改變已勾選片刻。略過項仍須本人另外決定是否顯示。未新增自動標籤、背景索引、網路傳輸、持久化或資料契約。

## 匯出與查核身分

⑤ 本人明示「確認匯出全部記錄 OK」，同時指出檔案缺乏可讀性。保留該操作結果，不推論已驗所有區段、刪除、實機寫入或還原。產品版本頁以文字說明 JSON 用途、內容筆數及無法還原的限制。查核站只在明確確認且核對完整匯出後，從該文件節錄現行片刻與理解，用純文字呈現。「查看完整 JSON」仍可展開全部資料。這是查核站的記憶體預覽，不會寫入文件，正式匯出格式未變。

① 維持本人第三輪通過，② 待新版體驗，③④ 維持工程代驗。架構 12 第 37 行的本人查核條件未自行豁免。未進 11B 或 Phase 4，保留 14B。

## 驗證

red 為第四輪建置的負向重現。choice1 初驗通過後增加匯出預覽測試。choice1b 發現標題與原文相同時顯示兩次，已修正節錄。choice1c 發現更正正文時原來的顯示名稱仍會保留，與原文相同的名稱也能命中測試。choice1d 先確認仍保留原名稱，再明確更正名稱與正文，核對舊文字只在歷史 JSON 中。choice1d 關閉預覽後，測試同時命中已關閉和仍開啟的對話框。查核站改在關閉並移除視窗後才回報取消寫入，等待只剩一個視窗再驗。choice1e 共 21 項通過。另有四次超出日期的零筆結果已驗證。1、1b、1c、1d、1e 使用同一前端建置，差異在查核站和測試步驟。見[標籤畫面](picker.png)與[合成預覽](preview.png)。

[本輪操作](choice.txt) · [標籤、出處與清除](tags.txt) · [原生走讀](verify.txt) · [前輪回歸](feedback.txt) · [匯出](smoke.txt) · [HTML 對照](direct.txt) · [建置](builds.txt) · [嵌入資產](embed.txt) · [退出碼](exits.txt)。

沿用[第四輪](../v15-tags/README.md)的 Linux 原生測試程式，原生來源不變。重跑 core_local_filter 兩項，另驗證 19 頁操作、32 個匯出區段、五種回覆遺失、前輪 18 項。寫片刻兩狀態、五種寬度共十對直接比對相同。TypeScript、Vitest 68 檔 634 項、Full 前端、ARM64 dev 及 17 個嵌入檔案核對通過。ARM64 編譯仍有 122 則警告。未執行 Windows canonical、裝置測試、APK 建置、真實模型或私人資料操作。

依第四輪說明設定 BIN、WEB 和 OUT。使用本輪測試程式依序重現。

```sh
"$BIN" core_local_filter --test-threads=1
for suite in choice tags verify feedback direct
do
  python tests/android-full/review_station.py "$BIN" "$WEB" --"$suite" "$OUT/$suite"
done
python tests/android-full/review_station.py "$BIN" "$WEB"
```

本工作區查核站位於 /workspace/full/tag-choice。先在該處以 [STATION.sha256](STATION.sha256) 驗證 core 和 web1。僅在本人要求開啟後，在產品目錄使用可見的共享桌面執行下列指令。

```sh
python tests/android-full/review_station.py /workspace/full/tag-choice/core /workspace/full/tag-choice/web1 --interactive
```
