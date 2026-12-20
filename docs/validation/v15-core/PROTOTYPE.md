# 原始 v15 與本次候選

實作前取自 a9433c4e3a979110e5d159d60e2bfea6a536a1f2 的原型，HTML SHA-256 為 `91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96`。核對 cbc5e2c3f0707520fb980e152892e36859e8782f 的 REVIEWER_RECEIPT，SHA-256 為 `feda1adb196035cc3b314418e97d3ed79253230988724c295d071a72f29e089f`。既有理解確認不代替本次獨立審閱。

沙箱 Chromium 156.0.8078.79，390 × 844。僅在 loopback 提供原檔，阻擋外部載入，字型採 fallback。使用實際控制項，不改 HTML。見[按鍵與填值](prototype/ops.txt)，各批前的數字按可見控制項排列，s 切故事、c 留畫面、r 重新整理。下列 txt 為當下 body.innerText 摘存，可能包含原型固定介面文字。原始故事均屬示例。

## W1–11 走讀

| 路徑 | 動作和所見 | 觀察證據 |
| --- | --- | --- |
| W1 | 今天 → 留下希望被理解卻沒開口的片刻 → 陪我想一想 → 回答需要時間 → 空白名稱寫理解。先問，再由本人寫。 | [首頁](prototype/home.png) · [問題](prototype/W1q.txt) · [寫作](prototype/W1.png) · [保存](prototype/W1done.txt) |
| W2 | 回答途中先到這裡，從今天接續。另開草稿輸入「未存」後放棄，原資料還在。 | [接續](prototype/W2.txt) · [放棄](prototype/W2x.txt) |
| W3 | 故事 a 展開分享內容，部分選取時未形成模式。四筆一起看，11/02、09、23 有相似處，11/16 表達後得到幫助。繼續想，寫下主管與朋友情境不同。 | [選取](prototype/W3share.txt) · [子集](prototype/W3obs.txt) · [反例](prototype/W3.png) · [結果](prototype/W3end.txt) |
| W4 | 故事 b 選「不太像」再補充已經表達卻未獲回應。預寫回覆承認未記下不代表沒做，原片刻未改。 | [回覆](prototype/W4reply.txt) |
| W5 | 故事 c 的背景及線索不足，停止而不留下結論。 | [保留未知](prototype/W5.txt) |
| W6 | 展開出處與思考紀錄，見當時回答。沿箭頭到片刻，再沿關聯回到原理解。 | [回答](prototype/W6record.txt) · [片刻](prototype/W6m.txt) · [回來](prototype/W6back.txt) |
| W7 | 從理解新增後來片刻，返回再進入，保存「後來我說了」。原型進入已選一個片刻和一份理解的選取頁，未在此看到明確維持鍵。候選補上維持、修訂與離開。 | [對象](prototype/W7.txt) · [差異](prototype/W7save.txt) |
| W8 | 選最近直接參考的一組、取消、單選再查找。文案只展開一層，手選項可保留。候選限手選片刻。 | [整組](prototype/W8group.txt) · [單選](prototype/W8solo.txt) |
| W9 | 故事 e 在 24 個片刻與 12 份理解分批、查天空或主管、設單端及雙端日期，操作略過、恢復及暫放。 | [更多](prototype/W9more.txt) · [起日](prototype/W9from.txt) · [雙端](prototype/W9date.png) · [理解](prototype/W9uboth.txt) · [暫放](prototype/W9paused.txt) |
| W10 | 設定中預覽、取消與套用，新增「試著多休息」再移除。畫面含晨光杏橙共六色，較五色說明多一項。 | [預覽](prototype/W10preview.txt) · [套用](prototype/W10apply.txt) · [新增](prototype/W10added.txt) · [移除](prototype/W10removed.txt) |
| W11 | 刪有關聯的片刻後仍能讀理解，重置示例另刪理解，提示原片刻保留。W1 可見預勾 AI 保留及起草。 | [影響](prototype/W11m.txt) · [理解保留](prototype/W11retained.txt) · [刪理解](prototype/W11u.txt) · [結果](prototype/W11done.txt) |

## 採用的邊界

