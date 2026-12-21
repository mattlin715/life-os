# 原型控制項清冊

每列以 JSONL 的行號定位。前一行是操作前，當行是操作後。錄製包含原型展示控制、條件隱藏節點和頁首導覽，出現在 DOM 不表示按過。change 可能在下一個點擊才送達。第二條走讀 extra 使用具名按鈕和斷言，見 extra.py。

| 頁面 | DOM 的 data-act 聯集 | 走讀行號或補充紀錄 |
|---|---|---|
| home | back · discard-thought · dismiss-discard · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · new-moment · open-moment · pause · resume · resume-selection · settings · start-review · undo-discard | 1, 2, 12, 13, 50, 53, 54, 55, 63, 77, 86, 90, 92, 100, 101, 115, 116, 117, 137, 138, 160, 177 |
| library | back · dismiss-notice · fill-example · list-apply · list-clear · list-more · nav-home · nav-insights · nav-library · open-moment · pause · settings · start-review | 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 167, 168 |
| settings-hub | appearance · back · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · review-settings · settings | 102, 105, 110, 113, 114 |
| appearance | back · cancel-appearance · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · save-appearance · settings | 106, 107, 108, 109, 111, 112 |
| settings | back · cancel-settings · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · save-settings · settings | 103, 104 |
| entry | back · delete-moment · dismiss-notice · edit-moment · entry-write · fill-example · link-insight · nav-home · nav-insights · nav-library · open-insight · pause · settings · single-start · toggle-moment-skip · toggle-record | 30, 31, 130, 131, 132, 133, 134, 135, 136, 161, 162, 163 |
| edit-moment | back · cancel-moment-edit · save-moment-edit · settings | edit |
| compose | back · discard-composer · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · save-moment · settings | 3, 4, 5, 34, 35, 37, 38, 51, 52 |
| recorded | back · daily-question · discard-thought · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · settings | 6, 7 |
| review-select | apply-range · back · dismiss-notice · fill-example · more-moments · nav-home · nav-insights · nav-library · observe-selected · pause · settings · view-selected | 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 56, 57, 58, 59, 64, 65, 66, 78, 87, 93, batch |
| observation | back · disagree · discard-thought · dismiss-notice · explore · fill-example · nav-home · nav-insights · nav-library · pause · settings | 60, 61, 62, 67, 68, 79, 80, 88, 89, 94, observe |
| question | angle-0 · angle-1 · angle-2 · angle-3 · angle-4 · back · discard-thought · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · save-answer · settings | 8, 9, 10, 11, 14, 15, 16, 69, 70, 71, 81, 82, 95, 96 |
| answer-saved | back · discard-thought · dismiss-notice · fill-example · followup · nav-home · nav-insights · nav-library · pause · settings · write-understanding | 17, 18, 72, 83, 84, 85, 91, 97, answer |
| response | back · discard-thought · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · settings · write-understanding | 98, 99, response |
| meaning | apply-draft · back · discard-thought · dismiss-draft · dismiss-notice · draft-example · fill-example · nav-home · nav-insights · nav-library · pause · save-understanding · settings · undo-draft | 19, 20, 21, 73, 74, adopt, preview, undo |
| insights | back · dismiss-notice · fill-example · list-apply · list-clear · list-more · nav-home · nav-insights · nav-library · open-insight · pause · settings | 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 169, 178, 183, 184 |
| insight | action-edit · back · delete-insight · dismiss-notice · edit-understanding · fill-example · later-moment · nav-home · nav-insights · nav-library · open-reference · open-source · pause · remove-action · review-insight · settings · toggle-insight · undo-action | 22, 23, 24, 25, 26, 27, 28, 29, 32, 33, 36, 75, 76, 151, 152, 156, 157, 158, 159, 170, 171, 172, 173, 174, 175, 176, 179, 180, revised |
| review-reading | back · nav-home · nav-insights · nav-library · open-insight · settings | read |
| action-edit | back · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · save-action · settings · try-0 · try-1 · try-2 | 153, 154, 155 |
| delete-insight | back · cancel-delete-item · confirm-delete · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · settings | 181, 182 |
| delete-moment | back · cancel-delete-item · confirm-delete-moment · dismiss-notice · fill-example · nav-home · nav-insights · nav-library · pause · settings | 164, 165, 166 |

