# A-F1 工程自身原型走讀

日期：2026-11-30（Asia/Taipei）。本紀錄是工程自身實際操作，不是 reviewer 走讀的轉述，也不是產品實作驗收或 Founder acceptance。

## 固定來源與方法

- handoff：a9433c4e3a979110e5d159d60e2bfea6a536a1f2；執行來源：0e8e464c2a6057ec557f315571f3e9e0c80f550f。
- 原型：`docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html`；118651 bytes；SHA-256 `91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96`。操作結束再次核對原件未變。
- 已安裝 Chromium 156.0.8078.79、Python Playwright 1.62.0；task user UID 1000；`chromium_sandbox=True`，沒有 no-sandbox 參數、安裝套件或變更安全設定。
- 使用 Cloud desktop skill 明列的自動化方法，啟動隔離 profile，經 loopback-only HTTP 載入原始 bytes；HTTP header 指定 UTF-8，不修改 HTML。只做實際 click/fill/select；不注入內部 app state、不呼叫原型內部函式。
- viewport 390×844、deviceScaleFactor 1、hasTouch true、isMobile false、headless true。這是手機寬度的 Linux Chromium，不是 Android／實體手機／OS back。
- 外部請求均在 browser context 阻擋；Google Fonts 使用 fallback，不聲稱原字體外觀驗收。未發出真實 AI request。
- `actions.jsonl` 是當次逐步輸出；`evidence/*.png`、`.html`、`.txt` 配對保存截圖、完整當次 DOM 與可見文字。最終 runner exit 0；沒有 pageerror。74 組配對，249 個帶序號紀錄包含 24 筆中斷重建及 6 筆失敗，不是 249 個獨立案例。

## 環境阻擋與替代入口

原 Cloud CUA 的兩次 `getState()` 及一次 `rewriteDocumentation()` 均在取得 UI／操作文件前回報 `the gaas-browser node_repl sandbox cannot be disabled`。這三次原工具 trace 留在工程對話；此處是引用，沒有補造原始 log 檔。沒有再原樣呼叫或停用 sandbox。

本輪官方 runtime `--help` exit 0；`ready` exit 1，回報 `Browser runtime failed: Pool credentials cannot change after browser activation`。未修改 pool credentials、帳號或權限。此線索不證明原 CUA 錯誤的內部根因；provider stack／diagnostic capture 不可取得。官方 MCP readiness 是 catalog，不代表操作 runtime 已初始化；直接工具刻意不列入 code-mode/deferred catalog。

Cloud desktop 指引明列可用現有 headless automation 取得操作證據，故以已安裝 Chromium／Playwright 的隔離入口完成本次走讀；原 CUA 本身未宣稱修復。首次非 TTY 啟動因 stdin EOF 正常退出，只載入首頁；第二次 TTY 才開始操作。之後 Cloud 環境重啟造成舊 PTY 消失；保留原證據，從已保存成功命令重建情境，`interruption_replay=true` 的 24 筆不另計覆蓋、不作持久草稿證據。

## 實際走讀

每個檔名均位於 `evidence/`，同 stem 有 png/html/txt。