| 類別 | 本次處理 |
| --- | --- |
| 已確認體驗 | 先留片刻、可停止、從自己寫的理解再回到實際經驗。記錄中沒提到表達，仍可寫自己曾表達而未獲回應。 |
| 原型固定故事 | AI 問答、分享預覽、批次直接關聯與起草只作設計對照。沒有將固定回答、勾選預設或原型資料寫進候選。 |
| 已核 A | 一個 owner、一份主資料、確切版本、1–32 條來源和 removed 計數、本人明確寫入、後來片刻原子連結、結果查回與獨立結案。刪來源後本人仍擁有原文和修訂權。 |
| 尚待核定 | 若要跨程序保留，建議同一原生儲存區內由 owner 管理、按 profile 及實體 ID 綁定暫放與提醒。限定讀寫、版本檢查、明確清除、隨實體刪除及失敗回滾。提醒不進索引、通知或模型。片刻名如必需，須跟片刻 revision 同步、保留精確歷史並納入刪除。此次均未加欄位。 |
| 延後 | 外觀及邀請只在程序內生效，啟用與範圍可用，沒有每週或每兩週排程。持久設定、精確字體資產、問答 adapter、真實模型、跨理解和跨時間分析另案。 |

## V01–15 對照

程式位置相對於 src/android-v15-a。證據編號對應[產品旅程](JOURNEYS.md)。完成表示工程及所列測試層，實機待驗。

| 項目 | 狀態與定位 | 已驗界線及欠項 |
| --- | --- | --- |
| V01 今天 | 完成，AndroidAApp 的 home 與 invitation | UX-01、03。依日期及略過條件邀請，草稿並存，無個性推論。 |
| V02 問題與觀察 | 部分，Editor 的 steps | UX-02、05 有本機步驟。B 單片刻提問和 C 多片刻觀察延期。 |
| V03 暫停、接回、放棄 | 完成，AndroidAApp 的 drafts、discard，route 的 useRoute | UX-03，A4 程序內分開保留，不將未送稿當作提交。 |
| V04 作者與反駁 | 部分，Readers 的 ThoughtReader、Citation | UX-06、07 可分辨本人文字及引用。B 反駁能力未接入。 |
| V05 自寫並可空名 | 完成，Editor、view 的 displayTitle | UX-05，本人文字與可空名稱，fallback 不寫回。 |
| V06 AI 起草與復原 | 延期，Editor 僅自寫 | W1 示例，無起草來源或呼叫。 |
| V07 AI 保留 | 延期，client 的 Request | W1 預勾未採用，AI 產物不會取得本人理解的作者身分。 |
| V08 精確外送 | 延期，client、Android A capability | 本機勾選只用於閱讀，沒有外送權限。 |
| V09 日期與直接關聯 | 部分，Directory、library 的 toggle、Readers | UX-04、05、07，明確點選與次序。未作跨理解批選或遞迴。 |
| V10 雙向與當時版本 | 完成，Readers 的 Version、Citation、MomentReader | UX-06、08，查指定 ID 加 revision，刪除後只留非內容標記。 |
| V11 後來與修訂 | 完成，draft 的 request、AndroidAApp 的 momentActions | UX-07，既有單一交易。維持無新版本，連結不自動變出處。 |
| V12 略過與暫放 | 程序內完成，pause、matches | UX-04，可恢復。跨程序待核。 |
| V13 搜尋與分批 | 完成，library、matches、Directory | UX-04，遍歷現行資料，畫面每批 10 筆。更大資料量的啟動成本待量測。 |
| V14 外觀與提醒 | 部分，Preferences、Reminder | UX-09，六色、裝置字型、邀請開關與範圍、本人提醒。持久保存未核。 |
| V15 雙向刪除 | 已核 A 範圍完成，Results 的 Removal、AFlow、a_f1_transactions.rs | UX-08，原生預覽防過期、清除、回滾、收據。既有草稿引用目標時先保留資料並請使用者處理草稿。 |

A 的驗證能證明資料承載與選擇邊界。它無法回答人是否願意長期回來，或模型是否能辨認反例。排除四種偏移做法，包括將固定回覆包裝成理解、以沒記錄推論沒表達、把後續默認成來源、以方便為由自動重送或結案。後續需要的決策可集中在暫放和提醒的持久化、片刻是否需要獨立名稱。建議先以此候選驗收核心使用感，再決定是否增加資料契約。
