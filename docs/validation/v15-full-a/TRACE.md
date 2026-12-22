# 追溯增量 · 核定 A 後

沿用[原型逐頁截圖及 W1–W11 操作](../v15-full/TRACE.md)、[逐按鈕紀錄](../v15-full/CONTROLS.md)、[三故事與變體](../v15-full/STORIES.md)。下表更新實作側。A 為 src/android-v15-a，F 為 src/android-v15-full，N 為 src-tauri/src。圖片是 Chromium 介面或合成資料，本批沒有實機或模型品質結論。

| 原型頁 | V／W | 現有入口和證據 | 未完或限制 |
|---|---|---|---|
| home | V01、V03／W2 | A/AndroidAApp 最近、寫下與接回，[首頁](local/home.png) 及 F2 重複放棄、切換、保存中 | A4 稿限本次程序，AI 對話離開失效 |
| library | V09、V13／W9 | A/Directory 搜尋、日期、翻頁與清除，[回看](local/library.png) | 尚無本人敏感條件 |
| settings-hub | V07、V14／W10 | F/Settings、PrivateTools，[顯示偏好](local/settings-hub.png)、查看版本與匯出，原生管理 Gemini | 顯示偏好限本次開啟，裝置憑證待驗 |
| appearance | V14／W10 | F/Settings 六色三字體，[套用](local/appearance.png)再讀 | 系統字型取決於裝置 |
| settings | V14／W10 | F/Settings，[週、雙週、月、關閉與天數](local/settings.png)，關閉仍可手動 | 未做背景通知 |
| entry | V02、V08／W1、W6 | A/Readers、F/Companion，從片刻進入[揭露](consent/consent.png)，核對原文、角色、版本與請求，取消零傳輸 | 無真實回覆 |
| edit-moment | V03、V10／W6 | A/Editor、N/full_local，更正連名稱建立新版本，F1-correct、F3-keep 核對 | 失效影響待完整人工查核 |
| compose | V03、V05／W1、W2 | A/Editor，[長文與短視窗](local/compose.png)，暫停、接續、放棄及復原 | 縮短視窗不代表真鍵盤 |
| recorded | V01、V02／W1 | A/AndroidAApp，[命名後查回](local/named.png)，可直接自寫或陪我想 | 步驟節奏尚待原機對照 |
| review-select | V09／W3、W8 | F/Review、selection，[單選與整組](local/review-select-320.png)，撤回不影響原手選，[430](local/review-select-430.png) | 僅本機，跨經驗外送關閉 |
| observation | V02、V04／W3、W5 | F/Companion、N/full_reflection，呈現推測、引文、未知、補充或自寫，離線測試參考開關 | 真實反例與比較未驗 |
| question | V02、V08／W1 | F/Companion 確認後單次送出，可回答或跳過。N/full_reflection 驗回覆及拒絕舊 token | 本人拒絕與跳過事件待核 |
| answer-saved | V04、V10／W4、W6 | F/Companion、N/full_answers，重開原題、[更正](answers/edit.png)、[移除](answers/remove.png)或要求回饋 | 尚無完整拒絕時間線 |
| response | V04、V08／W4 | N/full_reflection 與 full_disclosure 檢查 B2 六段、用途、逐字引文，UI 可補充 | S2 撤回或修正的實際品質待驗 |
| meaning | V05、V06、V07／W1、W4 | F/Companion、N/full_review 採用、復原、再改與明選保存。取消參考只帶自寫文字到 A/Editor，[修訂目標](local/meaning.png) | 現有起草限從片刻開空稿，原編輯器內復原流程待整合 |
| insights | V12、V13／W9 | A/Directory，[我的理解](local/insights.png)，搜尋、暫放、恢復 | 敏感條件門檻保留 |
| insight | V10、V11／W6、W7 | A/Readers，[理解](local/insight.png)看當時、目前、歷史與後來片刻，維持不寫新版本 | 一層理解與問答任選關聯尚未完整 |
| review-reading | V09、V11／W3、W5、W8 | F/Review，[並讀](local/read.png)、回選取、另選修訂目標 | 保留 13A、11B、14B |
| action-edit | V14／W10 | A/Preferences、N/full_local，[個別提醒](local/action-edit.png)新增、改、移除、復原與重開查回 | 復原限程序內 |
| delete-insight | V15／W11 | A/Results、N/a_f1_transactions、full_review，影響預覽及移除，保留片刻 | 新事件及關聯影響待驗 |
| delete-moment | V15／W11 | A/Results、N/full_reflection，刪來源、移除引用與清問答，F3-removed、[出處檢視](local/inspect.png) | 手機端檔案挑選與清理待驗 |

五個寬度僅量測同一回看選取入口，沒有聲稱全頁全尺寸相符。日期、關係篩選、草稿、長文及大字的動作條件見 tests/android-full/local.py。原型故事與正式輸出分開，任何合成字串只供工程驗證。
