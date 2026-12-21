# 從原型到 Full 的差距

基準為 a9433c4e3a979110e5d159d60e2bfea6a536a1f2 的 [原始 HTML](../../handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html)。SHA-256 為 91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96。重新核對交接索引、六份需求及 Exact 02，設計優先看實際按鈕和結果，安全與資料政策仍受正式門檻約束。

[控制項、71 個 switch 分支與逐次動作](CONTROLS.md) · [184 幀原始紀錄](prototype/pages.jsonl) · [可見文字與輸入](prototype/ops.txt) · [補充走讀](extra/) · [實作瀏覽器檢查](local/checks.json)。每列左側為原型，右側為 Chromium 配合 Rust 隔離資料庫，非手機。A 表示 src/android-v15-a，F 表示 src/android-v15-full，N 表示 src-tauri/src。沒有實作的位置以缺口標明。勾選、瀏覽、測試投影及原型故事均未對外送出。

| 原型狀態 | 實作位置與操作結果 | 實作對照或缺口 |
|---|---|---|
| [home](prototype/home.png) | A/AndroidAApp 選今天、新增、最近、接回、放棄。F/selection 以日曆計算邀請 | [首頁](local/home.png)，測試日期範圍內無近期項目。未完 AI 探索尚無 |
| [library](prototype/W9.png) | A/Directory 與 library，搜尋、日期、清除、10 筆一批，F/Review 轉並讀 | [回看](local/library.png) |
| [settings-hub](prototype/W10apply.png) | F/Settings 進外觀、提醒、本機日期、保存結果 | [設定](local/settings-hub.png)，缺正式服務與金鑰設定 |
| [appearance](prototype/W10preview.png) | F/Settings 選色、字型、預覽或取消。沿用裝置字體 | [預覽](local/appearance.png)，六色三種樣式，系統 fallback 仍可能相同 |
| [settings](prototype/W10pref.png) | F/Settings 每週、雙週、月、關，7、14、30 或 1–365 天。關閉仍可手動回看 | [範圍](local/settings.png)，本機日期語系可調，偏好尚未跨重開 |
| [entry](prototype/W6m.png) | A/Readers 讀當時或目前、來源、關聯、管理與自寫。略過可恢復 | [F1-correct](core-full.json)，未呈現 AI 思考紀錄 |
| [edit-moment](extra/edit.png) | A/Editor 裝入目標版本，更正正文、取消、過期拒絕 | [F1-correct、F3-keep](core-full.json)，獨立名稱待新契約 |
| [compose](prototype/compose.png) | A/Editor 輸入、暫停、放棄確認、復原，支援連結後來片刻 | [長文與縮短視窗](local/compose.png)，無獨立名稱 |
| [recorded](prototype/recorded.png) | A/AndroidAApp 保存回讀並開啟片刻，未知時另行核對 | [F1-create](core-full.json)，未有同位置分享及陪我想一想 |
| [review-select](extra/batch.png) | F/Review 先列明項目、單選、直接群組、撤回、條件搜尋、單獨取消，無靜默遞迴 | [選取](local/review-select-390.png) · [查找](local/filtered.png)，不同理解的新增關聯尚無持久來源，無 AI 封包 |
| [observation](prototype/W3.png) | 原型可深入、反駁、無結論、自己寫 | 無產品模型頁。不可用模板補值 |
| [question](prototype/W1q.png) | 原型可答、打開角度、暫停、回來寫 | 生成、跳過、存問答與閱讀時零呼叫尚未整合 |
| [answer-saved](prototype/W4answer.png) | 顯示原題與回答，選再一起看或直接寫 | N/schema_v5_reflection_write 有分離作者基礎，無 Full 保存入口 |
| [response](prototype/W4reply.png) | [補充後的回答](extra/response.png)。N/full_disclosure 驗原文、作者、前後版本、精確引文與失效 | 只驗離線六段邊界。無產品顯示或模型評估 |
| [meaning](extra/preview.png) | A/Editor 自寫可空名，F/Review 明選新增或更新，F/Assistance 另驗預覽、採用、取消與復原 | [更新目標](local/meaning.png)，AI 起草控制未接模型，保留選項待保存政策 |
| [insights](prototype/W9list.png) | A/Directory 搜尋理解、日期與分批，暫放與恢復 | [清單](local/insights.png)，暫放限程序 |
| [insight](prototype/W6record.png) | A/Readers 可沿版本看出處，回目前版本修訂，記下後來片刻或維持 | [理解](local/insight.png)，完整模型履歷未接入 |
| [review-reading](extra/read.png) | F/Review 並讀本人觀點與事件，回選取或明選目標；A/Readers 查看精確版本 | [並讀](local/read.png)只涵蓋本機選擇，非重開 AI 回看 |
| [action-edit](prototype/W10r.png) | A/Preferences Reminder 新增、修改、移除、復原，無通知 | [提醒](local/action-edit.png)，限程序 |
| [delete-insight](prototype/W11u.png) | A/Results Removal 與 N/a_f1_transactions 原生影響預覽、取消與刪除，原片刻仍由本人管理 | [原生測試](native.txt)，新增依賴未接 |
| [delete-moment](prototype/W11m.png) | 同一路徑驗證版本與預覽，移除出處後理解可讀 | [F3-removed](core-full.json) · [匯出核對](inspect.txt)，無新 AI 類別的刪除證明 |

