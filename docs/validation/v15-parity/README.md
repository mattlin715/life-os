# v15 原件還原與 13A 工程查核

產品來源 4c6d22c5f1c7d9d5de9beda21158c9776b74f61b。上一輪 13A 查核收到介面差距回報，原話與限縮範圍見 [舊決策](V15-FULL-13A.md)。目前仍需 [本人五項查核](MANUAL.md)。這一批沒有提供 APK、接觸手機、使用私人資料、呼叫真實模型或建立新費用。

## 差距從哪裡來

原本 Full 與 Core 由同一個 AndroidAApp 進入。這使資料庫、版本、查回與同意介面沿用 Core 的資訊層級，桌面共用樣式也改變了字級、間距和控制項。先前的原型走讀沒有逐步比對這個入口，因而遺漏整體體驗差距。

現在只有 Full 改走獨立的手機入口。手機外框與三個原始 CSS 區塊依原順序比對，色票、畫面、按鈕與行為從原件移植。原件為 [design-review-02](../../handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html)，SHA-256 為 91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96。產品不載入原始 HTML、不含五組故事、固定日期、快速填入或預寫 AI 答案。Huninn、LXGW WenKai TC 與 Noto Sans TC 改用本機 Fontsource 5.3.2 的繁中及拉丁字集，字重依原件。來源、授權及摘要見 [字族清單](../../../src/android-v15-full/v15/fonts/sources.json)。缺字仍可能由裝置字型補足。

## 從哪裡看

- [逐頁圖片](PAGES.md) 對照原件、同資料畫面元件與 19 個實際建置走讀頁面。
- [使用情境](CASES.md) 涵蓋 21 頁、共用返回與導航、五故事、V01–V15、W1–W11。[操作索引](ACTIONS.md) 逐項列出 71 個具名操作的命中位置。
- [條件表](BRANCHES.md) 及 [原始判準和分歧](branches.json) 由 TypeScript 語法樹靜態列出 930 筆判斷、分派、可選存取、短路、集合及排序等位置。不能把這個數字當成實際執行 930 個測試或所有輸入的排列組合。
- [主走讀](STEPS.md) 與 [補充走讀](ACTIONS.md) 均附完整量測。[主檔](controls.json.gz) 和 [補檔](extra-controls.json.gz) 解壓後依 fields 和 steps 對照，欄位包括文字、輸入值、勾選、停用、展開、座標、大小、色彩、字型、字重、行高、間距和對齊。座標以手機左上為基準。輸入框比較當下的值，隱藏的路線圖不比上頁殘留的不可見子節點。
- [直接操作](direct/compare.txt) 只在兩個實際入口依序點按和填入相同文字。兩欄為原件及完整建置 PNG 摘要。[原件](direct/filled-390-html.png) 與 [實作](direct/filled-390-build.png) 可直接看。
- [原生紀錄](native/steps.txt)、[ARM64 嵌入摘要](arm64-assets.txt) 和 [驗證摘要](checks.json) 分別記錄資料、建置與測試結果。

## 比對方法與限制

1. Chromium 156.0.8078.79，兩邊使用相同本機字體、台北時區、CSS 像素。原件逐步操作，再將當時資料、展開狀態、示範文案及時鐘給產品共用的 phone.mjs。主走讀 209 / 209 狀態、16,148 個元素。補充 99 / 99 狀態，兩組共 308 個步驟、24,870 個元素，含重複檢查點。71 個具名分派中走到 68 個，其餘 3 個在原件沒有可點入口。21 頁在 390 px 以外各測 320、360、412、430 px，共 84 次。色調與字體 6 × 3。27 組整頁 PNG 位元組相同。截圖在同一短視窗重繪、取消焦點及動畫，手機外的故事和測試工具不入鏡。這組驗畫面元件，不驗事件持久化、同意或實機繪製。
2. 另用實際 Full 建置與原件各自從首頁開始。全程無狀態注入或文案替換，五個寬度各比空白與填寫後的記錄頁，10 / 10 PNG 位元組相同。人工查核仍有合成環境提示。不同作業系統、WebView、Android 鍵盤、系統返回、硬體縮放和字型後備未驗。
3. Vite Full 經隔離橋接使用 Linux 原生測試資料庫，外部請求封鎖。離線問題限測試用，保存需同意，AI 服務與金鑰無法在查核視窗使用。19 頁走讀含暫停、放棄、復原、已提交失聯五種意圖、來源更正與移除再修訂、查找正反例、問答更正與清除、拒絕與跳過及不處置、三語標示、32 區段匯出、320 px／24 px 字體／縮短視窗及兩千字。不能代替本人判斷語意與易用性。
4. 多來源回看目前只在本機閱讀並可自寫，沒有進入多來源 AI 觀察。AI 的觀察與 AI 的回應只有同資料元件比對，沒有實機或真實 Gemini 結果。跨理解持久關聯、完整反駁及跨時比較仍未證實。原生額外檢查包括本人同意、結果查回、放棄確認、精確出處與刪除後果。首頁使用裝置日期。逐頁差異見表。不能據此宣稱整個產品與 HTML 完全相同。
5. 未改 schema、正式交易、金鑰、裝置、簽章、治理工具、ADR 或正式發布路徑。Windows 舊結果只屬原來來源。本批尚未進正式 validation，13A 仍待本人，11B 與 14B 原門檻保持。

## 重跑

在固定產品來源以鎖定依賴執行下列命令。OUT 為外部空目錄，BIN 是依 tests/android-full/host.sh 在有本機鎖定依賴的 Linux 主機建立的 Full 測試執行檔。Android 另依 [上一批建置條件](../v15-full-02/README.md) 用最新 dist-full 重編 ARM64，對該程式庫執行 assets.mjs。這批只檢查程式庫，沒有為 Founder 建立中途 APK。

```sh
pnpm exec tsc --noEmit
pnpm test --maxWorkers=1
pnpm exec vite build --mode android-v15-understanding-a --outDir "$OUT/a"
pnpm exec vite build --mode android-v15-full --outDir "$OUT/web"
node tests/android-full/branch_inventory.mjs "$OUT/index"
python tests/android-full/phone_parity.py "$OUT/parity"
python tests/android-full/phone_parity.py "$OUT/extra" --extra
python tests/android-full/review_station.py "$BIN" "$OUT/web"
python tests/android-full/review_station.py "$BIN" "$OUT/web" --verify "$OUT/native"
python tests/android-full/review_station.py "$BIN" "$OUT/web" --direct "$OUT/direct"
node tests/android-full/assets.mjs "$CACHE" "$LIB" "$OUT/web"
```

## 過程中發現並修正

起初有選取說明插值錯誤。第一輪量測混入隱藏殘留及 textarea 舊文字。截圖因卷軸與測試橫幅造成局部圓角差異，將兩邊外框放在相同文件位置後仍用整張零容差比對。初次 Linux 測試缺離線 AiSave 分派，補了僅測試組態的命令。初次載入在建置競爭時超時，獨立重跑。走讀曾漏掉返回首頁、已展開的問答、種子確認紀錄、清除前先輸入搜尋的步驟。原生查找另發現畫面拿片刻 ID 比對版本 ID，已改成精確版本。過程失敗不計入通過數。ARM64 有 122 則編譯警告。官方驗證曾在已暫存字型的二進位差異超過 Node 輸出緩衝時終止，提交前在原工作樹以及提交後均以原工具重驗，未調整 gate。
