# Android A Closeout & Engineering Harness Pilot

**可獨立審閱。正式 mission 在 validation／25，Windows canonical 未執行。** 本分支根目錄 .ai 仍是 R3／human_decision_required／56 的歷史基準。請以本目錄 [sequence 25 狀態](workflow/25/WORKFLOW_STATE.json) 讀取正式快照。僅原 Cloud checkout 負責 workflow 寫入。

- [Founder 核定原文](FOUNDER.txt) 第 5 節包含接受範圍、正常版人工觀察及轉交的 Reviewer 最終原文。[正式工程報告](ENGINEERING_REPORT.md) 與 [登記後原件](workflow/25/ENGINEERING_REPORT.md) 位元組相同。
- [受審基準](https://github.com/mattlin715/life-os/commit/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb) 已含 [Android 工程計畫](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-stage-20261202/official-final/ENGINEERING_PLAN.md)、[原始案例](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-20261216/CASE_MAP.md)、[Zenfone 10 最終補證](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-zenfone10-20261218/INDEX.md) 與 [正常版人工確認](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-normal-ui-confirmation/INDEX.md)。原始失敗與限制見工程報告。本輪沒有操作手機、重建 APK 或重跑已結案基線。
- [正常 APK 核對](binding.json) 依 [原鏡像輸入](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-deletion-20261218/normal/APK_BUILD_SOURCE_HASHES.json) 比對 244 份。238 份正式檔案直接相符、5 份生成資產、1 份封裝設定覆寫。保留 Git 0.3.11／vc12 與建包 0.3.15／vc16 的區別。

## 如何核對來源

1. [前檢](preflight.json) 與 [原始 1,185 份清單](before.json) 對應正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f，工作樹另有未提交來源。私有獨立備份已比對，未發布原始私有鏡像。[分類](inventory.json) 中額外 9,897 份歷史證據保持在受審 commit。
2. [74 份同步逐檔表](sync74.json) 含 14 份替換、19 份新增及 41 份平台資產。[同步後 digest](after-sync.json) 與 [工程修正後凍結點](freeze.json) 分列。後者在正式操作前取得。[工程檔案快照](sources.json) 包含當時的 23 控制面。
3. [正式工程差異](changes.json) 共 81 路徑。相對受審候選只有 [九份工程檔及 hashes](publication.json) 和本證據目錄。[工程 patch](engineering.patch) 範圍為這九份，兩份與同步路徑重疊。無產品邏輯、lockfile、CI、verify.ps1 或治理工具差異。
4. [保全核對](PRESERVATION.json) 與 [正式 25 逐檔清單](formal25.json) 覆蓋 Git tracked 及未忽略 untracked 檔案。原有 1,162 份逐 byte 未變，原 20 份工程檔及報告、state、events 有變更，新增 61 份工程檔，無刪除。R3 的 17 份封存、receipts 及處置材料、原 index 和兩段舊事件前綴保持一致。單 writer 觀察限當時本機可見程序，沒有跨機租約。

## 失敗、修正與命中

[命令、時間、實際 exits](commands.json) 依啟動時間列出各次記錄。[測試計數](test-runs.json) 涵蓋正式登記前的驗證。[原始輸出](logs) 按 tag 保存 command.json、stdout.log 和 stderr.log，空檔表示該串流無輸出。以下最終七組使用 Debian 13 x86_64 上的 Node 24.18.0，命令為 `node --test scripts/<名稱>.node-test.mjs`。需要 PowerShell 的局部測試經本次環境 PATH 指向 Linux PowerShell Core 7.4.13。

| 名稱及原始結果 | 通過／命中 | exit |
|---|---:|---:|
| [founder-dogfood-package](logs/accepted-founder-dogfood-package/stdout.log) | 31/31 | 0 |
| [founder-schema-v5-candidate-package](logs/accepted-founder-schema-v5-candidate-package/stdout.log) | 1/1 | 0 |
| [ordinary-schema-v5-review-package](logs/accepted-ordinary-schema-v5-review-package/stdout.log) | 3/3 | 0 |
| [android-m1-contract](logs/accepted-android-m1-contract/stdout.log) | 9/9 | 0 |
| [android-m2a-contract](logs/accepted-android-m2a-contract/stdout.log) | 11/11 | 0 |
| [android-m2b-contract](logs/accepted-android-m2b-contract/stdout.log) | 11/11 | 0 |
| [android-m2c-contract](logs/accepted-android-m2c-contract/stdout.log) | 21/21 | 0 |

合計 87/87，無略過。另有八份 node --check、git diff --check、原 [Markdown 檢查區塊](links.ps1) 及工程登記前 validate，皆 exit 0。未執行原完整 Windows verifier。

- 原 Founder 套件 `node scripts/founder-dogfood-package.mjs verify-source --root .` 在 [同步前](logs/before-source/stderr.log)、[同步後](logs/after-sync-source/stderr.log)、[最終](logs/strict-final/stderr.log) 分別拒絕 39、99、100 路徑，均 exit 1。最終多出清單本身，嚴格打包仍拒絕混合工作樹。倉庫測試原為 [0/1](logs/before-test/stdout.log) 與 [25/26](logs/after-sync-test/stdout.log)，exit 1。
- 倉庫檢查共用套件身分、設定、NSIS、資料庫與建置保護。擴充只適用於逐檔固定的未追蹤輸入。82 份按基準至受審 SHA 的新增工程路徑與受審內容判定，兩份文件使用本次更新後的精確值。17 份按先前保全、封存清單與 receipt 身分核對。程式固定清單本身 SHA-256，要求單連結正常檔、精確路徑及內容。追蹤差異含 staged、刪除及更名兩端。相鄰路徑、內容或清單漂移、硬連結與身分破壞均有拒絕回歸。未來若這些未追蹤來源再改變，須審閱新值。不得從工作樹自動擴充。
- [新增刪除案例](logs/final-founder-dogfood-package/stdout.log) 曾 30/31，exit 1。拒絕順序先報清單變更。改為 [先拒絕追蹤差異](guard-order.diff) 再讀清單，保留原拒絕要求。
- [Markdown](logs/after-sync-links/stderr.log) 原 exit 1，改用固定歷史連結，[回歸](logs/links-final/stdout.log) exit 0。原 [M1](logs/android-m1-contract/stdout.log) 8/9、[M2-A](logs/android-m2a-contract/stdout.log) 9/10、[M2-C](logs/android-m2c-contract/stdout.log) 18/20，均 exit 1。前兩者舊 cfg 定位落空，現核對唯一非 A 入口、歷史完整分派及獨立 A 入口。後者只還原兩處精確 pub(super) 可見性差異以核對舊 hash。均有額外命令或可見性擴張負例。需保留正式基準 Git 物件。

## 真實流程

[23](workflow/23/capture.json) → [官方 report 登記](logs/operation24/command.json) → [24](workflow/24/capture.json) → [官方 transition](logs/operation25/command.json) → [25](workflow/25/capture.json)。兩次各一次、exit 0，分別追加一筆事件。各快照目錄含原始 state、events、工程報告。[最後 status](logs/status25/stdout.log) 與 [validate](logs/validate25/stdout.log) 均 exit 0。review cycle 0/3，report 為 completed_with_follow_up。repository_verify 與 manual_ui 均 not_run，Theory Alignment Review 及 Sprint Report 仍 pending。未宣告 completed 或 archive。

[Windows 條件、私有移交與官方結果登記](windows/README.md) 列出唯一剩餘執行環境依賴。Pixel 7、斷電耐久性及 A 離線問答 adapter 欠項另外保留，B 真實 AI 與 production 不在範圍。

## 試點回顧

授權後額外 Founder 介入 0 次。工程自行處理路徑誤擋、舊分派定位、雜湊差異、測試拒絕順序、歷史引用與來源移交。保護原件最有效的是精確來源、逐檔比對、舊事件前綴與預期 sequence。舊打包器把跨任務路徑混入安全判斷，文字匹配也把合法抽取誤判成行為改變。下一步優先分離打包輸入與倉庫差異檢查，保留明確負例和固定來源審閱。未修改正式治理政策。

[本目錄逐檔 SHA-256](SHA256SUMS) 不含清單自身。Git commit 綁定整份清單。


## 發布工作樹的空白檢查

[原始輸出與 exits](publication-check.json) 對應加入這則註記前的獨立發布 checkout。工程檔 staged 檢查 exit 0。包含證據的全量 staged 檢查 exit 2，29 處只涉及兩個 diff 的空白上下文、原驗證片段和四份失敗 stdout。保留這些內容原始 bytes。此項與正式工作樹 git diff --check exit 0、Windows canonical not_run 分列。