| ID | 操作與實際觀察 | 配對證據（代表） |
| --- | --- | --- |
| W1 | 首頁新片刻，名字留白；留下後先出一個問題，填本人回答，再直接寫理解，理解名字留白。保存呈現本人文字與 fallback 顯示標題；小地圖區分片刻／一起看看／理解／生活。只證示例 UI，沒有 native NULL-title 保存證據。 | 001-W01-home；005-W01-saved-moment；007-W01-question；015-W01-own-understanding；018-W01-blank-title-saved |
| W2 | 回答寫到一半按先到這裡，首頁接續後文字仍在；另建未存片刻以 X 放棄，首頁顯示移除及復原提示，已存片刻保留。不外推跨程序草稿。 | 010-W02-paused-home；012-W02-resumed-answer；081-W02-abandon-confirmation |
| W3 | 回看入口選多個片刻，排除新建兩筆，展開分享內容；一起看呈現 11/02、11/09、11/23 支持線索及 11/16 被協助的反例。再回答並留下本人理解，不把 AI 觀察當定論。 | 085-W03-select-multiple；089-W03-sharing-preview；091-W03-support-and-counterexample；099-W03-own-understanding-saved |
| W4 | 故事 b，改完整月範圍後手動補選；不太像／補充已說明但被忽視，預寫回應承認記錄沒寫不等於沒做過；返回片刻仍為原文。不是模型反駁能力測試。 | 153-W04-expanded-month-not-auto-selected；158-W04-b-correction-entry；162-W04-b-revised-example-response；165-W04-original-moment-unchanged |
| W5 | 故事 c，看到不急命名與不同片刻不硬連結的提示；補充未知並用本人文字保存「目前還不知道／沒有新發現」。實際本次預選一個片刻，不冒稱涵蓋所有組合。 | 169-W05-c-insufficient-data；176-W05-unknown-preserved |
| W6 | 展開理解出處，以小箭頭回來源，展開思考紀錄，再返回理解。片刻正文、問題／本人回答與理解分層；未驗 Android 系統返回或精確 scroll pixels。 | 020-W06-provenance；022-W06-source-return；024-W06-thinking-record |
| W7 | 理解新增後續片刻，寫到一半返回，原理解未自改；重新寫入並保存後片刻與理解一起被選取；之後明確選擇更新指定理解，才改正文，呈現以前寫法入口。 | 027-W07-linked-draft；030-W07-back-before-save；034-W07-linked-saved；071-W07-maintain-revise-choice；073-W07-explicit-revision-selected；076-W07-explicit-revision-saved |
| W8 | 一層相關組選與取消、兩份理解選取、手動片刻保留；組選後 4 片刻／2 理解，取消回 2／2。搜尋咖啡不清掉已選，分享預覽只列已選兩片刻／兩理解，不含 AI 舊回應／小提醒。 | 036-W08-direct-group-selected；038-W08-group-cancel-preserves-manual；221-W08-two-understandings；236-W08-main-direct-group-actual；238-W08-cancel-group-actual；231-W08-share-only-selected-text |
| W9 | 故事 e 的 24 片刻／12 理解，搜尋、單端及雙端日期、理解日期依據 updated、顯示更多均實作操作；略過片刻及先放一放理解仍可讀，與選取畫面分開。 | 181-W09-list-filters；183-W09-moment-search；187-W09-moment-one-sided-date；190-W09-moment-two-sided-date；193-W09-moments-show-more；195-W09-skipped-moment-readable；200-W09-understandings-show-more；203-W09-understanding-search；208-W09-understanding-one-sided-updated；211-W09-understanding-two-sided-updated；214-W09-hidden-understanding-readable |
| W10 | 新增本人小提醒及 X 移除；設定中預覽晨光杏橙後取消保留原色，再套用霧灰；回看設定關閉邀請並改 14 天，首頁仍能自己回看。沒有真通知／排程，字體 fallback。 | 118-W10-reminder-saved；120-W10-reminder-removed；124-W10-appearance-options；126-W10-preview-dawn；128-W10-cancel-keeps-sky；133-W10-review-settings；138-W10-settings-applied |
| W11 | 先看刪片刻告知，實際刪除合成片刻後本人理解仍可讀；檢查刪理解預覽，另在 e 執行理解刪除，列表由 12 變 11，原來源仍可讀。保留 AI checkbox 與 AI 起草均僅原型示例。 | 105-W11-source-delete-preview；109-W11-understanding-survives-source-delete；112-W11-understanding-delete-preview；015-W01-own-understanding；244-W11-e-understanding-delete-preview；246-W11-understanding-deleted；249-W11-original-source-survives-understanding-delete |

## 失敗保留及更正

完整錯誤仍在 actions.jsonl，不刪除或冒充產品缺陷修補：94 在問題頁誤找回答後才有的按鈕，95 先留下回答後續作；140／141 仍用關閉邀請前的首頁按鈕，143 改用當前「自己選一段時間回看」；144 嘗試填收折面板內日期而不可見，149 先展開；222／224 用 exact accessible name 忽略了 label 的附加說明，235／237 依實際名稱部分匹配成功。沒有 force click、程式注入或修改原型來通過。額外只讀 HTML 分析曾遇 bs4 未安裝（exit 1），沒有安裝或用該失敗替代走讀。

## 能力分類

| 分類 | 本次判定 |
| --- | --- |
| 已確認原型體驗 | 三入口語意、片刻先問、暫停與放棄、本人理解、來源往返、後續片刻、明確修訂、一層選取、列表查找、設定與小提醒操作。這不是 production 完整能力。 |
| 示例／占位 | 固定故事日期 2026-11-28、預寫 AI、記憶體狀態、AI 起草／保留 checkbox、語言與金鑰設定占位、通知示意。 |
| 已核 A 限制 | user authored understanding、nullable title、exact refs、單一 Tx E、非正文 receipt、刪源系統副本清除與本人文字可留、合成 host／限定 R1；原型未證 native。 |
| 已知差異 | 原型刪源保留回答／AI 的文字與行為，不等於 Exact02 的嚴格 dependent purge；blank title 的 JS fallback 不等於 canonical title 持久化；六色含晨光杏橙，而舊文字曾列五色。均沿用既定決策，不改原件、不重開設計。 |
| 本輪不做／待驗 | 完整 A UI、B/C、模型／金鑰、真實資料、跨理解來源、Android／裝置、Windows canonical、跨平台斷電、原字體與全色調／無障礙驗收。 |

## 程式對應與 A-F1 保護面

來源符號是當前固定 source 的追查，並非從 React 存在就推定 v15 已實作。