## 實際操作

| 行 | 前頁 | 事件 | 後頁 |
|---|---|---|---|
| 3 | home | click new-moment 寫下片刻 | compose |
| 6 | compose | change v15-moment-text textarea、click save-moment 留下這個片刻 | recorded |
| 8 | recorded | click daily-question 陪我想一想 | question |
| 12 | question | change v15-answer textarea、click pause 先到這裡 | home |
| 14 | home | click resume 今天我希望有人理解我，但沒有開口 › 回答到一半 · 繼續寫回答 | question |
| 15 | question | click SUMMARY 還沒頭緒？看看幾個可能的想法 | question |
| 17 | question | click save-answer 留下我的回答 | answer-saved |
| 19 | answer-saved | click write-understanding 直接寫下我的理解 | meaning |
| 22 | meaning | change v15-meaning-text textarea、click save-understanding 留下這份理解 | insight |
| 24 | insight | click SUMMARY 這份理解是怎麼來的？ 來自 1 個片刻 | insight |
| 28 | insight | click SUMMARY 我的回答 | insight |
| 30 | insight | click open-source → | entry |
| 32 | entry | click back 回到這份理解 | insight |
| 34 | insight | click later-moment 記下後來發生的事 新增一個片刻，連到這份理解 | compose |
| 36 | compose | click back 上一頁 | insight |
| 37 | insight | click later-moment 記下後來發生的事 新增一個片刻，連到這份理解 | compose |
| 39 | compose | change v15-moment-text textarea、click save-moment 留下這個片刻 | review-select |
| 41 | review-select | click SUMMARY 我的理解 · 目前的看法（已選 1 份） | review-select |
| 44 | review-select | click INPUT checkbox、change INPUT checkbox | review-select |
| 46 | review-select | click INPUT checkbox、change INPUT checkbox | review-select |
| 47 | review-select | click INPUT checkbox、change INPUT checkbox | review-select |
| 48 | review-select | click SUMMARY 找片刻 · 搜尋與日期 | review-select |
| 50 | review-select | click pause 先到這裡 | home |
| 51 | home | click new-moment 寫下片刻 | compose |
| 53 | compose | change v15-moment-text textarea、click discard-composer × | home |
| 56 | home | click start-review 看看這些片刻 | review-select |
| 57 | review-select | click INPUT checkbox、change INPUT checkbox | review-select |
| 58 | review-select | click SUMMARY 查看這次與 AI 分享的內容 | review-select |
| 60 | review-select | click observe-selected 一起看看 | observation |
| 64 | home | click start-review 看看這些片刻 | review-select |
| 65 | review-select | click SUMMARY 查看這次與 AI 分享的內容 | review-select |
| 67 | review-select | click observe-selected 一起看看 | observation |
| 69 | observation | click explore 有點像，繼續想想 | question |
| 72 | question | change v15-answer textarea、click save-answer 留下我的回答 | answer-saved |
| 73 | answer-saved | click write-understanding 直接寫下我的理解 | meaning |
| 75 | meaning | change v15-meaning-text textarea、click save-understanding 留下這份理解 | insight |
| 77 | insight | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | home |
| 78 | home | click start-review 看看這些片刻 | review-select |
| 79 | review-select | click observe-selected 一起看看 | observation |
| 81 | observation | click disagree 不太像，我想補充 | question |
| 83 | question | change v15-answer textarea、click save-answer 留下我的回答 | answer-saved |
| 86 | answer-saved | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | home |
| 87 | home | click start-review 看看這些片刻 | review-select |
| 88 | review-select | click observe-selected 一起看看 | observation |
| 90 | observation | click pause 先到這裡 | home |
| 91 | home | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | answer-saved |
| 93 | home | click start-review 看看這些片刻 | review-select |
| 94 | review-select | click observe-selected 一起看看 | observation |
| 95 | observation | click disagree 不太像，我想補充 | question |
| 97 | question | change v15-answer textarea、click save-answer 留下我的回答 | answer-saved |
| 98 | answer-saved | click followup 帶著回答，再一起看看 | response |
| 100 | response | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | home |
| 102 | home | click settings ⚙ | settings-hub |
| 103 | settings-hub | click review-settings 回看與提醒 › 每週 · 預先整理最近 30 天 | settings |
| 105 | settings | click cancel-settings 先不改 | settings-hub |
| 106 | settings-hub | click appearance 色調與字體 · 奶油晴藍 | appearance |
| 108 | appearance | click INPUT radio、change INPUT radio | appearance |
| 110 | appearance | click cancel-appearance 先不改 | settings-hub |
| 111 | settings-hub | click appearance 色調與字體 · 奶油晴藍 | appearance |
| 112 | appearance | click INPUT radio | appearance |
| 113 | appearance | click save-appearance 使用這個樣子 | settings-hub |
| 115 | settings-hub | click back 上一頁 | home |
| 116 | home | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | home |
| 118 | home | click nav-library 查看所有片刻 | library |
| 120 | library | click list-more 顯示更多（還有 14 個片刻） | library |
| 121 | library | click SUMMARY 找片刻 · 搜尋與日期 | library |
| 123 | library | change v15-moments-from date | library |
| 124 | library | click list-apply 套用日期範圍 | library |
| 126 | library | change v15-moments-to date | library |
| 127 | library | click list-apply 套用日期範圍 | library |
| 128 | library | change v15-moments-query search | library |
| 130 | library | click open-moment 回家路上的天空 回看時略過 › 晚霞很漂亮，暫時忘了工作的事情。 11/17 19:36 | entry |
| 132 | entry | click SUMMARY 管理這個片刻 | entry |
| 134 | entry | click toggle-moment-skip 恢復列入回看 | entry |
| 136 | entry | change v15-story 期待被理解，但沒有表達 已經表達，但仍被忽視 資料不足，暫時不下結論 片刻較多：查找與選取（24 個） 查找與狀態：24 | entry |
| 137 | entry | click nav-home 今天 | home |
| 139 | home | click nav-insights 我的理解 | insights |
| 141 | insights | click list-more 顯示更多（還有 2 份理解） | insights |
| 142 | insights | click SUMMARY 找理解 · 搜尋與日期 | insights |
| 144 | insights | change v15-insights-query search | insights |
| 145 | insights | change v15-insights-to date | insights |
| 146 | insights | click list-apply 套用日期範圍 | insights |
| 148 | insights | change v15-insights-from date | insights |
| 149 | insights | click list-apply 套用日期範圍 | insights |
| 151 | insights | click open-insight 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係 | insight |
| 153 | insight | click action-edit 給自己留個小提醒 | action-edit |
| 156 | action-edit | change v15-action-text textarea、click save-action 留下這個小提醒 | insight |
| 158 | insight | click remove-action × | insight |
| 161 | home | click open-moment 有點委屈 › 我又答應了額外工作，卻覺得沒有人理解我的難處。當時沒有說明工作量。 11/23 21:06 | entry |
| 162 | entry | click SUMMARY 管理這個片刻 | entry |
| 164 | entry | click delete-moment 刪除這個片刻 | delete-moment |
| 166 | delete-moment | click SUMMARY 會保留的相關理解（1 份） | delete-moment |
| 167 | delete-moment | click confirm-delete-moment 確認刪除這個片刻 | library |
| 169 | library | click nav-insights 我的理解 | insights |
| 170 | insights | click open-insight 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係 | insight |
| 171 | insight | click SUMMARY 這份理解是怎麼來的？ 來自 4 個片刻與 1 份先前的理解 | insight |
| 173 | insight | click SUMMARY 調整這份理解 | insight |
| 175 | insight | click toggle-insight 先放一放 | insight |
| 178 | home | click nav-insights 我的理解 | insights |
| 179 | insights | click open-insight 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係 | insight |
| 180 | insight | click SUMMARY 調整這份理解 | insight |
| 181 | insight | click delete-insight 刪除這份理解 | delete-insight |
| 183 | delete-insight | click confirm-delete 確認刪除這份理解 | insights |

