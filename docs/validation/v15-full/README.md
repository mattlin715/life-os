# Life OS v15 Android Full Experience · V15-FULL-01

**本次為工程與決策證據，未交付產品。** 目標保持單一完整候選。適用合成資料、獨立身分及本人控制的 Gemini BYOK。禁止真實私人資料、付費開通、腳本擷取舊金鑰、舊 App 操作、移轉及公開發布。

- [逐頁比較、V01–V15、W1–W11](TRACE.md) 與 [控制項清冊](CONTROLS.md)
- [提議中的 ADR-0014](../../adr/ADR-0014-proposed-v15-isolated-review.md) 與 [本機精確增量](design/local.sql)
- [真實 S1–S3、改寫、逆向及新案例的驗證單](STORIES.md)
- [工程測試來源](../../../tests/android-full/) 及 [正式決策欄位](../../../.ai/workflow/DECISION_REQUIRED.md)

## 現在需要的一個決定

**推薦 A**。請核定所連 ADR-0014 的本機及單片刻限定契約，准在全新合成身分實作 15002、R1、匯出、單片刻 AI 與已審參考保存。15002 組合 SQL SHA-256 為 739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845。原 A 及舊 Pilot 權限不變。R1 的成本是通過外部准入後，SQLite 可能在完整內部驗證前回寫原 DB 或處置配對日誌。若不接受該風險，B 採 R0 封鎖可能熱日誌，其他同 A。C 保留現況。

同一答覆可確認未來 3B 僅增列本人明選、有效、已存且純本人自寫的理解作觀點，以及 6A 可見逐項可排除的明確批選方向。任何理解都不能增加事件數。**不接受或啟動 Phase 4。** 13A 必須先通過，後續 11B 的精確 schema 依法定順序另核。新條款不得套用 ADR-0013、舊 R3 或解除 M2-D／036。

可回覆「核定 V15-FULL-01 A，同意上述 3B 與 6A 限定方向。保留 13A、11B 與 14B 門檻」。此答覆只處理所列決策，無產品驗收、帳戶、付費或個人資料授權。金鑰只由本人在正式 App 的原生設定入口輸入。此入口目前未上線，請勿在聊天或 Git 提供金鑰。

## 來源及保全

本次工程來源 `06a508ba9f95105fd39d7ae93a908a6a2b706bc9`，只供獨立工程查驗。[結果與雜湊](checks.json) · [證據檔案清單](SHA256SUMS)。

- 原型 a9433c4e3a979110e5d159d60e2bfea6a536a1f2。重新核對 handoff 原件、兩包封存與原型 SHA。走讀只用外部資源封鎖的沙箱 Chromium，未修改或包裝 HTML。
- 舊工程 6fc57e41281085cf963bebb74cb249d7012aee12、舊 Windows bd58c627524b31d335f64c6166c695018a1f98a3、交接 09811c8252ca55bfa82fbdcd01fd80756aadd7ec。正式來源是該交接 formal/15，1271 檔及 15 個事件核對。舊驗證只適用舊來源。前 Mission 8d67079439fcb5ba8fb7e4739142b8a38395ec13 保留。
- 同一正式工作樹在 codex/v15-android-full-experience 續行 v15-android-core-experience。沿正式命令自 validation 15 → revision_required 16 → 重錄任務 17 → product_review 18 → 新條件審閱 19 → engineering_planning 20 → 新計畫 21 → implementation 22。review_cycle 2。新審閱只涵蓋獨立項目。最終狀態以固定控制提交的 WORKFLOW_STATE 和 EVENTS 為準。無重新登錄舊 PASS。
- 未改 accepted SQL、治理工具、保護分支或舊簽章，未開啟任何既有裝置資料。已核對 R3 17 份保護檔與既有封存內容。未造 APK，無版本、簽章、下載或更新宣稱。獨立 package 理論上與 vc16 共存，尚未以手機實測。

## 工程實測

| 檢查 | 命中與 exit | 界線 |
|---|---|---|
| 原型兩條走讀 | 184 幀、118 事件與 10 個補充畫面，21/21 頁，均 0 | 第一條 19 頁，加 edit-moment 與 review-reading。71 個 switch 標籤列冊，未宣稱每個皆按過 |
| tsc、Vitest | 0、67 檔 630/630，exit 0 | 含 7 項選取與日期及 3 項協助編輯。未執行真實生成 |
| A web、Full web | 兩次建置均 0 | Vite 工程入口使用合成 bridge。Full 尚無獲准的 Android profile 或註冊命令 |
| [Linux 隔離原生](native.txt) | 280 過、0 敗、5 忽略，exit 0 | Rust 1.96.1，離線鎖定。五個為瀏覽器及子程序 helper。含 4 個離線 B2、3 個可攜性案例，非額外加總 |
| [匯出交叉核對](inspect.txt) | 19 區段及全部紀錄摘要、13 條引用、2 次拒絕，exit 0 | 只用明確觸發的 fresh synthetic stdin fixture，沒有產品匯出 IPC |
| [A CORE](core-a.json) 與 [Full CORE](core-full.json) | 每版 14/14，exit 0 | 未知提交、保留原意、真正未套用、連按放棄、保存中、漂移再確認及歷史引用 |
| [啟動](startup.json)、[返回](back.json)、[延遲](delayed.txt) | 3、4、7 項，均 0 | 前兩者注入唯讀回應。返回使用新 package scaffold 同一 Kotlin 運算式。延遲採原生合成 bridge |
| [新增操作](local/checks.json) | 一條旅程，17 張截圖，無頁面錯誤及外部請求，exit 0 | 測試日期、設定取消、群組、指定目標、撤銷、重開及大字 |
| [Android 身分](android.txt) | Tauri init、Android 36 javac、26 個 JVM 合成檢查，exit 0 | Gradle namespace 與 applicationId 均為 com.lifeos.review.v15.core。顯示 Life OS Core。無金鑰、裝置、簽章或網路權限 |
| Android A 包裝腳本 | 3/3，exit 0 | 只驗原模式 scaffold 相容性 |
| 提案驗證 | 11 張增量表、12 個拒絕、FK 及 integrity，exit 0 | SQLite 3.53.1 的 :memory:，沒有 profile 或 production writer |
| 真實 AI、Windows canonical、新 APK、Keystore、手機及 Founder | 無執行、無 exit | 等適用正式核定與完整來源。無 Android、模型或 Founder PASS |

