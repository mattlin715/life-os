# 操作與畫面逐步對照

原件與相同狀態的畫面元件。每列核對 390 px 畫面的文字、控制項、狀態、尺寸、位置、色彩與排版。標有五寬的步驟另測 320、360、412、430 px。PNG 連結對應兩邊相同位元組，詳見 [兩端摘要](steps.json)。與真實原生資料聯動的畫面另列在 [逐頁對照](PAGES.md)。

s 為切換故事，r 為重載，c 為不改內容的走讀檢查點。最後 18 列覆蓋字體與色調組合。逐元素量測見 [壓縮 JSON](controls.json.gz)，fields 列出各欄。

|步驟|畫面|操作或檢查點|元素|核對|PNG|
|---:|---|---|---:|---|---|
|1|home|開啟|51|五寬相符|[原件](frames/home-html.png) · [元件](frames/home-view.png)|
|2|home|c home|51|相符||
|3|compose|new-moment · 寫下片刻|44|五寬相符|[原件](frames/compose-html.png) · [元件](frames/compose-view.png)|
|4|compose|v15-moment-text · textarea → 今天我希望有人理解我，但沒有開口。|44|相符||
|5|compose|c compose|44|相符||
|6|recorded|save-moment · 留下這個片刻|48|五寬相符|[原件](frames/recorded-html.png) · [元件](frames/recorded-view.png)|
|7|recorded|c recorded|48|相符||
|8|question|daily-question · 陪我想一想|50|五寬相符|[原件](frames/question-html.png) · [元件](frames/question-view.png)|
|9|question|v15-answer · textarea → 我需要一點時間。|50|相符||
|10|question|c W1q|50|相符||
|11|home|pause · 先到這裡|60|相符||
|12|home|c W2|60|相符||
|13|question|resume · 今天我希望有人理解我，但沒有開口 › 回答到一半 · 繼續寫回答|50|相符||
|14|question|SUMMARY · 還沒頭緒？看看幾個可能的想法|50|相符||
|15|answer-saved|save-answer · 留下我的回答|53|五寬相符|[原件](frames/answer-saved-html.png) · [元件](frames/answer-saved-view.png)|
|16|meaning|write-understanding · 直接寫下我的理解|53|五寬相符|[原件](frames/meaning-html.png) · [元件](frames/meaning-view.png)|
|17|meaning|v15-meaning-text · textarea → 有時我還沒準備好。|53|相符||
|18|meaning|c W1|53|相符||
|19|insight|save-understanding · 留下這份理解|58|五寬相符|[原件](frames/insight-html.png) · [元件](frames/insight-view.png)|
|20|insight|c W1done|58|相符||
|21|insight|SUMMARY · 這份理解是怎麼來的？ 來自 1 個片刻|58|相符||
|22|insight|c W6|58|相符||
|23|insight|SUMMARY · 我的回答|58|相符||
|24|insight|c W6record|58|相符||
|25|entry|open-source · →|71|五寬相符|[原件](frames/entry-html.png) · [元件](frames/entry-view.png)|
|26|entry|c W6m|71|相符||
|27|insight|back · 回到這份理解|58|相符||
|28|insight|c W6back|58|相符||
|29|compose|later-moment · 記下後來發生的事 新增一個片刻，連到這份理解|45|相符||
|30|compose|c W7|45|相符||
|31|insight|back · 上一頁|58|相符||
|32|compose|later-moment · 記下後來發生的事 新增一個片刻，連到這份理解|45|相符||
|33|compose|v15-moment-text · textarea → 後來我說了。|45|相符||
|34|review-select|save-moment · 留下這個片刻|176|五寬相符|[原件](frames/review-select-html.png) · [元件](frames/review-select-view.png)|
|35|review-select|c W7save|176|相符||
|36|review-select|SUMMARY · 我的理解 · 目前的看法（已選 1 份）|176|相符||
|37|review-select|c W8|176|相符||
|38|review-select|INPUT · checkbox|179|相符||
|39|review-select|c W8group|179|相符|[原件](frames/W8group-html.png) · [元件](frames/W8group-view.png)|
|40|review-select|INPUT · checkbox|176|相符||
|41|review-select|INPUT · checkbox|179|相符||
|42|review-select|SUMMARY · 找片刻 · 搜尋與日期|179|相符||
|43|review-select|c W8solo|179|相符||
|44|home|pause · 先到這裡|52|相符||
|45|compose|new-moment · 寫下片刻|44|相符||
|46|compose|v15-moment-text · textarea → 未存|44|相符||
|47|home|discard-composer · ×|57|相符||
|48|home|c W2x|57|相符|[原件](frames/W2x-html.png) · [元件](frames/W2x-view.png)|
|49|home|r|51|相符||
|50|review-select|start-review · 看看這些片刻|146|相符||
|51|review-select|INPUT · checkbox|143|相符||
|52|review-select|SUMMARY · 查看這次與 AI 分享的內容|143|相符||
|53|review-select|c W3share|143|相符||
|54|observation|observe-selected · 一起看看|52|五寬相符|[原件](frames/observation-html.png) · [元件](frames/observation-view.png)|
|55|observation|c W3obs|52|相符||
|56|home|r|51|相符||
|57|review-select|start-review · 看看這些片刻|146|相符||
|58|review-select|SUMMARY · 查看這次與 AI 分享的內容|146|相符||
|59|review-select|c W3all|146|相符||
|60|observation|observe-selected · 一起看看|56|相符||
|61|observation|c W3|56|相符||
|62|question|explore · 有點像，繼續想想|50|相符||
|63|question|c W3deep|50|相符|[原件](frames/W3deep-html.png) · [元件](frames/W3deep-view.png)|
|64|question|v15-answer · textarea → 我擔心有後果。|50|相符||
|65|answer-saved|save-answer · 留下我的回答|64|相符||
|66|meaning|write-understanding · 直接寫下我的理解|53|相符||
|67|meaning|v15-meaning-text · textarea → 面對主管時會擔心，和朋友相處不同。|53|相符||
|68|insight|save-understanding · 留下這份理解|89|相符||
|69|insight|c W3end|89|相符||
|70|home|s b|51|相符||
|71|review-select|start-review · 看看這些片刻|146|相符||
|72|observation|observe-selected · 一起看看|56|相符||
|73|observation|c W4|56|相符||
|74|question|disagree · 不太像，我想補充|41|相符||
|75|question|v15-answer · textarea → 我已經說出來，對方仍然沒有回應。|41|相符||
|76|answer-saved|save-answer · 留下我的回答|64|相符||
|77|answer-saved|c W4answer|64|相符||
|78|home|s c|51|相符||
|79|review-select|start-review · 看看這些片刻|134|相符||
|80|observation|observe-selected · 一起看看|52|相符||
|81|observation|c W5|52|相符||
|82|home|pause · 先到這裡|60|相符||
|83|answer-saved|s b|64|相符||
|84|home|r|51|相符||
|85|review-select|start-review · 看看這些片刻|146|相符||
|86|observation|observe-selected · 一起看看|56|相符||
|87|question|disagree · 不太像，我想補充|41|相符||
|88|question|v15-answer · textarea → 我已經說出來，對方仍然沒有回應。|41|相符||
|89|answer-saved|save-answer · 留下我的回答|64|相符||
|90|response|followup · 帶著回答，再一起看看|43|五寬相符|[原件](frames/response-html.png) · [元件](frames/response-view.png)|
|91|response|c W4reply|43|相符||
|92|home|s e|52|相符||
|93|home|r|51|相符||
|94|settings-hub|settings · ⚙|32|五寬相符|[原件](frames/settings-hub-html.png) · [元件](frames/settings-hub-view.png)|
|95|settings|review-settings · 回看與提醒 › 每週 · 預先整理最近 30 天|39|五寬相符|[原件](frames/settings-html.png) · [元件](frames/settings-view.png)|
|96|settings|c W10pref|39|相符||
|97|settings-hub|cancel-settings · 先不改|32|相符||
|98|appearance|appearance · 色調與字體 · 奶油晴藍|74|五寬相符|[原件](frames/appearance-html.png) · [元件](frames/appearance-view.png)|
|99|appearance|c W10|74|相符||
|100|appearance|INPUT · radio|74|相符||
|101|appearance|c W10preview|74|相符|[原件](frames/W10preview-html.png) · [元件](frames/W10preview-view.png)|
|102|settings-hub|cancel-appearance · 先不改|32|相符||
|103|appearance|appearance · 色調與字體 · 奶油晴藍|74|相符||
|104|appearance|INPUT · radio|74|相符||
|105|settings-hub|save-appearance · 使用這個樣子|32|相符||
|106|settings-hub|c W10apply|32|相符||
|107|home|back · 上一頁|51|相符||
|108|home|s e|52|相符||
|109|home|c W9home|52|相符||
|110|library|nav-library · 查看所有片刻|114|五寬相符|[原件](frames/library-html.png) · [元件](frames/library-view.png)|
|111|library|c W9|114|相符||
|112|library|list-more · 顯示更多（還有 14 個片刻）|185|相符||
|113|library|SUMMARY · 找片刻 · 搜尋與日期|185|相符||
|114|library|c W9more|185|相符||
|115|library|v15-moments-from · date → 2026-11-01|185|相符||
|116|library|list-apply · 套用日期範圍|115|相符||
|117|library|c W9from|115|相符||
|118|library|v15-moments-to · date → 2026-11-28|115|相符||
|119|library|list-apply · 套用日期範圍|115|相符||
|120|library|v15-moments-query · search → 天空|51|相符||
|121|library|c W9date|51|相符||
|122|entry|open-moment · 回家路上的天空 回看時略過 › 晚霞很漂亮，暫時忘了工作的事情。 11/17 19:36|55|相符||
|123|entry|c W9skip|55|相符|[原件](frames/W9skip-html.png) · [元件](frames/W9skip-view.png)|
|124|entry|SUMMARY · 管理這個片刻|55|相符||
|125|entry|c W9manage|55|相符||
|126|entry|toggle-moment-skip · 恢復列入回看|54|相符||
|127|entry|c W9restore|54|相符||
|128|entry|s e|54|相符||
|129|home|nav-home · 今天|51|相符||
|130|home|c W9u|51|相符||
|131|insights|nav-insights · 我的理解|129|五寬相符|[原件](frames/insights-html.png) · [元件](frames/insights-view.png)|
|132|insights|c W9list|129|相符||
|133|insights|list-more · 顯示更多（還有 2 份理解）|144|相符||
|134|insights|SUMMARY · 找理解 · 搜尋與日期|144|相符||
|135|insights|c W9umore|144|相符||
|136|insights|v15-insights-query · search → 主管|55|相符||
|137|insights|v15-insights-to · date → 2026-11-28|55|相符||
|138|insights|list-apply · 套用日期範圍|55|相符||
|139|insights|c W9uto|55|相符||
|140|insights|v15-insights-from · date → 2026-10-01|55|相符||
|141|insights|list-apply · 套用日期範圍|55|相符||
|142|insights|c W9uboth|55|相符||
|143|insight|open-insight · 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係。 建立 2026/11/15 · 更新 2026/11/28 來自 4 個片刻|125|相符||
|144|insight|c W9ud|125|相符||
|145|action-edit|action-edit · 給自己留個小提醒|45|五寬相符|[原件](frames/action-edit-html.png) · [元件](frames/action-edit-view.png)|
|146|action-edit|c W10r|45|相符||
|147|action-edit|v15-action-text · textarea → 試著多休息|45|相符||
|148|insight|save-action · 留下這個小提醒|131|相符||
|149|insight|c W10added|131|相符||
|150|insight|remove-action · ×|126|相符||
|151|insight|c W10removed|126|相符||
|152|home|r|51|相符||
|153|entry|open-moment · 有點委屈 › 我又答應了額外工作，卻覺得沒有人理解我的難處。當時沒有說明工作量。 11/23 21:06|71|相符||
|154|entry|SUMMARY · 管理這個片刻|71|相符||
|155|entry|c W11manage|71|相符||
|156|delete-moment|delete-moment · 刪除這個片刻|31|五寬相符|[原件](frames/delete-moment-html.png) · [元件](frames/delete-moment-view.png)|
|157|delete-moment|c W11m|31|相符||
|158|delete-moment|SUMMARY · 會保留的相關理解（1 份）|31|相符||
|159|library|confirm-delete-moment · 確認刪除這個片刻|63|相符||
|160|library|c W11after|63|相符|[原件](frames/W11after-html.png) · [元件](frames/W11after-view.png)|
|161|insights|nav-insights · 我的理解|62|相符||
|162|insight|open-insight · 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係。 建立 2026/11/15 · 更新 2026/11/28 來自 4 個片刻|117|相符||
|163|insight|SUMMARY · 這份理解是怎麼來的？ 來自 4 個片刻與 1 份先前的理解|117|相符||
|164|insight|c W11retained|117|相符||
|165|insight|SUMMARY · 調整這份理解|117|相符||
|166|insight|c W11edit|117|相符||
|167|insight|toggle-insight · 先放一放|117|相符||
|168|insight|c W9paused|117|相符||
|169|home|r|51|相符||
|170|insights|nav-insights · 我的理解|62|相符||
|171|insight|open-insight · 面對主管時，我不容易說出需求 › 我目前覺得，不說出口有一部分是在避免被否定。面對主管時比較明顯，但不一定適用於所有關係。 建立 2026/11/15 · 更新 2026/11/28 來自 4 個片刻|125|相符||
|172|insight|SUMMARY · 調整這份理解|125|相符||
|173|delete-insight|delete-insight · 刪除這份理解|28|五寬相符|[原件](frames/delete-insight-html.png) · [元件](frames/delete-insight-view.png)|
|174|delete-insight|c W11u|28|相符||
|175|insights|confirm-delete · 確認刪除這份理解|54|相符||
|176|insights|c W11done|54|相符||
|177|entry|open-moment|71|相符||
|178|edit-moment|edit-moment|29|五寬相符|[原件](frames/edit-moment-html.png) · [元件](frames/edit-moment-view.png)|
|179|entry|cancel-moment-edit|71|相符||
|180|review-select|start-review|146|相符||
|181|observation|observe-selected|56|相符||
|182|question|explore|50|相符||
|183|question|fill-example|50|相符||
|184|answer-saved|save-answer|64|相符||
|185|response|followup|43|相符||
|186|meaning|write-understanding|53|相符||
|187|meaning|fill-example|53|相符||
|188|insight|save-understanding|93|相符||
|189|review-reading|back|81|五寬相符|[原件](frames/review-reading-html.png) · [元件](frames/review-reading-view.png)|
|190|settings-hub|settings|32|相符||
|191|appearance|appearance|74|相符||
|192|appearance|huninn · sky|74|相符||
|193|appearance|huninn · dawn|74|相符||
|194|appearance|huninn · peach|74|相符||
|195|appearance|huninn · white|74|相符||
|196|appearance|huninn · black|74|相符||
|197|appearance|huninn · gray|74|相符||
|198|appearance|noto · sky|74|相符||
|199|appearance|noto · dawn|74|相符||
|200|appearance|noto · peach|74|相符||
|201|appearance|noto · white|74|相符||
|202|appearance|noto · black|74|相符||
|203|appearance|noto · gray|74|相符||
|204|appearance|wenkai · sky|74|相符||
|205|appearance|wenkai · dawn|74|相符||
|206|appearance|wenkai · peach|74|相符||
|207|appearance|wenkai · white|74|相符||
|208|appearance|wenkai · black|74|相符||
|209|appearance|wenkai · gray|74|相符||
