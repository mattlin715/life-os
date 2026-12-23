# 操作分派與走讀索引

依原件 switch 的順序列出 71 種具名操作。數字指 [主走讀](STEPS.md)，補字指 [補充走讀](extra-steps.json)。所有編號都指按原件後的畫面比對。實際原生行為見 [驗證結果](README.md)。動態控制與共用入口另列於表後。

|操作|原件行號|畫面步驟|實作範圍|
|---|---:|---|---|
|list-apply|[630](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L630)|116, 119, 138, 141|見頁面分歧|
|list-clear|[631](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L631)|補93|見頁面分歧|
|list-more|[632](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L632)|112, 133|見頁面分歧|
|settings|[633](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L633)|94, 190, 補43|見頁面分歧|
|review-settings|[634](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L634)|95, 補44|見頁面分歧|
|appearance|[635](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L635)|98, 103, 191|見頁面分歧|
|save-appearance|[636](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L636)|105|見頁面分歧|
|cancel-appearance|[637](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L637)|102|見頁面分歧|
|save-settings|[638](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L638)|補45|見頁面分歧|
|cancel-settings|[639](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L639)|97|見頁面分歧|
|dismiss-notice|[640](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L640)|補4|見頁面分歧|
|dismiss-discard|[641](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L641)|補9|見頁面分歧|
|clear-find|[642](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L642)|補99|見頁面分歧|
|apply-range|[643](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L643)|補97|見頁面分歧|
|more-moments|[644](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L644)|補95|見頁面分歧|
|view-selected|[645](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L645)|補50, 補51|見頁面分歧|
|open-source|[646](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L646)|25|見頁面分歧|
|toggle-moment-skip|[647](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L647)|126|見頁面分歧|
|relation-next|[648](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|—|原件無可點入口|
|relation-back|[649](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L649)|—|原件無可點入口|
|pause|[650](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L650)|11, 44, 82, 補3, 補39, 補48, 補69|見頁面分歧|
|new-moment|[651](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L651)|3, 45, 補1|見頁面分歧|
|resume-composer|[652](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L652)|補5|見頁面分歧|
|discard-composer|[653](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L653)|47, 補6, 補8|見頁面分歧|
|discard-thought|[654](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L654)|補35, 補41|見頁面分歧|
|undo-discard|[659](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L659)|補7, 補42|見頁面分歧|
|save-moment|[660](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L660)|6, 34, 補78|見頁面分歧|
|open-moment|[667](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L667)|122, 153, 177, 補10, 補16, 補36, 補46, 補81|見頁面分歧|
|toggle-record|[668](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L668)|補82|見頁面分歧|
|edit-moment|[669](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L669)|178, 補11|見頁面分歧|
|save-moment-edit|[670](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L670)|補12|見頁面分歧|
|cancel-moment-edit|[671](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L671)|179|見頁面分歧|
|resume|[672](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L672)|13, 補40|見頁面分歧|
|single-start|[673](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L673)|補17|單片刻，有離線走讀|
|entry-write|[674](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L674)|補37|見頁面分歧|
|daily-question|[675](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L675)|8|單片刻，有離線走讀|
|start-review|[676](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L676)|50, 57, 71, 79, 85, 180, 補94|見頁面分歧|
|resume-selection|[677](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L677)|補49|見頁面分歧|
|observe-selected|[678](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L678)|54, 60, 72, 80, 86, 181, 補58|目前僅本機|
|explore|[685](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L685)|62, 182, 補59|觀察入口待 13A 與 11B|
|disagree|[686](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L686)|74, 87|觀察入口待 13A 與 11B|
|save-answer|[687](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L687)|15, 65, 76, 89, 184, 補28|單片刻，有離線走讀|
|followup|[688](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|90, 185|單片刻授權路徑，真實模型未驗|
|write-understanding|[689](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L689)|16, 66, 186, 補29|見頁面分歧|
|draft-example|[690](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L690)|補30, 補32|單片刻授權路徑，真實模型未驗|
|dismiss-draft|[691](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L691)|補31|單片刻授權路徑，真實模型未驗|
|apply-draft|[692](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L692)|補33|單片刻授權路徑，真實模型未驗|
|undo-draft|[693](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L693)|補34|單片刻授權路徑，真實模型未驗|
|save-understanding|[694](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L694)|19, 68, 188|見頁面分歧|
|open-insight|[695](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L695)|143, 162, 171, 補53, 補61, 補75, 補85|見頁面分歧|
|open-reference|[696](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L696)|補88|原件有資料，工程版缺跨理解記錄|
|locate-insight|[699](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L699)|補83|見頁面分歧|
|open-reading-insight|[702](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L702)|—|原件無可點入口|
|edit-understanding|[703](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L703)|補55|見頁面分歧|
|cancel-edit|[706](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L706)|補56|見頁面分歧|
|later-moment|[707](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L707)|29, 32, 補76|見頁面分歧|
|link-insight|[710](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L710)|補47|見頁面分歧|
|continue-linked-review|[711](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L711)|補80|見頁面分歧|
|review-insight|[712](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L712)|補57|見頁面分歧|
|action-edit|[716](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L716)|145, 補62|見頁面分歧|
|resume-action|[717](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L717)|補70|見頁面分歧|
|save-action|[718](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L718)|148, 補71|見頁面分歧|
|remove-action|[719](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L719)|150, 補72|見頁面分歧|
|undo-action|[720](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L720)|補73|見頁面分歧|
|toggle-insight|[721](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L721)|167|見頁面分歧|
|delete-insight|[722](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L722)|173|見頁面分歧|
|delete-moment|[723](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L723)|156, 補14|見頁面分歧|
|cancel-delete-item|[724](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L724)|補15|見頁面分歧|
|confirm-delete|[725](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L725)|175|見頁面分歧|
|confirm-delete-moment|[726](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L726)|159|見頁面分歧|
|fill-example|[727](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L727)|183, 187, 補2, 補38, 補77|僅原件示例|

## 其他入口

|操作|畫面步驟|
|---|---|
|nav-home|129|
|nav-library|110, 補90|
|nav-insights|131, 161, 170, 補52, 補60, 補74, 補84|
|back|27, 31, 107, 189, 補79|
|angle-0|補19|
|angle-1|補21|
|angle-2|補23|
|angle-3|補25|
|angle-4|補27|
|try-0|補64|
|try-1|補66|
|try-2|補68|

原件 581–616 行還有輸入、輸入法、切換、選單、展開與勾選等事件。逐條條件見 [索引](BRANCHES.md)，各自的使用情境見 [使用情境](CASES.md)。

## 補充走讀

|編號|操作|畫面|元素|結果|
|---:|---|---|---:|---|
|補1|new-moment|compose|44|相符|
|補2|fill-example|compose|44|相符|
|補3|pause|home|56|相符|
|補4|dismiss-notice|home|56|相符|
|補5|resume-composer|compose|44|相符|
|補6|discard-composer|home|56|相符|
|補7|undo-discard|home|56|相符|
|補8|discard-composer|home|56|相符|
|補9|dismiss-discard|home|51|相符|
|補10|open-moment|entry|71|相符|
|補11|edit-moment|edit-moment|29|相符|
|補12|save-moment-edit|entry|71|相符|
|補13|SUMMARY · 管理這個片刻|entry|71|相符|
|補14|delete-moment|delete-moment|31|相符|
|補15|cancel-delete-item|entry|71|相符|
|補16|open-moment|entry|71|相符|
|補17|single-start|question|50|相符|
|補18|SUMMARY · 還沒頭緒？看看幾個可能的想法|question|50|相符|
|補19|angle-0|question|50|相符|
|補20|SUMMARY · 還沒頭緒？看看幾個可能的想法|question|50|相符|
|補21|angle-1|question|50|相符|
|補22|SUMMARY · 還沒頭緒？看看幾個可能的想法|question|50|相符|
|補23|angle-2|question|50|相符|
|補24|SUMMARY · 還沒頭緒？看看幾個可能的想法|question|50|相符|
|補25|angle-3|question|50|相符|
|補26|SUMMARY · 還沒頭緒？看看幾個可能的想法|question|50|相符|
|補27|angle-4|question|50|相符|
|補28|save-answer|answer-saved|53|相符|
|補29|write-understanding|meaning|53|相符|
|補30|draft-example|meaning|60|相符|
|補31|dismiss-draft|meaning|53|相符|
|補32|draft-example|meaning|60|相符|
|補33|apply-draft|meaning|54|相符|
|補34|undo-draft|meaning|53|相符|
|補35|discard-thought|home|56|相符|
|補36|open-moment|entry|71|相符|
|補37|entry-write|meaning|48|相符|
|補38|fill-example|meaning|48|相符|
|補39|pause|home|60|相符|
|補40|resume|meaning|48|相符|
|補41|discard-thought|home|56|相符|
|補42|undo-discard|home|60|相符|
|補43|settings|settings-hub|32|相符|
|補44|review-settings|settings|39|相符|
|補45|save-settings|settings-hub|32|相符|
|補46|open-moment|entry|71|相符|
|補47|link-insight|review-select|137|相符|
|補48|pause|home|52|相符|
|補49|resume-selection|review-select|137|相符|
|補50|view-selected|review-select|88|相符|
|補51|view-selected|review-select|137|相符|
|補52|nav-insights|insights|62|相符|
|補53|open-insight|insight|125|相符|
|補54|SUMMARY · 調整這份理解|insight|125|相符|
|補55|edit-understanding|meaning|48|相符|
|補56|cancel-edit|insight|125|相符|
|補57|review-insight|review-select|162|相符|
|補58|observe-selected|observation|60|相符|
|補59|explore|question|50|相符|
|補60|nav-insights|insights|62|相符|
|補61|open-insight|insight|125|相符|
|補62|action-edit|action-edit|45|相符|
|補63|SUMMARY · 看看幾個小嘗試|action-edit|45|相符|
|補64|try-0|action-edit|45|相符|
|補65|SUMMARY · 看看幾個小嘗試|action-edit|45|相符|
|補66|try-1|action-edit|45|相符|
|補67|SUMMARY · 看看幾個小嘗試|action-edit|45|相符|
|補68|try-2|action-edit|45|相符|
|補69|pause|home|52|相符|
|補70|resume-action|action-edit|45|相符|
|補71|save-action|insight|131|相符|
|補72|remove-action|insight|126|相符|
|補73|undo-action|insight|131|相符|
|補74|nav-insights|insights|62|相符|
|補75|open-insight|insight|125|相符|
|補76|later-moment|compose|45|相符|
|補77|fill-example|compose|45|相符|
|補78|save-moment|review-select|162|相符|
|補79|back|entry|67|相符|
|補80|continue-linked-review|review-select|162|相符|
|補81|open-moment|entry|71|相符|
|補82|toggle-record|entry|131|相符|
|補83|locate-insight|entry|131|相符|
|補84|nav-insights|insights|62|相符|
|補85|open-insight|insight|125|相符|
|補86|SUMMARY · 這份理解是怎麼來的？
來自 4 個片刻與 1 份先前的理解|insight|125|相符|
|補87|SUMMARY · 11/28 · 示例 · 一起看了 4 個片刻、1 份先前的理解|insight|125|相符|
|補88|open-reference|insight|55|相符|
|補89|story-e|home|52|相符|
|補90|nav-library|library|114|相符|
|補91|SUMMARY · list-find-moments|library|114|相符|
|補92|list-search|library|51|相符|
|補93|list-clear|library|114|相符|
|補94|start-review|review-select|327|相符|
|補95|more-moments|review-select|417|相符|
|補96|SUMMARY · 找片刻 · 搜尋與日期|review-select|417|相符|
|補97|apply-range|review-select|327|相符|
|補98|search|review-select|239|相符|
|補99|clear-find|review-select|327|相符|