原生執行檔 SHA-256 為 905332e61e3f33de9f0cbdce426c0962ed5ab86e51ffcaa6e0075210228e56fb。Full CORE、匯出交叉核對、延遲保存與新增操作使用這一份。較早的 A 回歸使用 d1c8546c59c6225511140c18cacf19c6da76360e4d67bb4558d8b06acb56eb18。Linux 缺 WebKitGTK 開發標頭，沿用隔離 crate，截取鎖定 Tauri async_runtime 及 JoinError 介面，只以此核對對應原生程式，未跑完整 Tauri app。

### 曾遇到的失敗

原型重置故事後的畫面位置與第一次預期不同，改以重新載入和所見控制重走。第一次型別檢查因測試多餘欄位被拒，保留負例並改成具名測試物件。並行執行時一次重載等待 5.5 秒逾時，改用與初次原生準備相同的 45 秒等待，重開清空和可用性要求未變。最初把 25 個 source_heads 當成 24 個現存片刻，核對發現 1 筆 deleted。補入已刪版本的清除原因和時間，重新驗證 24 active、1 deleted 及無原文。這些修正均未更改正式 gate。

## 13A 查證表

五項均未取得 Founder 人工驗證。證據只支持下列部分，不能據此開啟跨經驗 AI。

| 前置 | 已驗 | 仍須產品整合、重開及人工查證 |
|---|---|---|
| 全量 artifact／provenance 匯出 | N/full_portability 持同一個 S3 唯讀快照。精確歷史、19 區段、內容清除、摘要、暫存檔寫入核對與改名。另以既有 v5 fixture 核對已審修正、拒絕、歷史連鎖 | 新類型完整實例、使用者明確匯出目的地、失敗中斷及副本風險提示 |
| 修訂與拒絕 | evidence_write 的被拒事件仍在、正文已清，reflection_write 保留提問與本人作者分離 | 各類別時間線、AI 已審紀錄、無歷史的誠實顯示 |
| 已審更正與刪除 | evidence_lifecycle 證明更正回待審、刪除及依賴清理。A 保留本人理解 | 新類別的影響預覽、撤銷、錯誤、冷開與清理流程 |
| 結構化檢索 | F/selection 的日期、情緒、關係、兩個在意詞同時比對，顯示命中原因 | 目前只比對文字，不等同結構化已審欄位或語意衝突。仍需合格欄位與缺漏資料測試 |
| 出處與依賴 | A/Readers 的精確歷史閱讀、依賴、刪除影響、失效標記。N 的歷史封包及依賴圖 | 架構 12 第 265–280 行十問完整本人檢視，包括實際模型、處理目的、撤銷影響及三語一致 |

## 重現

使用鎖定依賴 Node 24.18.0、pnpm 11.10.0，乾淨且互不共用的新輸出目錄。先執行 pnpm exec tsc --noEmit、pnpm run test:run、pnpm run build:android:a:web 與 python tests/android-a/test_packaging.py。原型走讀另用 Playwright Core 1.66.1、Python Playwright 與 /usr/bin/chromium 沙箱。將 walk.mjs 複製至有該版本 playwright-core 的隔離工具目錄執行，無需調整專案 lock。命令參數如下。

~~~bash
z=tests/android-full
html=docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html
node "$TOOLS/walk.mjs" "$html" "$OUT/prototype" < "$z/commands.txt"
python "$z/extra.py" "$html" "$OUT/extra"
python "$z/trace.py"
python "$z/proposal.py"
bash "$z/identity.sh" "$OUT/android"
bash "$z/host.sh" "$OUT/host" "$TAURI_SRC"
python "$z/inspect_export.py" "$NATIVE"
pnpm exec vite build --mode android-v15-full --outDir "$OUT/web"
~~~

TAURI_SRC 為鎖定 tauri-2.11.5 原件，NATIVE 為該 host crate 的 test binary。先於 4217 loopback 提供 A 的 dist，執行 tests/android-a/browser_corrections.py。再將 Full web 分別在 loopback 4217、4221 提供，重跑 corrections 並以相同的 --binary 與新 --evidence-dir。另執行 python tests/android-full/local.py "$NATIVE" "$OUT/local"。startup 與 delayed_save 的 --base-url 用 4221，後者 --native-command 為 JSON 陣列，依序為執行檔、p3_browser_native_fixture、--ignored、--nocapture。back 的 --dist 用 Full web，--activity 用隔離 Core scaffold 的 MainActivity.kt。各自使用新 --evidence-dir。trace.py 只依已保存的幀與 hash 鎖定原件重建控制清冊。