| V-ID／意圖 | 既有來源／抽取點 | A-F1 保護與仍欠項 |
| --- | --- | --- |
| V01 三入口 | src/main.tsx；src/android-m2c/AndroidM2CApp.tsx | 守住 v5 callers；完整 v15 首頁仍是 UX 欠項。 |
| V02 問題先行 | src/android-m2c/ReflectionJourney.tsx；pilotModel.ts::createTrial/createFeedback | 不把 AI artifact 當理解；B2 不在範圍。 |
| V03 暫停／放棄 | src/app/reflectionDraft.ts；AndroidM2CApp.tsx | receipt 不是 durable draft；不加背景 replay。 |
| V04 作者／反例 | ReflectionJourney.tsx；src-tauri/src/android_pilot_model.rs | 保留來源／作者／舊更正失效；不做模型品質。 |
| V05 本人理解 | src-tauri/schema/schema_v5.sql（現無 A 理解）；擬 a_f1_host.rs | A 自有 head/revision，author=user，nullable title；不改名 AI artifact 充當理解。 |
| V06 AI 起草 | pilotModel.ts::ModelPort | 不新增 task 或 A 的起草能力。 |
| V07 AI 保留 | pilotModel.ts::createFeedback；android_pilot_model.rs | 不擴張 AI artifacts 持久化。 |
| V08 分享預覽 | src/android-m2c/PilotModelPanels.tsx；src/app/HistoricalConsentPreflight.tsx | 不把選取、預覽、保存當外送同意；B/C 延期。 |
| V09 一層選取 | src/historicalContext/selection.ts | A refs 固定 exact；無跨理解來源或自動遞迴。 |
| V10 出處／版本 | schema_v5.sql::source_revisions/source_heads；src/app/HistoricalProvenanceInspector.tsx | 固定版本連結與 removed；導覽 UI／裝置返回待驗。 |
| V11 後續／修訂 | AndroidM2CApp.tsx；experience_write::apply_command | 同 Tx E Create+link，不自改理解 head/refs。 |
| V12 略過／暫放 | ReflectionJourney.tsx；歷史 selection helper | 不混同刪除；不擴張 A-F1 的狀態 UI。 |
| V13 搜尋／日期 | src/app/experienceTimeline.ts::filterExperienceTimeline | 保護 bounded host 讀取；完整 v15 查找仍不是本輪產品成果。 |
| V14 設定／字體 | AndroidM2CApp.tsx 現有設定；原型六色 | 不做主題、通知、key 或設定持久化。 |
| V15 刪除生命週期 | schema_v5_experience_write.rs::apply_command；schema_v5_android_reflection.rs | 等價抽取所有 core purge，再於單一 Tx E 清 A refs／links／result IDs；本人理解自寫文字依告知保留。 |

## 工程自身理解回述

Life OS 幫人以生活經驗修訂自己的暫時理解。模型提出可追問的觀察，人可以補充、反駁或保留未知；它不以聊天量或分析長度證明價值。故事 a 的反例限制了「總是沒說」的解釋；故事 b 中人已表達，不能把記錄省略變成沒有表達的證據；故事 c 沒有結論也是合法結果。

AI 存檔只是有來源且未必被認同的參考；本人理解必須是本人撰寫／明確保存的獨立內容。刪掉來源後，本人可以修改自己的理解，系統移除來源及其系統副本／指標，不能替本人重寫其自寫文字。A 的 PASS 只回答可靠保存與生命週期，不證明 B 的模型回應品質，也不證明 C 的長期生活價值。

我會拒絕：以 AI 分析替代本人理解；一律把困難歸因於不表達；先提交舊 writer 再補 link；用 host PASS 宣稱 Android／核心價值完成；因原型預勾 checkbox 就擴張 AI 保存。沒有新增 Founder 產品設計決策需求。

## 前置與繼續授權分開核對

Reviewer receipt 固定 cbc5e2c3f0707520fb980e152892e36859e8782f，已在前輪實算核對 SHA-256 feda1adb196035cc3b314418e97d3ed79253230988724c295d071a72f29e089f；本輪不重查。Founder 既有理解確認只確認交接理解，不冒充工程成果接受或實作權限。

實作權限另來自 Founder 對 c0c0b4640121a7f12bc2ac51b3f2c44164c9dbec 工程計畫的明確核定，以及本輪「走讀完成後自行核對前置及既有授權，成立則續作」指示。正式操作已由官方入口完成 approved／implementation sequence 7；本輪沒有再推進或改寫 workflow。R3 處置已獨立完成，舊 archive／receipts 與未決 schema／ADR-0013 Proposed 保留。

自身走讀前置現已取得本次實證，且沒有新增設計問題。後續只按受審計畫先完成 v5 等價抽取及適用 caller 新回歸，再接 A；舊 native 基線不抵算新差異。遇核定停止條件保全停止，不自行接受 ADR、完成 sprint 或宣告 Founder 接受。
