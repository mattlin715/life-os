# 標籤、片刻操作與委託查核

產品 48ed1a701db269dbcdcdcf256102ffc6c784160c。前一輪產品 04ba736006e8794ab9c6f5fa686aca72d56ab21d。保留[第三輪原話與授權](V15-FULL-13A-R3.md)及[本輪查核步驟](MANUAL.md)。

## 對照原件

原件 [v15 HTML](../../handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html) 的 SHA-256 為 91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96。

- 第 400、516 行的管理區只放回看略過及刪除。修改在片刻正文旁。單一片刻從同一個 single-start 開始，首次顯示「陪我想一想」，有思考紀錄時顯示「重新想想這個片刻」。兩者都只拿這個片刻重新開始。先前又把整套問答工具掛進管理，重複提供提問和起草。「看看另一個角度」也誤開同一面板。
- 第 406、516 行把手寫和 AI 起草分開。直接寫不必分享，AI 協助起草留在編輯器。本次移除管理區多出的創作入口。[已留的問答](entry.png)位於思考紀錄，只供閱讀、更正與移除。開啟查看不會清空進行中的問答。
- 原始查找用文字與日期。13A 另有結構化檢索門檻，依本輪回報改為[點選標籤](picker.png)。在片刻可直接保存輸入的標籤，也可選用現有項目。列表和一起回看均可多選，不用重打。多選取交集，價值配對順序無關。日期與略過規則仍適用，不改已勾的片刻。
- Full 新增 list_tags 唯讀查詢，列出目前有效片刻版本上的標籤，不讀全庫匯出，不推論標籤。沿用 filter_terms、match_terms、set_filter_terms、原版次和 generation 檢查。每類每個片刻最多八項，每詞 1–40 字。無新增資料表、遷移、服務傳輸或自動標記。
- [設定](settings.png)直接開啟版本與匯出，不經金鑰管理。日期格式實際套用於片刻與理解。出處說明語言只切換版本與決定說明。主介面維持繁中，使用者原文不翻譯。

## 查核身分

| 項目 | 結果與依據 |
|---|---|
| ① 版本與拒絕 | 本人明確回報第三輪通過。第四輪工程另驗拒絕、跳過、結束三種決定邊界。 |
| ② 標籤 | 舊介面本人回報問題。新介面工程驗證兩筆片刻的交集得到 2、1、0 筆，含反向配對去重、重開、取消、日期、保留勾選、更正後失效。待本人回報體驗。 |
| ③ 出處與依賴 | 依委託由工程核對[繁中](question-zh-TW.png)、[英文](question-en.png)、[日文](question-ja.png)。核對 AI 問題、兩版本人回答、作者、審閱時間、片刻、使用該版的紀錄、失效影響、提供者、模型、提示版本、封包版本與摘要、使用限制。畫面中的模型名稱來自合成紀錄。 |
| ④ 更正與清除 | 工程代驗取消及確認。更正保留兩版，清除舊版只移除其原文，現行回答和原問題仍在。[整組移除](remove.png)後核對問題與兩版回答的原文均已移除，母片刻仍可閱讀。 |
| ⑤ 完整匯出 | 工程核對 32 區段及本機合成文件預覽。本人尚未回報。 |

架構 12 第 37 行仍要求自動驗證和 Founder 手動查核。③④保留工程代驗身分，未認定為本人手動驗收。未修改 13A、11B、14B 或啟動跨經驗 AI。查核不含真實模型、私人資料、實機、Windows canonical、簽章或 APK。

## 驗證與重現

工作區恢復後從產品提交重新建置 Full 前端，與查核用 web6 逐檔相同。使用保存的合成原生查核程式再跑啟動和匯出檢查通過。原先暫存的 Android 編譯目錄已隨環境重啟清空，保留建置與嵌入檔案核對結果。

[各次退出碼](exits.txt)中，red 是第三輪產品搭配新測試的入口檢查，命中[四個落差](baseline.txt)。4、5 是中間建置，6 是最終建置。字母後綴使用同一份網站檔案。組建前後的 TypeScript 與 Vitest 檢查使用相同的 TS、TSX，最後一輪只調整手機版 mjs 中與標籤篩選相關的空清單及選取提示。

- 早期測試讀錯問答時間欄位，已核對並改讀 reviewed_at。接著修正設定頁無底部導覽的腳本路徑、價值配對的兩種合法順序，以及一起回看原有的近期預選。最後明確選取兩筆，核對只顯示其中一筆仍保留兩筆。舊版與中途失敗均保留，未調長等待時限。
- tags6 及 tags6b 在同時執行多項工作時，首頁出現「寫下片刻」前超過 5 秒。待其他工作結束，以同一個建置和原時限單獨重跑。這只證明本次重跑的結果，未證明實機啟動速度。
- [編譯與測試](builds.txt)涵蓋 Linux 限定的 Rust 測試介面、Full 前端及 ARM64 dev。沿用 tests/android-full/host.sh 的 Linux 測試工作目錄與鎖定相依，核對過與來源的差別只有該腳本的三項測試適配。19 項 Rust 篩選測試包含在全套 292 項中，另有 6 個輔助入口依原設定略過。前端 68 檔 634 項。ARM64 有 122 則警告，[17 個嵌入資產](embed.txt)均逐檔核對。
- [本輪標籤、版本、清除](tags.txt)、[單一片刻 37 項](thoughts.txt)、[前輪 18 項](feedback.txt)、[原生走讀 19 頁](verify.txt)、[啟動與匯出](smoke.txt)與[原件直接比對](direct.txt)。寫片刻空白及填寫狀態，在五種寬度共十對圖片內容相同。沒有推論所有頁面都和 HTML 相同。

從產品來源依[合成條件](../v15-parity/README.md)準備 HOST、TAURI、BIN、WEB 及 OUT。可依序執行以下指令。

```sh
bash tests/android-full/host.sh "$HOST" "$TAURI"
pnpm exec tsc --noEmit
pnpm test --maxWorkers=1
pnpm exec vite build --mode android-v15-full --outDir "$WEB"
for suite in tags thoughts feedback verify direct
do
  python tests/android-full/review_station.py "$BIN" "$WEB" --"$suite" "$OUT/$suite"
done
python tests/android-full/review_station.py "$BIN" "$WEB"
```

本工作區的查核站在 /workspace/full/tags。先在該處依[檔案清單](STATION.sha256)核對 core 及 web6。回到產品工作目錄，僅在本人要求開啟查核時執行以下指令。

```sh
python tests/android-full/review_station.py /workspace/full/tags/core /workspace/full/tags/web6 --interactive
```