## V01–V15

| 項目 | 對應操作、證據與工程判斷 |
|---|---|
| V01 今天 | home，A/AndroidAApp 加 F/selection。邀請依本機日曆判斷，無背景 AI。缺跨程序設定 |
| V02 問題與觀察 | recorded、question、observation。W1、W3 頁面僅原型，產品未接 |
| V03 暫停與放棄 | home、compose，A/AndroidAApp 與 route。F2-home、edit、saving、local.py 確認重複要求不刪、可復原、重開清空 |
| V04 作者與反駁 | response，N/full_disclosure 防止舊觀察當事件證據，缺真實語意結果 |
| V05 自寫可空名 | meaning，A/Editor、view。W1 及原生 u_create，更新需指定目標 |
| V06 起草 | [採用](extra/adopt.png)、[復原](extra/undo.png)。F/Assistance.test 只驗編輯保護 |
| V07 AI 保留 | extra/undo.json 顯示取消勾選後儲存。Full 缺已審 AI 參考與獨立假設接受 |
| V08 精確外送 | [分享](prototype/W3share.png)，B2 本機測試拒絕錯誤目標、版本、逾時及引文。無實際外送 |
| V09 日期與直接關聯 | review-select，F/selection.test 與 local.py 覆蓋單層、交集、撤回、過期拒絕。無正式歷史選取許可 |
| V10 雙向出處 | entry、insight，N/full_portability、A/Readers。13 條精確出處含過去版本及已移除 |
| V11 後來與修訂 | insight、review-reading。F1-link、F3-keep 與 local.py，跨時間 AI 未通 |
| V12 暫放與略過 | entry、insight，A/AndroidAApp pause 及 F/withdraw，保留其他手選，限程序 |
| V13 查找分批 | library、insights、review-select，F/selection 與 A/Directory 逐批查詢。進階篩選至 100 筆後要求縮小範圍 |
| V14 外觀提醒 | settings、appearance、action-edit，local.py 可取消、設定及復原。長期保存未通 |
| V15 雙向刪除 | 兩個 delete 頁面，A/Results 和 N/a_f1_transactions。新類別刪除尚無產品證據 |

## W1–W11

| 操作 | 實際觀察及對應結果 |
|---|---|
| W1 | [記錄與陪我想](prototype/recorded.txt) → [問題](prototype/W1q.txt) → [空名理解](prototype/W1.txt)。V02 尚缺 |
| W2 | [中斷與接回](prototype/W2.txt)、[放棄](prototype/W2x.txt)。V03 限本機稿 |
| W3 | [部分](prototype/W3obs.txt) → [四筆](prototype/W3all.txt) → [可能角度](prototype/W3.txt) → [深入](prototype/W3deep.txt)。V08 尚缺真實比較 |
| W4 | [反駁](prototype/W4.txt) → [回答](prototype/W4answer.txt) → [承認有表達](prototype/W4reply.txt)。V04 只驗格式與引用 |
| W5 | [不足](prototype/W5.txt)保留未知。S3 真實結果未驗 |
| W6 | [思考紀錄](prototype/W6record.txt) → [原片刻](prototype/W6m.txt) → [理解](prototype/W6back.txt)。V10 的問答部分未接 |
| W7 | [新增後來片刻](prototype/W7.txt)、返回，再存後[進選取](prototype/W7save.txt)。V11 有原子連結，實際舊入口另提供維持與調整 |
| W8 | [整組](prototype/W8group.txt)、取消及[單選](prototype/W8solo.txt)，補走 24 片刻及 2 理解、另選修訂對象。V09 部分 |
| W9 | [更多](prototype/W9more.txt)、[日期](prototype/W9date.txt)、[恢復](prototype/W9restore.txt)、[理解暫放](prototype/W9paused.txt)。V12、13 的持久設定未接 |
| W10 | [預覽](prototype/W10preview.txt) → [套用](prototype/W10apply.txt)，[新增](prototype/W10added.txt) → [移除](prototype/W10removed.txt)。V14 部分 |
| W11 | [片刻影響](prototype/W11m.txt) → [保留理解](prototype/W11retained.txt)，重置示例再[刪理解](prototype/W11u.txt)。V15 限既有資料 |

## 視覺限制

[320](local/review-select-320.png) · [360](local/review-select-360.png) · [390](local/review-select-390.png) · [412](local/review-select-412.png) · [430](local/review-select-430.png) 均以 175% 根字級檢查無水平溢出，不能外推為所有畫面通過。主頁保留米色背景、最近三筆、主按鈕與下方導覽。示例故事、11 月固定日曆、填入和預寫文字僅在走讀使用。原型外框與故事選單不進產品。縮短視窗只近似可用空間，仍須 Android 軟鍵盤、字型替代、焦點、底部手勢區、背景、捲動位置、返回與重啟對照。