## 原型 switch 的所有分支

破折號代表第一條走讀未錄到該點擊。角度、提示選項、輸入、返回、主導覽及觸控的其他處理見上表及 HTML 事件註冊。未命中的分支仍須驗證。

| HTML 行 | 分支 | 第一條走讀點擊行號 |
|---|---|---|
| 630 | list-apply | 124, 127, 146, 149 |
| 631 | list-clear | — |
| 632 | list-more | 120, 141 |
| 633 | settings | 102 |
| 634 | review-settings | 103 |
| 635 | appearance | 106, 111 |
| 636 | save-appearance | 113 |
| 637 | cancel-appearance | 110 |
| 638 | save-settings | — |
| 639 | cancel-settings | 105 |
| 640 | dismiss-notice | — |
| 641 | dismiss-discard | — |
| 642 | clear-find | — |
| 643 | apply-range | — |
| 644 | more-moments | — |
| 645 | view-selected | — |
| 646 | open-source | 30 |
| 647 | toggle-moment-skip | 134 |
| 648 | relation-next | — |
| 649 | relation-back | — |
| 650 | pause | 12, 50, 90 |
| 651 | new-moment | 3, 51 |
| 652 | resume-composer | — |
| 653 | discard-composer | 53 |
| 654 | discard-thought | — |
| 659 | undo-discard | — |
| 660 | save-moment | 6, 39 |
| 667 | open-moment | 130, 161 |
| 668 | toggle-record | — |
| 669 | edit-moment | — |
| 670 | save-moment-edit | — |
| 671 | cancel-moment-edit | — |
| 672 | resume | 14 |
| 673 | single-start | — |
| 674 | entry-write | — |
| 675 | daily-question | 8 |
| 676 | start-review | 56, 64, 78, 87, 93 |
| 677 | resume-selection | — |
| 678 | observe-selected | 60, 67, 79, 88, 94 |
| 685 | explore | 69 |
| 686 | disagree | 81, 95 |
| 687 | save-answer | 17, 72, 83, 97 |
| 688 | followup | 98 |
| 689 | write-understanding | 19, 73 |
| 690 | draft-example | — |
| 691 | dismiss-draft | — |
| 692 | apply-draft | — |
| 693 | undo-draft | — |
| 694 | save-understanding | 22, 75 |
| 695 | open-insight | 151, 170, 179 |
| 696 | open-reference | — |
| 699 | locate-insight | — |
| 702 | open-reading-insight | — |
| 703 | edit-understanding | — |
| 706 | cancel-edit | — |
| 707 | later-moment | 34, 37 |
| 710 | link-insight | — |
| 711 | continue-linked-review | — |
| 712 | review-insight | — |
| 716 | action-edit | 153 |
| 717 | resume-action | — |
| 718 | save-action | 156 |
| 719 | remove-action | 158 |
| 720 | undo-action | — |
| 721 | toggle-insight | 175 |
| 722 | delete-insight | 181 |
| 723 | delete-moment | 164 |
| 724 | cancel-delete-item | — |
| 725 | confirm-delete | 183 |
| 726 | confirm-delete-moment | 167 |
| 727 | fill-example | — |
