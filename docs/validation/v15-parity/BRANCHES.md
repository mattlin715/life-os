# v15 HTML 條件逐筆索引

以原件行、欄連回完整語句。短路運算的右式只在左側滿足運算子條件時執行。集合列列出每筆資料的判準。這是靜態清查，不能推算動態覆蓋率。完整條件與兩側原文見 [JSON](branches.json)。

|原件|位置|類別|判斷式|
|---|---|---|---|
|[214 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L214)|初始化|短路 ??|v|
|[224 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L224)|初始化|二選一|['a','b','c','d','e'].includes(window.openai?.widgetState?.modelContent?.scenario)|
|[224 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L224)|初始化|可選存取|window.openai?.widgetState?.modelContent|
|[224 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L224)|初始化|可選存取|window.openai?.widgetState|
|[224 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L224)|初始化|可選存取|window.openai|
|[237 · 32](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L237)|appearance|二選一|S().page==='appearance'&amp;&amp;S().appearanceDraft|
|[237 · 32](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L237)|appearance|短路 &amp;&amp;|S().page==='appearance'|
|[238 · 53](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|短路 &#124;&#124;|palettes[a.theme]|
|[238 · 87](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|短路 &#124;&#124;|fonts[a.font]|
|[238 · 401](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|二選一|p.scheme==='dark'|
|[238 · 477](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|二選一|p.scheme==='dark'|
|[238 · 600](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|判斷|!fontStates[a.font]|
|[238 · 742](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L238)|applyAppearance|二選一|faces.length|
|[239 · 81](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L239)|updateFontStatus|判斷|node|
|[239 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L239)|updateFontStatus|二選一|fontStates[a.font]==='ready'|
|[239 · 166](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L239)|updateFontStatus|二選一|fontStates[a.font]==='fallback'|
|[240 · 270](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L240)|appearancePage|二選一|a.theme===key|
|[240 · 627](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L240)|appearancePage|二選一|a.font===key|
|[244 · 78](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L244)|fresh|二選一|i===2|
|[244 · 87](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L244)|fresh|二選一|i&lt;4|
|[244 · 126](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L244)|fresh|二選一|i%2|
|[245 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L245)|fresh|二選一|['d','e'].includes(key)|
|[246 · 38](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L246)|fresh|二選一|key==='b'|
|[252 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L252)|fresh|判斷|key==='e'|
|[253 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L253)|fresh|集合 find|m=&gt;m.title==='忘了買牛奶'|
|[254 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L254)|fresh|集合 find|m=&gt;m.title==='回家路上的天空'|
|[262 · 15](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L262)|初始化|短路 &#124;&#124;|stores[scenario]|
|[263 · 15](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L263)|初始化|集合 find|x=&gt;x.id===S().explorationId|
|[264 · 15](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L264)|初始化|集合 find|x=&gt;x.id===S().insightId|
|[265 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L265)|初始化|集合 find|x=&gt;x.id===key|
|[266 · 122](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L266)|初始化|二選一|primary|
|[266 · 147](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L266)|初始化|二選一|disabled|
|[270 · 44](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L270)|初始化|二選一|key|
|[271 · 107](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L271)|初始化|二選一|large|
|[272 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L272)|remember|判斷|window.openai?.setWidgetState|
|[272 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L272)|remember|可選存取|window.openai|
|[273 · 66](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|可選存取|event.detail?.globals?.widgetState?.modelContent|
|[273 · 66](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|可選存取|event.detail?.globals?.widgetState|
|[273 · 66](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|可選存取|event.detail?.globals|
|[273 · 66](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|可選存取|event.detail|
|[273 · 125](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|判斷|['a','b','c','d','e'].includes(key)&amp;&amp;key!==scenario|
|[273 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L273)|'openai:set_globals'|短路 &amp;&amp;|['a','b','c','d','e'].includes(key)|
|[276 · 163](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L276)|routeSnapshot|集合 filter|i=&gt;i&gt;=0|
|[276 · 214](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L276)|routeSnapshot|二選一|d.open|
|[277 · 132](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L277)|restoreRoute|判斷|route.detailsOpen|
|[277 · 255](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L277)|restoreRoute|判斷|route.returnAnchor|
|[277 · 343](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L277)|restoreRoute|可選存取|button|
|[277 · 384](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L277)|restoreRoute|可選存取|button|
|[277 · 444](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L277)|restoreRoute|短路 &#124;&#124;|route.returnY|
|[280 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L280)|nav|判斷|page!==st.page|
|[280 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L280)|nav|短路 &#124;&#124;|st.renderedRoute|
|[282 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L282)|nav|判斷|flowPages.includes(page)&amp;&amp;E()|
|[282 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L282)|nav|短路 &amp;&amp;|flowPages.includes(page)|
|[286 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L286)|makeExploration|集合 filter|Boolean|
|[287 · 65](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|二選一|type==='edit'|
|[287 · 79](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|target?.id|
|[287 · 79](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|可選存取|target|
|[287 · 106](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|二選一|target|
|[287 · 206](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|二選一|type==='review'|
|[287 · 222](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|sources.map(m=&gt;m.title).slice(0,2).join('、')|
|[287 · 277](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|sources[0]?.title&#124;&#124;target?.title|
|[287 · 277](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|sources[0]?.title|
|[287 · 277](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|可選存取|sources[0]|
|[287 · 296](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|可選存取|target|
|[287 · 441](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|target?.title|
|[287 · 441](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|可選存取|target|
|[287 · 468](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|短路 &#124;&#124;|target?.assisted|
|[287 · 468](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L287)|makeExploration|可選存取|target|
|[290 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L290)|sourceView|判斷|m.deleted|
|[292 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L292)|referenceView|判斷|i.deleted|
|[293 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L293)|referenceView|集合 some|x=&gt;x.id===i.id|
|[293 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L293)|referenceView|短路 &amp;&amp;|S().page==='insight'|
|[293 · 107](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L293)|referenceView|短路 &amp;&amp;|found|
|[294 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L294)|referenceView|二選一|self|
|[294 · 57](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L294)|referenceView|二選一|!found|
|[295 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L295)|referenceView|二選一|canJump|
|[295 · 260](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L295)|referenceView|二選一|canJump|
|[297 · 170](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L297)|discardButton|二選一|kind==='composer'|
|[298 · 54](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|判斷|!u|
|[298 · 67](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|判斷|u.kind==='composer'|
|[298 · 91](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|判斷|st.composer.text&#124;&#124;st.composer.title|
|[298 · 94](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|短路 &#124;&#124;|st.composer.text|
|[298 · 222](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|判斷|!st.explorations.some(e=&gt;e.id===u.value.id)|
|[298 · 226](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L298)|undoDiscard|集合 some|e=&gt;e.id===u.value.id|
|[300 · 32](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L300)|originKey|短路 &#124;&#124;|o.explorationId|
|[302 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|二選一|kind==='moment'|
|[302 · 66](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|集合 filter|e=&gt;!e.savedInsight&amp;&amp;((e[field]&#124;&#124;[]).some(x=&gt;x.id===key)&#124;&#124;(kind==='insight'&amp;&amp;e.targetId===key))|
|[302 · 92](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|短路 &amp;&amp;|!e.savedInsight|
|[302 · 110](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|短路 &#124;&#124;|(e[field]&#124;&#124;[]).some(x=&gt;x.id===key)|
|[302 · 110](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|集合 some|x=&gt;x.id===key|
|[302 · 111](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|短路 &#124;&#124;|e[field]|
|[302 · 147](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L302)|deletePlan|短路 &amp;&amp;|kind==='insight'|
|[303 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|二選一|kind==='insight'|
|[303 · 35](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|集合 find|i=&gt;i.id===key|
|[303 · 79](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|集合 filter|i=&gt;i.id!==key|
|[303 · 120](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|二選一|target|
|[303 · 127](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|集合 filter|o=&gt;others.some(i=&gt;i.origins.some(x=&gt;originKey(x)===originKey(o)))|
|[303 · 152](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|集合 some|i=&gt;i.origins.some(x=&gt;originKey(x)===originKey(o))|
|[303 · 167](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L303)|deletePlan|集合 some|x=&gt;originKey(x)===originKey(o)|
|[304 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L304)|deletePlan|集合 filter|i=&gt;i.id!==key&amp;&amp;i.origins.some(o=&gt;(o[field]&#124;&#124;[]).some(x=&gt;x.id===key))|
|[304 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L304)|deletePlan|短路 &amp;&amp;|i.id!==key|
|[304 · 53](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L304)|deletePlan|集合 some|o=&gt;(o[field]&#124;&#124;[]).some(x=&gt;x.id===key)|
|[304 · 71](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L304)|deletePlan|集合 some|x=&gt;x.id===key|
|[304 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L304)|deletePlan|短路 &#124;&#124;|o[field]|
|[305 · 73](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L305)|deletePlan|二選一|target|
|[308 · 25](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L308)|deletePage|二選一|kind==='moment'|
|[308 · 60](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L308)|deletePage|集合 find|i=&gt;i.id===st.deleteTarget|
|[308 · 104](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L308)|deletePage|判斷|!target|
|[309 · 48](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L309)|deletePage|二選一|kind==='moment'|
|[310 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L310)|deletePage|二選一|kind==='moment'|
|[310 · 241](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L310)|deletePage|二選一|plan.shared|
|[311 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L311)|deletePage|二選一|plan.pending.length|
|[312 · 22](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L312)|deletePage|二選一|plan.related.length|
|[313 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L313)|deletePage|二選一|kind==='moment'|
|[313 · 231](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L313)|deletePage|二選一|kind==='moment'|
|[313 · 288](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L313)|deletePage|二選一|kind==='moment'|
|[315 · 44](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|判斷|!value&#124;&#124;typeof value!=='object'|
|[315 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|短路 &#124;&#124;|!value|
|[315 · 148](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|判斷|prop===field&amp;&amp;Array.isArray(child)|
|[315 · 151](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|短路 &amp;&amp;|prop===field|
|[315 · 211](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|二選一|x?.id===key|
|[315 · 211](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|可選存取|x|
|[315 · 250](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L315)|scrubSnapshots|二選一|field==='sources'|
|[316 · 54](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|判斷|kind==='moment'|
|[316 · 94](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 95](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.temporarySkipped|
|[316 · 156](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 157](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.manualMoments|
|[316 · 212](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.relatedGroups|
|[316 · 249](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 294](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 295](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.manualIdeas|
|[316 · 353](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 354](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.temporaryHidden|
|[316 · 412](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[316 · 413](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.reviewRoots|
|[316 · 459](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.relatedGroups|
|[316 · 500](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|短路 &#124;&#124;|st.relatedGroups|
|[316 · 537](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L316)|clearSelectionItem|集合 filter|k=&gt;k!==key|
|[318 · 70](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L318)|finishDelete|二選一|kind==='moment'|
|[319 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L319)|finishDelete|判斷|kind==='moment'&amp;&amp;!M(key)&#124;&#124;kind==='insight'&amp;&amp;!st.insights.some(i=&gt;i.id===key)|
|[319 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L319)|finishDelete|短路 &#124;&#124;|kind==='moment'&amp;&amp;!M(key)|
|[319 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L319)|finishDelete|短路 &amp;&amp;|kind==='moment'|
|[319 · 34](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L319)|finishDelete|短路 &amp;&amp;|kind==='insight'|
|[319 · 53](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L319)|finishDelete|集合 some|i=&gt;i.id===key|
|[320 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L320)|finishDelete|集合 filter|e=&gt;!plan.pending.includes(e.id)|
|[321 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L321)|finishDelete|判斷|kind==='moment'|
|[322 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L322)|finishDelete|集合 filter|m=&gt;m.id!==key|
|[323 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L323)|finishDelete|集合 filter|e=&gt;e.sources.some(m=&gt;m.id===key)|
|[323 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L323)|finishDelete|集合 some|m=&gt;m.id===key|
|[325 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L325)|finishDelete|集合 filter|i=&gt;i.id!==key|
|[326 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|集合 filter|e=&gt;{if(e.savedInsight!==key&amp;&amp;e.targetId!==key)return true;const survivor=st.insights.find(i=&gt;i.origins.some(o=&gt;originKey(o)===e.id));if(survivor){e.savedInsight=survivor.id;e.targetId=survivor.id;return true;}return false;}|
|[326 · 50](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|判斷|e.savedInsight!==key&amp;&amp;e.targetId!==key|
|[326 · 53](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|短路 &amp;&amp;|e.savedInsight!==key|
|[326 · 119](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|集合 find|i=&gt;i.origins.some(o=&gt;originKey(o)===e.id)|
|[326 · 139](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|集合 some|o=&gt;originKey(o)===e.id|
|[326 · 179](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L326)|finishDelete|判斷|survivor|
|[327 · 35](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L327)|finishDelete|判斷|e.modeDrafts|
|[328 · 30](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L328)|finishDelete|判斷|m.linkedInsightId===key|
|[329 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L329)|finishDelete|判斷|st.composer.linked===key|
|[330 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L330)|finishDelete|判斷|st.discarded?.kind==='composer'&amp;&amp;st.discarded.value.linked===key|
|[330 · 10](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L330)|finishDelete|短路 &amp;&amp;|st.discarded?.kind==='composer'|
|[330 · 10](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L330)|finishDelete|可選存取|st.discarded|
|[331 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L331)|finishDelete|判斷|st.actionTargetId===key|
|[331 · 77](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L331)|finishDelete|判斷|st.undoAction?.insightId===key|
|[331 · 80](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L331)|finishDelete|可選存取|st.undoAction|
|[333 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|判斷|st.discarded?.kind==='thought'&amp;&amp;((st.discarded.value[field]&#124;&#124;[]).some(x=&gt;x.id===key)&#124;&#124;st.discarded.value.targetId===key)|
|[333 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|短路 &amp;&amp;|st.discarded?.kind==='thought'|
|[333 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|可選存取|st.discarded|
|[333 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|短路 &#124;&#124;|(st.discarded.value[field]&#124;&#124;[]).some(x=&gt;x.id===key)|
|[333 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|集合 some|x=&gt;x.id===key|
|[333 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L333)|finishDelete|短路 &#124;&#124;|st.discarded.value[field]|
|[334 · 300](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L334)|finishDelete|二選一|kind==='moment'|
|[334 · 347](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L334)|finishDelete|二選一|kind==='moment'|
|[337 · 29](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L337)|dateOf|短路 &#124;&#124;|m.iso|
|[338 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L338)|inRange|短路 &amp;&amp;|day&gt;=range.from|
|[340 · 25](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L340)|validDate|判斷|!/^\d{4}-\d{2}-\d{2}$/.test(s&#124;&#124;'')|
|[340 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L340)|validDate|短路 &#124;&#124;|s|
|[340 · 119](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L340)|validDate|短路 &amp;&amp;|!Number.isNaN(+date)|
|[341 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L341)|validRange|短路 &amp;&amp;|r&amp;&amp;validDate(r.from)&amp;&amp;validDate(r.to)&amp;&amp;r.from&lt;=r.to|
|[341 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L341)|validRange|短路 &amp;&amp;|r&amp;&amp;validDate(r.from)&amp;&amp;validDate(r.to)|
|[341 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L341)|validRange|短路 &amp;&amp;|r&amp;&amp;validDate(r.from)|
|[341 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L341)|validRange|短路 &amp;&amp;|r|
|[342 · 149](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|集合 filter|k=&gt;M(k)?.skipReview|
|[342 · 169](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|可選存取|M(k)|
|[342 · 369](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|集合 filter|k=&gt;st.insights.some(i=&gt;i.id===k&amp;&amp;i.paused)|
|[342 · 390](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|集合 some|i=&gt;i.id===k&amp;&amp;i.paused|
|[342 · 410](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|短路 &amp;&amp;|i.id===k|
|[342 · 627](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|二選一|st.page==='entry'|
|[342 · 698](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L342)|startReview|短路 &#124;&#124;|range|
|[343 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L343)|selectableMoment|短路 &#124;&#124;|!m.skipReview|
|[343 · 55](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L343)|selectableMoment|短路 &#124;&#124;|S().temporarySkipped|
|[344 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L344)|selectableIdea|短路 &#124;&#124;|!i.paused|
|[344 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L344)|selectableIdea|短路 &#124;&#124;|S().temporaryHidden|
|[345 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L345)|hiddenControl|二選一|S().showHidden|
|[346 · 103](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L346)|insightManagement|二選一|i.paused|
|[346 · 155](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L346)|insightManagement|二選一|i.paused|
|[347 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|集合 find|x=&gt;x.id===key|
|[347 · 74](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|集合 sort|(a,b)=&gt;(b.order&#124;&#124;0)-(a.order&#124;&#124;0)|
|[347 · 74](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|可選存取|i|
|[347 · 106](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &#124;&#124;|b.order|
|[347 · 119](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &#124;&#124;|a.order|
|[347 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|集合 filter|k=&gt;M(k)&amp;&amp;!M(k).skipReview|
|[347 · 158](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &#124;&#124;|o?.sources|
|[347 · 158](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|可選存取|o|
|[347 · 199](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &amp;&amp;|M(k)|
|[347 · 225](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|集合 filter|k=&gt;k!==key&amp;&amp;S().insights.some(i=&gt;i.id===k&amp;&amp;!i.paused)|
|[347 · 238](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &#124;&#124;|o?.bases|
|[347 · 238](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|可選存取|o|
|[347 · 277](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &amp;&amp;|k!==key|
|[347 · 286](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|集合 some|i=&gt;i.id===k&amp;&amp;!i.paused|
|[347 · 307](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L347)|directRelated|短路 &amp;&amp;|i.id===k|
|[348 · 62](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|短路 &#124;&#124;|st.relatedGroups|
|[348 · 96](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|集合 filter|k=&gt;M(k)&amp;&amp;selectableMoment(M(k))|
|[348 · 113](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|短路 &#124;&#124;|st.manualMoments|
|[348 · 174](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|短路 &amp;&amp;|M(k)|
|[348 · 224](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|集合 filter|k=&gt;st.insights.some(i=&gt;i.id===k&amp;&amp;selectableIdea(i))|
|[348 · 241](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|短路 &#124;&#124;|st.manualIdeas|
|[348 · 300](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|集合 some|i=&gt;i.id===k&amp;&amp;selectableIdea(i)|
|[348 · 320](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L348)|syncSelection|短路 &amp;&amp;|i.id===k|
|[349 · 60](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|二選一|kind==='m'|
|[349 · 101](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|判斷|kind==='m'&amp;&amp;M(key)?.skipReview|
|[349 · 104](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &amp;&amp;|kind==='m'|
|[349 · 116](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|可選存取|M(key)|
|[349 · 156](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|二選一|checked|
|[349 · 181](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &#124;&#124;|st.temporarySkipped|
|[349 · 213](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 filter|k=&gt;k!==key|
|[349 · 214](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &#124;&#124;|st.temporarySkipped|
|[349 · 259](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|判斷|kind==='i'&amp;&amp;st.insights.some(i=&gt;i.id===key&amp;&amp;i.paused)|
|[349 · 262](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &amp;&amp;|kind==='i'|
|[349 · 274](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 some|i=&gt;i.id===key&amp;&amp;i.paused|
|[349 · 294](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &amp;&amp;|i.id===key|
|[349 · 336](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|二選一|checked|
|[349 · 361](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &#124;&#124;|st.temporaryHidden|
|[349 · 392](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 filter|k=&gt;k!==key|
|[349 · 393](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|短路 &#124;&#124;|st.temporaryHidden|
|[349 · 448](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|二選一|checked|
|[349 · 490](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 filter|k=&gt;k!==key|
|[349 · 520](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|判斷|!checked|
|[349 · 583](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 filter|k=&gt;k!==key|
|[349 · 611](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|判斷|kind==='i'|
|[349 · 626](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|判斷|checked|
|[349 · 710](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L349)|chooseOne|集合 filter|k=&gt;k!==key|
|[350 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L350)|relatedLabel|集合 some|root=&gt;directRelated(root)[kind].includes(key)|
|[350 · 43](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L350)|relatedLabel|短路 &#124;&#124;|S().reviewRoots|
|[351 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L351)|bulkChoices|集合 filter|k=&gt;st.selectedInsights.includes(k)|
|[351 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L351)|bulkChoices|短路 &#124;&#124;|st.reviewRoots|
|[351 · 126](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L351)|bulkChoices|集合 find|x=&gt;x.id===k|
|[351 · 296](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L351)|bulkChoices|二選一|!n|
|[352 · 169](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|集合 filter|k=&gt;st.selected.includes(k)|
|[352 · 215](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|集合 filter|k=&gt;st.selectedInsights.includes(k)|
|[352 · 325](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|短路 &amp;&amp;|active&amp;&amp;total&gt;0|
|[352 · 325](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|短路 &amp;&amp;|active|
|[352 · 374](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|短路 &amp;&amp;|count&gt;0|
|[352 · 428](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|二選一|box.indeterminate|
|[352 · 551](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|二選一|count===total&amp;&amp;total|
|[352 · 551](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|短路 &amp;&amp;|count===total|
|[352 · 578](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L352)|updateBulkStates|二選一|count|
|[353 · 61](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L353)|bulkSection|二選一|choices|
|[354 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L354)|startTimeReview|集合 filter|m=&gt;inRange(m,range)&amp;&amp;!m.skipReview|
|[354 · 91](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L354)|startTimeReview|短路 &amp;&amp;|inRange(m,range)|
|[355 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|集合 sort|(a,b)=&gt;(b.iso&#124;&#124;'').localeCompare(a.iso&#124;&#124;'')&#124;&#124;(b.date.match(/\d{2}:\d{2}/)?.[0]&#124;&#124;'').localeCompare(a.date.match(/\d{2}:\d{2}/)?.[0]&#124;&#124;'')|
|[355 · 62](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|短路 &#124;&#124;|(b.iso&#124;&#124;'').localeCompare(a.iso&#124;&#124;'')|
|[355 · 63](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|短路 &#124;&#124;|b.iso|
|[355 · 88](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|短路 &#124;&#124;|a.iso|
|[355 · 101](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|短路 &#124;&#124;|b.date.match(/\d{2}:\d{2}/)?.[0]|
|[355 · 101](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|可選存取|b.date.match(/\d{2}:\d{2}/)|
|[355 · 153](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|短路 &#124;&#124;|a.date.match(/\d{2}:\d{2}/)?.[0]|
|[355 · 153](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L355)|sortMoments|可選存取|a.date.match(/\d{2}:\d{2}/)|
|[356 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L356)|listFilter|短路 ??=|st.listFilters|
|[356 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L356)|listFilter|短路 ??=|st.listFilters[kind]|
|[357 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L357)|displayListDate|二選一|validDate(date)|
|[358 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &amp;&amp;|(!f.draftFrom&#124;&#124;validDate(f.draftFrom)&amp;&amp;f.draftFrom&lt;=storyToday)&amp;&amp;(!f.draftTo&#124;&#124;validDate(f.draftTo)&amp;&amp;f.draftTo&lt;=storyToday)|
|[358 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &amp;&amp;|(!f.draftFrom&#124;&#124;validDate(f.draftFrom)&amp;&amp;f.draftFrom&lt;=storyToday)|
|[358 · 38](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &#124;&#124;|!f.draftFrom|
|[358 · 52](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &amp;&amp;|validDate(f.draftFrom)|
|[358 · 103](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &#124;&#124;|!f.draftTo|
|[358 · 115](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &amp;&amp;|validDate(f.draftTo)|
|[358 · 162](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &#124;&#124;|!f.draftFrom&#124;&#124;!f.draftTo|
|[358 · 162](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L358)|validListRange|短路 &#124;&#124;|!f.draftFrom|
|[360 · 93](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L360)|listMatches|二選一|kind==='moments'|
|[360 · 135](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L360)|listMatches|集合 sort|(a,b)=&gt;b.sequence-a.sequence|
|[361 · 12](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|集合 filter|item=&gt;{const date=kind==='moments'?item.iso:item[f.basis==='created'?'createdIso':'updatedIso'];return (!query&#124;&#124;(item.title+' '+item.text).normalize('NFKC').toLocaleLowerCase().includes(query))&amp;&amp;(!(f.from&#124;&#124;f.to)&#124;&#124;validDate(date)&amp;&amp;(!f.from&#124;&#124;date&gt;=f.from)&amp;&amp;(!f.to&#124;&#124;date&lt;=f.to));}|
|[361 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|二選一|kind==='moments'|
|[361 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|二選一|f.basis==='created'|
|[361 · 126](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &amp;&amp;|(!query&#124;&#124;(item.title+' '+item.text).normalize('NFKC').toLocaleLowerCase().includes(query))|
|[361 · 127](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &#124;&#124;|!query|
|[361 · 219](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &#124;&#124;|!(f.from&#124;&#124;f.to)|
|[361 · 221](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &#124;&#124;|f.from|
|[361 · 236](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &amp;&amp;|validDate(date)&amp;&amp;(!f.from&#124;&#124;date&gt;=f.from)|
|[361 · 236](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &amp;&amp;|validDate(date)|
|[361 · 254](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &#124;&#124;|!f.from|
|[361 · 279](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L361)|listMatches|短路 &#124;&#124;|!f.to|
|[364 · 35](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L364)|listFinder|二選一|kind==='moments'|
|[364 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L364)|listFinder|二選一|kind==='moments'|
|[364 · 92](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L364)|listFinder|二選一|f.basis==='created'|
|[364 · 140](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L364)|listFinder|短路 &#124;&#124;|f.from|
|[364 · 161](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L364)|listFinder|短路 &#124;&#124;|!!f.query.trim()|
|[365 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L365)|listFinder|集合 filter|Boolean|
|[365 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L365)|listFinder|二選一|f.query.trim()|
|[365 · 67](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L365)|listFinder|二選一|hasDates|
|[365 · 89](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L365)|listFinder|二選一|f.from|
|[365 · 135](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L365)|listFinder|二選一|f.to|
|[366 · 79](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|kind==='moments'|
|[366 · 279](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|kind==='insights'|
|[366 · 482](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|f.basis==='created'|
|[366 · 556](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|f.basis==='updated'|
|[366 · 1158](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|kind==='insights'|
|[366 · 1252](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|validListRange(f)|
|[366 · 1398](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L366)|listFinder|二選一|validListRange(f)|
|[367 · 101](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L367)|listFinder|二選一|f.open|
|[367 · 168](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L367)|listFinder|二選一|active|
|[367 · 255](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L367)|listFinder|二選一|active|
|[370 · 85](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L370)|collectionPage|二選一|kind==='moments'|
|[370 · 132](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L370)|collectionPage|二選一|kind==='moments'|
|[371 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L371)|collectionPage|二選一|kind==='moments'|
|[372 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L372)|collectionPage|二選一|kind==='moments'|
|[373 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L373)|collectionPage|二選一|all.length|
|[373 · 55](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L373)|collectionPage|二選一|kind==='moments'|
|[374 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L374)|collectionPage|二選一|rows.length&gt;shown.length|
|[374 · 266](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L374)|collectionPage|短路 &#124;&#124;|shown.map(x=&gt;kind==='moments'?momentRow(x):insightRow(x)).join('')|
|[374 · 279](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L374)|collectionPage|二選一|kind==='moments'|
|[374 · 375](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L374)|collectionPage|二選一|rows.length&gt;shown.length|
|[376 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|短路 &#124;&#124;|st.momentSearch|
|[376 · 131](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|集合 filter|m=&gt;(st.onlySelected?st.selected.includes(m.id):inRange(m,st.reviewRange)&amp;&amp;(!m.skipReview&#124;&#124;st.showSkipped)&amp;&amp;(!q&#124;&#124;(m.title+' '+m.text).normalize('NFKC').toLocaleLowerCase().includes(q)))|
|[376 · 153](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|二選一|st.onlySelected|
|[376 · 196](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|短路 &amp;&amp;|inRange(m,st.reviewRange)&amp;&amp;(!m.skipReview&#124;&#124;st.showSkipped)|
|[376 · 196](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|短路 &amp;&amp;|inRange(m,st.reviewRange)|
|[376 · 224](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|短路 &#124;&#124;|!m.skipReview|
|[376 · 257](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L376)|filteredMoments|短路 &#124;&#124;|!q|
|[378 · 27](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|集合 filter|Boolean|
|[378 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|集合 filter|i=&gt;st.selectedInsights.includes(i.id)&amp;&amp;selectableIdea(i)|
|[378 · 90](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|短路 &amp;&amp;|st.selectedInsights.includes(i.id)|
|[378 · 193](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|短路 &#124;&#124;|st.momentLimit|
|[378 · 221](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|集合 filter|m=&gt;!matches.some(x=&gt;x.id===m.id)|
|[378 · 241](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L378)|selectionPage|集合 some|x=&gt;x.id===m.id|
|[379 · 499](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L379)|selectionPage|二選一|validRange(st.rangeDraft)|
|[380 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L380)|selectionPage|短路 &#124;&#124;|st.reviewBaseRange|
|[380 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L380)|selectionPage|短路 &#124;&#124;|st.reviewRange.from!==baseRange.from|
|[380 · 147](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L380)|selectionPage|短路 &#124;&#124;|st.momentSearch|
|[380 · 182](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L380)|selectionPage|短路 &#124;&#124;|!!query|
|[381 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L381)|selectionPage|二選一|active|
|[381 · 40](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L381)|selectionPage|集合 filter|Boolean|
|[381 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L381)|selectionPage|二選一|query|
|[381 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L381)|selectionPage|二選一|rangeChanged|
|[382 · 200](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L382)|selectionPage|短路 &#124;&#124;|st.momentSearch|
|[383 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L383)|selectionPage|二選一|st.onlySelected|
|[383 · 156](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L383)|selectionPage|二選一|active|
|[383 · 357](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L383)|selectionPage|二選一|st.showSkipped|
|[384 · 52](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L384)|selectionPage|二選一|m.skipReview|
|[385 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L385)|selectionPage|二選一|st.momentsOpen|
|[385 · 249](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L385)|selectionPage|二選一|st.onlySelected|
|[385 · 326](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L385)|selectionPage|短路 &#124;&#124;|cards|
|[385 · 389](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L385)|selectionPage|二選一|matches.length&gt;shown.length|
|[386 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L386)|selectionPage|集合 filter|i=&gt;!i.paused&#124;&#124;st.showHidden|
|[386 · 45](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L386)|selectionPage|短路 &#124;&#124;|!i.paused|
|[387 · 193](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L387)|selectionPage|短路 &#124;&#124;|ideaChoices|
|[388 · 130](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L388)|selectionPage|二選一|outside|
|[388 · 210](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L388)|selectionPage|二選一|selected.length&#124;&#124;st.onlySelected|
|[388 · 210](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L388)|selectionPage|短路 &#124;&#124;|selected.length|
|[388 · 261](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L388)|selectionPage|二選一|st.onlySelected|
|[388 · 541](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L388)|selectionPage|短路 &amp;&amp;|!selected.length|
|[390 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L390)|autoTitle|短路 &#124;&#124;|text.trim().split(/\r?\n/).find(s=&gt;s.trim())?.trim()|
|[390 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L390)|autoTitle|可選存取|text.trim().split(/\r?\n/).find(s=&gt;s.trim())|
|[390 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L390)|autoTitle|集合 find|s=&gt;s.trim()|
|[390 · 160](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L390)|autoTitle|二選一|chars.length&gt;22|
|[391 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L391)|finalTitle|短路 &#124;&#124;|e.titleDraft.trim()|
|[393 · 32](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L393)|titleHint|二選一|e.titleDraft.trim()|
|[393 · 67](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L393)|titleHint|二選一|e.meaningDraft.trim()|
|[395 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L395)|sourceDisclosure|判斷|m.deleted|
|[397 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L397)|sourceDisclosure|二選一|exists|
|[397 · 265](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L397)|sourceDisclosure|二選一|exists|
|[400 · 73](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L400)|momentManagement|二選一|m.skipReview|
|[402 · 89](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L402)|openReviewSettings|二選一|[7,14,30].includes(preferences.days)|
|[403 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L403)|closeSettings|短路 &#124;&#124;|st.settingsTrail|
|[403 · 91](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L403)|closeSettings|短路 &#124;&#124;|st.settingsReturn|
|[406 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L406)|meaningField|二選一|e.type==='edit'|
|[407 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L407)|meaningField|二選一|e.previewDraft|
|[407 · 354](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L407)|meaningField|二選一|e.meaningDraft.trim()|
|[408 · 220](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L408)|meaningField|二選一|e.assisted|
|[408 · 272](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L408)|meaningField|二選一|e.beforeAiDraft|
|[410 · 67](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L410)|settingsDays|二選一|s.mode==='custom'|
|[411 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L411)|validSettings|短路 &amp;&amp;|Number.isInteger(n)&amp;&amp;n&gt;=1|
|[411 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L411)|validSettings|短路 &amp;&amp;|Number.isInteger(n)|
|[412 · 213](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|二選一|active?.tagName==='INPUT'&amp;&amp;active.type==='search'|
|[412 · 213](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|短路 &amp;&amp;|active?.tagName==='INPUT'|
|[412 · 213](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|可選存取|active|
|[412 · 379](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|判斷|d.dataset.fold in states|
|[412 · 440](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|判斷|focus|
|[412 · 461](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|集合 find|n=&gt;n.dataset.instance===focus|
|[412 · 545](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|可選存取|node|
|[412 · 579](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|判斷|selection&amp;&amp;node?.type==='search'|
|[412 · 582](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|短路 &amp;&amp;|selection|
|[412 · 593](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L412)|rerenderSelection|可選存取|node|
|[413 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L413)|momentChoice|二選一|related&amp;&amp;selected|
|[413 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L413)|momentChoice|短路 &amp;&amp;|related|
|[413 · 329](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L413)|momentChoice|二選一|selected|
|[413 · 398](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L413)|momentChoice|二選一|note|
|[413 · 441](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L413)|momentChoice|二選一|related|
|[414 · 151](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|related&amp;&amp;selected|
|[414 · 151](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|短路 &amp;&amp;|related|
|[414 · 344](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|selected|
|[414 · 393](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|note|
|[414 · 436](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|related|
|[414 · 496](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|i.paused|
|[414 · 522](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L414)|ideaChoice|二選一|selected|
|[416 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L416)|relationPanel|短路 &#124;&#124;|st.relationPaths?.[rootIdea.id]|
|[416 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L416)|relationPanel|可選存取|st.relationPaths|
|[416 · 78](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L416)|relationPanel|短路 &#124;&#124;|st.insights.find(i=&gt;i.id===path.at(-1))|
|[416 · 78](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L416)|relationPanel|集合 find|i=&gt;i.id===path.at(-1)|
|[417 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L417)|relationPanel|集合 sort|(a,b)=&gt;(b.order&#124;&#124;0)-(a.order&#124;&#124;0)|
|[417 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L417)|relationPanel|短路 &#124;&#124;|b.order|
|[417 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L417)|relationPanel|短路 &#124;&#124;|a.order|
|[419 · 59](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L419)|relationPanel|判斷|seen.has(key)|
|[419 · 124](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L419)|relationPanel|二選一|index===0|
|[419 · 159](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L419)|relationPanel|二選一|m&amp;&amp;!inRange(m,st.reviewRange)|
|[419 · 159](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L419)|relationPanel|短路 &amp;&amp;|m|
|[419 · 220](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L419)|relationPanel|二選一|m|
|[420 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L420)|relationPanel|短路 &#124;&#124;|o.bases|
|[420 · 63](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L420)|relationPanel|判斷|seen.has(key)|
|[420 · 109](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L420)|relationPanel|集合 find|x=&gt;x.id===source.id|
|[420 · 157](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L420)|relationPanel|二選一|i|
|[420 · 206](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L420)|relationPanel|二選一|index===0|
|[422 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L422)|relationPanel|二選一|path.length&gt;1|
|[423 · 241](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L423)|relationPanel|短路 &#124;&#124;|rows.join('')|
|[426 · 25](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L426)|stageText|判斷|e.savedInsight|
|[426 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L426)|stageText|判斷|e.step==='question'|
|[426 · 88](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L426)|stageText|二選一|e.answerDraft.trim()|
|[426 · 131](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L426)|stageText|短路 &#124;&#124;|({recorded:'尚未開始思考',observation:'已看到觀察','answer-saved':'已留下回答',response:'已看到回應',meaning:'正在寫理解'})[e.step]|
|[427 · 34](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L427)|resumeLabel|二選一|e.step==='question'|
|[427 · 62](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L427)|resumeLabel|二選一|e.step==='meaning'|
|[428 · 62](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L428)|scopeLabel|短路 &#124;&#124;|o.bases|
|[428 · 90](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L428)|scopeLabel|二選一|count===1|
|[428 · 109](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L428)|scopeLabel|二選一|count|
|[428 · 146](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L428)|scopeLabel|二選一|bases|
|[430 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L430)|momentRow|集合 filter|e=&gt;!e.savedInsight&amp;&amp;!e.closed&amp;&amp;e.sources.some(x=&gt;x.id===m.id)|
|[430 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L430)|momentRow|短路 &amp;&amp;|!e.savedInsight&amp;&amp;!e.closed|
|[430 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L430)|momentRow|短路 &amp;&amp;|!e.savedInsight|
|[430 · 74](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L430)|momentRow|集合 some|x=&gt;x.id===m.id|
|[431 · 73](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L431)|momentRow|二選一|m.skipReview|
|[431 · 226](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L431)|momentRow|二選一|m.skipReview|
|[431 · 381](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L431)|momentRow|二選一|m.text.length&gt;46|
|[431 · 438](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L431)|momentRow|二選一|related.length|
|[433 · 113](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L433)|insightRow|二選一|insight.paused|
|[433 · 158](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L433)|insightRow|二選一|select|
|[433 · 310](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L433)|insightRow|二選一|insight.paused|
|[433 · 472](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L433)|insightRow|二選一|insight.text.length&gt;52|
|[436 · 87](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L436)|currentPacket|短路 &#124;&#124;|e.bases|
|[436 · 133](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L436)|currentPacket|二選一|followup|
|[436 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L436)|currentPacket|二選一|e.observation|
|[436 · 204](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L436)|currentPacket|二選一|e.question|
|[436 · 253](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L436)|currentPacket|二選一|e.answer|
|[442 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|二選一|st.page==='insight'|
|[442 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|短路 &#124;&#124;|({entry:'回到這個片刻',insight:'回到剛才的理解','review-reading':'回到這次回看'})[st.insightReturn?.page]|
|[442 · 132](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|可選存取|st.insightReturn|
|[442 · 166](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|二選一|st.page==='entry'|
|[442 · 185](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|二選一|st.entryReturn?.page==='insight'|
|[442 · 185](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|可選存取|st.entryReturn|
|[442 · 227](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|二選一|st.entryReturn?.page==='home'|
|[442 · 227](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L442)|renderMap|可選存取|st.entryReturn|
|[444 · 15](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L444)|renderMap|二選一|['observation','question','answer-saved','response'].includes(st.page)|
|[444 · 88](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L444)|renderMap|二選一|st.page==='meaning'|
|[444 · 110](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L444)|renderMap|二選一|['compare-ready','comparison','action-edit'].includes(st.page)|
|[445 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L445)|renderMap|判斷|!active|
|[446 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L446)|renderMap|二選一|st.page==='review-select'&#124;&#124;(st.page!=='compose'&amp;&amp;e?.type==='review')|
|[446 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L446)|renderMap|短路 &#124;&#124;|st.page==='review-select'|
|[446 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L446)|renderMap|短路 &amp;&amp;|st.page!=='compose'|
|[446 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L446)|renderMap|可選存取|e|
|[447 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L447)|renderMap|二選一|e?.corrected|
|[447 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L447)|renderMap|可選存取|e|
|[447 · 217](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L447)|renderMap|二選一|e?.targetId|
|[447 · 217](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L447)|renderMap|可選存取|e|
|[448 · 75](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L448)|renderMap|二選一|i+1===stage|
|[450 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L450)|originLabel|短路 &#124;&#124;|o.date|
|[450 · 55](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L450)|originLabel|二選一|o.sources.length===1|
|[450 · 95](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L450)|originLabel|二選一|o.sources.length|
|[450 · 160](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L450)|originLabel|二選一|o.sources.length&gt;2|
|[452 · 121](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L452)|originsView|短路 &#124;&#124;|o.bases|
|[453 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L453)|originsView|二選一|bases.size|
|[454 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L454)|originsView|集合 sort|(a,b)=&gt;Number((b.key&#124;&#124;b.explorationId)===S().originFocus)-Number((a.key&#124;&#124;a.explorationId)===S().originFocus)|
|[454 · 73](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L454)|originsView|短路 &#124;&#124;|b.key|
|[454 · 124](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L454)|originsView|短路 &#124;&#124;|a.key|
|[456 · 56](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L456)|originsView|短路 &#124;&#124;|o.key|
|[456 · 91](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L456)|originsView|短路 &#124;&#124;|o.bases|
|[456 · 127](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L456)|originsView|短路 &#124;&#124;|o.key|
|[457 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|二選一|o.keepAi|
|[457 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|二選一|o.observation|
|[457 · 123](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|二選一|o.keepAi&amp;&amp;o.question|
|[457 · 123](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|短路 &amp;&amp;|o.keepAi|
|[457 · 176](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|二選一|o.answer|
|[457 · 212](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|二選一|o.keepAi&amp;&amp;o.response|
|[457 · 212](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L457)|originsView|短路 &amp;&amp;|o.keepAi|
|[458 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L458)|originsView|短路 &#124;&#124;|o.key|
|[458 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L458)|originsView|短路 &#124;&#124;|inputs|
|[458 · 157](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L458)|originsView|二選一|thoughts|
|[459 · 14](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L459)|originsView|二選一|ordered.length===1|
|[459 · 50](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L459)|originsView|短路 &#124;&#124;|o.date|
|[464 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L464)|entryReadings|集合 filter|o=&gt;o.sources.some(m=&gt;m.id===moment.id)|
|[464 · 61](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L464)|entryReadings|集合 some|m=&gt;m.id===moment.id|
|[464 · 111](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L464)|entryReadings|短路 &#124;&#124;|o.key|
|[464 · 159](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L464)|entryReadings|短路 &#124;&#124;|o.order|
|[465 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L465)|entryReadings|集合 filter|e=&gt;!e.savedInsight&amp;&amp;!e.closed&amp;&amp;e.type!=='edit'&amp;&amp;e.sources.some(m=&gt;m.id===moment.id)|
|[465 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L465)|entryReadings|短路 &amp;&amp;|!e.savedInsight&amp;&amp;!e.closed&amp;&amp;e.type!=='edit'|
|[465 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L465)|entryReadings|短路 &amp;&amp;|!e.savedInsight&amp;&amp;!e.closed|
|[465 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L465)|entryReadings|短路 &amp;&amp;|!e.savedInsight|
|[465 · 91](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L465)|entryReadings|集合 some|m=&gt;m.id===moment.id|
|[466 · 12](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L466)|entryReadings|集合 sort|(a,b)=&gt;b.order-a.order|
|[470 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L470)|readingBody|短路 &#124;&#124;|o.key&#124;&#124;o.explorationId|
|[470 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L470)|readingBody|短路 &#124;&#124;|o.key|
|[470 · 109](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L470)|readingBody|短路 &#124;&#124;|o.bases|
|[470 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L470)|readingBody|短路 &#124;&#124;|o.key&#124;&#124;o.explorationId|
|[470 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L470)|readingBody|短路 &#124;&#124;|o.key|
|[471 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L471)|readingBody|集合 find|m=&gt;m.id===momentId|
|[471 · 65](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L471)|readingBody|短路 &amp;&amp;|oldMoment&amp;&amp;M(momentId)|
|[471 · 65](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L471)|readingBody|短路 &amp;&amp;|oldMoment|
|[472 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L472)|readingBody|二選一|o.keepAi|
|[472 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L472)|readingBody|二選一|o.observation|
|[473 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L473)|readingBody|二選一|o.keepAi&amp;&amp;o.question|
|[473 · 19](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L473)|readingBody|短路 &amp;&amp;|o.keepAi|
|[473 · 78](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L473)|readingBody|二選一|o.answer|
|[473 · 122](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L473)|readingBody|二選一|o.keepAi&amp;&amp;o.response|
|[473 · 122](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L473)|readingBody|短路 &amp;&amp;|o.keepAi|
|[474 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L474)|readingBody|二選一|i&amp;&amp;momentId|
|[474 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L474)|readingBody|短路 &amp;&amp;|i|
|[475 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L475)|readingBody|二選一|changed|
|[475 · 146](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L475)|readingBody|二選一|!observation&amp;&amp;!answer|
|[475 · 146](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L475)|readingBody|短路 &amp;&amp;|!observation|
|[479 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L479)|thoughtRecord|二選一|e|
|[480 · 322](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|短路 &#124;&#124;|o.date|
|[480 · 397](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|open|
|[480 · 484](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|open|
|[480 · 525](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|e|
|[480 · 568](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|e|
|[480 · 756](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|open|
|[480 · 776](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L480)|thoughtRecord|二選一|open|
|[483 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L483)|render|判斷|flowPages.includes(S().page)&amp;&amp;!E()|
|[483 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L483)|render|短路 &amp;&amp;|flowPages.includes(S().page)|
|[486 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L486)|render|二選一|st.page==='insight'&amp;&amp;st.insightReturn?.page==='entry'|
|[486 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L486)|render|短路 &amp;&amp;|st.page==='insight'|
|[486 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L486)|render|可選存取|st.insightReturn|
|[486 · 89](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L486)|render|二選一|['insights','insight'].includes(st.page)|
|[486 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L486)|render|二選一|['library','entry','review-reading'].includes(st.page)|
|[487 · 92](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L487)|render|判斷|b.dataset.act===activeTab|
|[490 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L490)|st.page = home|分派|'home'|
|[491 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L491)|st.page = home|集合 sort|(a,b)=&gt;b.touched-a.touched|
|[491 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L491)|st.page = home|集合 filter|x=&gt;!x.savedInsight&amp;&amp;!x.closed|
|[491 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L491)|st.page = home|短路 &amp;&amp;|!x.savedInsight|
|[493 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L493)|st.page = home|判斷|st.composer.text&#124;&#124;st.composer.title|
|[493 · 12](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L493)|st.page = home|短路 &#124;&#124;|st.composer.text|
|[494 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L494)|st.page = home|判斷|pending.length|
|[494 · 97](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L494)|st.page = home|二選一|pending.length&gt;1|
|[495 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L495)|st.page = home|判斷|st.reviewPending|
|[496 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L496)|st.page = home|判斷|st.actionTargetId|
|[498 · 15](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L498)|st.page = home|二選一|preferences.frequency!=='off'|
|[498 · 186](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L498)|st.page = home|二選一|pending.length|
|[501 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L501)|st.page = library|分派|'library'|
|[502 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L502)|st.page = settings-hub|分派|'settings-hub'|
|[503 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L503)|st.page = appearance|分派|'appearance'|
|[504 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L504)|st.page = settings|分派|'settings'|
|[506 · 232](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L506)|st.page = settings|二選一|draft.frequency===v|
|[506 · 502](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L506)|st.page = settings|二選一|draft.mode===v|
|[506 · 568](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L506)|st.page = settings|二選一|draft.mode==='custom'|
|[506 · 932](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L506)|st.page = settings|二選一|validSettings()|
|[508 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L508)|st.page = entry|分派|'entry'|
|[509 · 31](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L509)|st.page = entry|判斷|!m|
|[510 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L510)|st.page = entry|判斷|!readings.some(r=&gt;r.key===st.entryOriginKey)|
|[510 · 45](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L510)|st.page = entry|集合 some|r=&gt;r.key===st.entryOriginKey|
|[511 · 22](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L511)|st.page = entry|集合 find|i=&gt;i.id===m.linkedInsightId|
|[511 · 76](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L511)|st.page = entry|集合 filter|r=&gt;r.pending|
|[512 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L512)|st.page = entry|集合 filter|i=&gt;sourceIds(i).includes(m.id)&#124;&#124;i.id===m.linkedInsightId|
|[512 · 45](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L512)|st.page = entry|短路 &#124;&#124;|sourceIds(i).includes(m.id)|
|[513 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L513)|st.page = entry|二選一|m.skipReview|
|[513 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L513)|st.page = entry|二選一|m.linkedInsightId|
|[513 · 177](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L513)|st.page = entry|短路 &#124;&#124;|linked?.title&#124;&#124;m.linkedInsightTitle|
|[513 · 177](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L513)|st.page = entry|短路 &#124;&#124;|linked?.title|
|[513 · 177](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L513)|st.page = entry|可選存取|linked|
|[514 · 148](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L514)|st.page = entry|二選一|readings.length|
|[515 · 147](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L515)|st.page = entry|二選一|related.length|
|[515 · 239](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L515)|st.page = entry|二選一|i.id===m.linkedInsightId|
|[516 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L516)|st.page = entry|二選一|linked|
|[516 · 203](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L516)|st.page = entry|二選一|readings.length|
|[516 · 238](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L516)|st.page = entry|短路 &amp;&amp;|!pending.length|
|[516 · 256](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L516)|st.page = entry|短路 &#124;&#124;|!linked|
|[518 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L518)|st.page = edit-moment|分派|'edit-moment'|
|[519 · 65](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L519)|st.page = edit-moment|二選一|m.linkedInsightId|
|[519 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L519)|st.page = edit-moment|短路 &#124;&#124;|st.insights.find(i=&gt;i.id===m.linkedInsightId)?.title&#124;&#124;m.linkedInsightTitle|
|[519 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L519)|st.page = edit-moment|短路 &#124;&#124;|st.insights.find(i=&gt;i.id===m.linkedInsightId)?.title|
|[519 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L519)|st.page = edit-moment|可選存取|st.insights.find(i=&gt;i.id===m.linkedInsightId)|
|[519 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L519)|st.page = edit-moment|集合 find|i=&gt;i.id===m.linkedInsightId|
|[521 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|分派|'compose'|
|[521 · 29](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|二選一|st.composer.linked|
|[521 · 77](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|二選一|st.composer.linked|
|[521 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|短路 &#124;&#124;|st.insights.find(x=&gt;x.id===st.composer.linked)?.title|
|[521 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|可選存取|st.insights.find(x=&gt;x.id===st.composer.linked)|
|[521 · 145](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L521)|st.page = compose|集合 find|x=&gt;x.id===st.composer.linked|
|[522 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L522)|st.page = recorded|分派|'recorded'|
|[523 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L523)|st.page = review-select|分派|'review-select'|
|[524 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L524)|st.page = observation|分派|'observation'|
|[524 · 42](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L524)|st.page = observation|二選一|e.insufficient|
|[524 · 103](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L524)|st.page = observation|二選一|e.bases.length|
|[524 · 181](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L524)|st.page = observation|二選一|e.insufficient|
|[524 · 226](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L524)|st.page = observation|二選一|e.insufficient|
|[525 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L525)|st.page = question|分派|'question'|
|[525 · 30](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L525)|st.page = question|二選一|e.corrected|
|[525 · 123](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L525)|st.page = question|二選一|e.corrected|
|[526 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L526)|st.page = answer-saved|分派|'answer-saved'|
|[526 · 86](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L526)|st.page = answer-saved|二選一|e.observation|
|[527 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L527)|st.page = response|分派|'response'|
|[527 · 39](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L527)|st.page = response|二選一|e.corrected|
|[528 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L528)|st.page = meaning|分派|'meaning'|
|[529 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L529)|st.page = meaning|短路 &#124;&#124;|e.observation&#124;&#124;e.response|
|[529 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L529)|st.page = meaning|短路 &#124;&#124;|e.observation|
|[530 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L530)|st.page = meaning|集合 filter|i=&gt;st.insights.some(x=&gt;x.id===i.id)|
|[530 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L530)|st.page = meaning|集合 some|x=&gt;x.id===i.id|
|[531 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L531)|st.page = meaning|二選一|e.type!=='edit'&amp;&amp;choices.length|
|[531 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L531)|st.page = meaning|短路 &amp;&amp;|e.type!=='edit'|
|[531 · 170](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L531)|st.page = meaning|二選一|!e.targetId|
|[531 · 258](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L531)|st.page = meaning|二選一|e.targetId===i.id|
|[532 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|e.targetId|
|[532 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|e.targetId|
|[532 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|hasAi|
|[532 · 198](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|e.keepAi|
|[532 · 339](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|e.targetId|
|[532 · 398](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L532)|st.page = meaning|二選一|e.type==='edit'|
|[534 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L534)|st.page = insights|分派|'insights'|
|[535 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L535)|st.page = insight|分派|'insight'|
|[536 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L536)|st.page = insight|判斷|!insight|
|[537 · 16](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|insight.paused|
|[537 · 106](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|insight.assisted|
|[537 · 205](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|insight.versions.length|
|[537 · 344](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|v.assisted|
|[537 · 400](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|insight.action|
|[537 · 681](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|st.undoAction?.insightId===insight.id|
|[537 · 681](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|可選存取|st.undoAction|
|[537 · 919](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L537)|st.page = insight|二選一|insight.action|
|[539 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L539)|st.page = review-reading|分派|'review-reading'|
|[540 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|集合 find|i=&gt;i.id===e?.savedInsight|
|[540 · 44](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|可選存取|e|
|[540 · 63](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|集合 find|o=&gt;o.explorationId===e?.id|
|[540 · 63](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|可選存取|i|
|[540 · 100](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|可選存取|e|
|[540 · 107](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L540)|st.page = review-reading|判斷|!o|
|[543 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L543)|st.page = action-edit|分派|'action-edit'|
|[544 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L544)|st.page = delete-insight|分派|'delete-insight'|
|[545 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L545)|st.page = delete-moment|分派|'delete-moment'|
|[546 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L546)|st.page = default|分派|default|
|[548 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L548)|render|判斷|st.page==='entry'|
|[549 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L549)|render|判斷|st.page==='compose'|
|[550 · 10](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L550)|render|判斷|flowPages.includes(st.page)&amp;&amp;e&amp;&amp;!e.savedInsight|
|[550 · 13](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L550)|render|短路 &amp;&amp;|flowPages.includes(st.page)&amp;&amp;e|
|[550 · 13](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L550)|render|短路 &amp;&amp;|flowPages.includes(st.page)|
|[551 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L551)|render|判斷|st.discarded&amp;&amp;!st.discarded.dismissed|
|[551 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L551)|render|短路 &amp;&amp;|st.discarded|
|[551 · 140](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L551)|render|二選一|st.discarded.kind==='composer'|
|[552 · 74](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L552)|render|判斷|st.page==='review-select'|
|[552 · 122](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L552)|render|判斷|globalThis.lucide?.createIcons|
|[552 · 125](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L552)|render|可選存取|globalThis.lucide|
|[557 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L557)|changeSaveMode|判斷|!e&#124;&#124;e.type==='edit'|
|[557 · 20](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L557)|changeSaveMode|短路 &#124;&#124;|!e|
|[558 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|二選一|value==='new'|
|[558 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|集合 find|i=&gt;i.id===value&amp;&amp;e.bases.some(b=&gt;b.id===i.id)|
|[558 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|短路 &amp;&amp;|i.id===value|
|[558 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|集合 some|b=&gt;b.id===i.id|
|[558 · 102](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|判斷|value!=='new'&amp;&amp;!target|
|[558 · 105](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L558)|changeSaveMode|短路 &amp;&amp;|value!=='new'|
|[559 · 18](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L559)|changeSaveMode|短路 &#124;&#124;|e.targetId|
|[559 · 123](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L559)|changeSaveMode|短路 &#124;&#124;|e.previewDraft|
|[559 · 156](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L559)|changeSaveMode|二選一|e.beforeAiDraft|
|[559 · 212](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L559)|changeSaveMode|短路 &#124;&#124;|target?.id|
|[559 · 212](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L559)|changeSaveMode|可選存取|target|
|[560 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L560)|changeSaveMode|短路 &#124;&#124;|e.modeDrafts[value]|
|[560 · 80](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L560)|changeSaveMode|二選一|target|
|[563 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L563)|preserveInsight|判斷|!e.meaningDraft.trim()|
|[564 · 17](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L564)|preserveInsight|集合 find|x=&gt;x.id===e.targetId|
|[565 · 235](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L565)|preserveInsight|二選一|e.keepAi|
|[565 · 270](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L565)|preserveInsight|二選一|e.keepAi|
|[565 · 302](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L565)|preserveInsight|二選一|e.keepAi|
|[566 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L566)|preserveInsight|判斷|insight|
|[566 · 106](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L566)|preserveInsight|判斷|e.type!=='edit'|
|[566 · 138](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L566)|preserveInsight|集合 findIndex|o=&gt;o.explorationId===e.id|
|[566 · 191](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L566)|preserveInsight|判斷|index&lt;0|
|[569 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L569)|preserveInsight|判斷|e.type!=='edit'|
|[570 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L570)|preserveInsight|判斷|e.type==='single'&amp;&amp;e.sources[0]|
|[570 · 10](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L570)|preserveInsight|短路 &amp;&amp;|e.type==='single'|
|[576 · 22](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L576)|resume|判斷|!e|
|[576 · 58](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L576)|resume|判斷|e.savedInsight|
|[578 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L578)|'toggle'|判斷|!event.target.isConnected&#124;&#124;!screen.contains(event.target)|
|[578 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L578)|'toggle'|短路 &#124;&#124;|!event.target.isConnected|
|[579 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L579)|'toggle'|判斷|event.target.dataset.fold?.startsWith('list-find-')|
|[579 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L579)|'toggle'|可選存取|event.target.dataset.fold|
|[580 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L580)|'toggle'|判斷|event.target.dataset.fold==='moments'|
|[583 · 50](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L583)|'compositionend'|判斷|event.target.dataset.listQuery|
|[583 · 233](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L583)|'compositionend'|判斷|event.target.id==='v15-moment-search'|
|[586 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L586)|'input'|判斷|key==='v15-moment-search'|
|[586 · 75](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L586)|'input'|判斷|!event.isComposing|
|[587 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L587)|'input'|判斷|event.target.dataset.listQuery|
|[587 · 126](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L587)|'input'|判斷|!event.isComposing|
|[588 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L588)|'input'|判斷|event.target.dataset.listDate|
|[588 · 192](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L588)|'input'|二選一|validListRange(f)|
|[590 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L590)|'input'|判斷|key==='v15-moment-title'|
|[591 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L591)|'input'|判斷|key==='v15-moment-text'|
|[592 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L592)|'input'|判斷|key==='v15-action-text'|
|[593 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L593)|'input'|判斷|key==='v15-edit-moment-title'|
|[594 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L594)|'input'|判斷|key==='v15-edit-moment-text'|
|[595 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L595)|'input'|判斷|key==='v15-custom-days'|
|[595 · 114](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L595)|'input'|二選一|validSettings()|
|[596 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L596)|'input'|判斷|key==='v15-range-from'&#124;&#124;key==='v15-range-to'|
|[596 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L596)|'input'|短路 &#124;&#124;|key==='v15-range-from'|
|[596 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L596)|'input'|二選一|key.endsWith('from')|
|[596 · 159](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L596)|'input'|二選一|validRange(st.rangeDraft)|
|[597 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L597)|'input'|判斷|map[key]&amp;&amp;e|
|[597 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L597)|'input'|短路 &amp;&amp;|map[key]|
|[598 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L598)|'input'|判斷|['v15-meaning-title','v15-meaning-text'].includes(key)&amp;&amp;e|
|[598 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L598)|'input'|短路 &amp;&amp;|['v15-meaning-title','v15-meaning-text'].includes(key)|
|[598 · 116](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L598)|'input'|判斷|hint|
|[599 · 70](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L599)|'input'|可選存取|e|
|[599 · 113](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L599)|'input'|可選存取|e|
|[599 · 191](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L599)|'input'|可選存取|st.momentEdit|
|[600 · 97](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L600)|'input'|判斷|b|
|[603 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L603)|'change'|判斷|event.target.dataset.listBasis|
|[604 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L604)|'change'|判斷|event.target===picker|
|[605 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L605)|'change'|判斷|event.target.dataset.select|
|[606 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L606)|'change'|判斷|event.target.dataset.selectInsight|
|[607 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L607)|'change'|判斷|event.target.dataset.bulk|
|[607 · 69](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L607)|'change'|判斷|event.target.checked|
|[608 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L608)|'change'|判斷|event.target.id==='v15-show-hidden'|
|[608 · 93](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L608)|'change'|判斷|!st.showHidden|
|[608 · 128](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L608)|'change'|短路 &#124;&#124;|st.temporaryHidden|
|[608 · 193](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L608)|'change'|判斷|keys.length|
|[608 · 262](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L608)|'change'|可選存取|root.querySelector('#v15-show-hidden')|
|[609 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L609)|'change'|判斷|event.target.id==='v15-show-skipped'|
|[609 · 122](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L609)|'change'|可選存取|root.querySelector('#v15-show-skipped')|
|[610 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L610)|'change'|判斷|event.target.name==='v15-theme'&#124;&#124;event.target.name==='v15-font'|
|[610 · 8](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L610)|'change'|短路 &#124;&#124;|event.target.name==='v15-theme'|
|[610 · 93](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L610)|'change'|二選一|event.target.name==='v15-theme'|
|[611 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L611)|'change'|判斷|event.target.id==='v15-frequency'|
|[612 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L612)|'change'|判斷|event.target.id==='v15-window'|
|[612 · 82](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L612)|'change'|判斷|event.target.value!=='custom'|
|[613 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L613)|'change'|判斷|event.target.id==='v15-save-mode'|
|[614 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L614)|'change'|判斷|event.target.id==='v15-keep-ai'|
|[615 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L615)|'change'|判斷|event.target.id==='v15-entry-reading'|
|[618 · 44](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L618)|'click'|判斷|!b&#124;&#124;!root.contains(b)&#124;&#124;b.disabled|
|[618 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L618)|'click'|短路 &#124;&#124;|!b&#124;&#124;!root.contains(b)|
|[618 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L618)|'click'|短路 &#124;&#124;|!b|
|[620 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L620)|'click'|判斷|act==='back'|
|[621 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L621)|'click'|判斷|['delete-insight','delete-moment'].includes(st.page)|
|[621 · 92](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L621)|'click'|短路 &#124;&#124;|st.deleteReturn|
|[622 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L622)|'click'|判斷|st.page==='settings-hub'|
|[623 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L623)|'click'|判斷|['settings','appearance'].includes(st.page)|
|[624 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L624)|'click'|判斷|st.page==='insight'|
|[624 · 49](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L624)|'click'|短路 &#124;&#124;|st.insightReturn|
|[625 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L625)|'click'|判斷|st.page==='entry'|
|[625 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L625)|'click'|短路 &#124;&#124;|st.entryReturn|
|[626 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L626)|'click'|判斷|previous|
|[628 · 5](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L628)|'click'|判斷|act.startsWith('nav-')|
|[630 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L630)|act = list-apply|分派|'list-apply'|
|[630 · 61](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L630)|act = list-apply|判斷|!validListRange(f)|
|[631 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L631)|act = list-clear|分派|'list-clear'|
|[631 · 172](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L631)|act = list-clear|可選存取|root.querySelector('[data-fold="list-find-'+b.dataset.kind+'"] &gt; summary')|
|[632 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L632)|act = list-more|分派|'list-more'|
|[633 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L633)|act = settings|分派|'settings'|
|[634 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L634)|act = review-settings|分派|'review-settings'|
|[635 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L635)|act = appearance|分派|'appearance'|
|[636 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L636)|act = save-appearance|分派|'save-appearance'|
|[637 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L637)|act = cancel-appearance|分派|'cancel-appearance'|
|[638 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L638)|act = save-settings|分派|'save-settings'|
|[638 · 28](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L638)|act = save-settings|判斷|!validSettings()|
|[639 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L639)|act = cancel-settings|分派|'cancel-settings'|
|[640 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L640)|act = dismiss-notice|分派|'dismiss-notice'|
|[641 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L641)|act = dismiss-discard|分派|'dismiss-discard'|
|[641 · 30](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L641)|act = dismiss-discard|判斷|st.discarded|
|[641 · 74](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L641)|act = dismiss-discard|可選存取|root.querySelector('.compact-notice')|
|[642 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L642)|act = clear-find|分派|'clear-find'|
|[642 · 65](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L642)|act = clear-find|短路 &#124;&#124;|st.reviewBaseRange|
|[642 · 175](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L642)|act = clear-find|可選存取|root.querySelector('[data-fold="find-moments"] &gt; summary')|
|[643 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L643)|act = apply-range|分派|'apply-range'|
|[643 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L643)|act = apply-range|判斷|!validRange(st.rangeDraft)|
|[644 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L644)|act = more-moments|分派|'more-moments'|
|[644 · 43](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L644)|act = more-moments|短路 &#124;&#124;|st.momentLimit|
|[645 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L645)|act = view-selected|分派|'view-selected'|
|[646 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L646)|act = open-source|分派|'open-source'|
|[646 · 27](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L646)|act = open-source|判斷|!M(b.dataset.id)|
|[647 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L647)|act = toggle-moment-skip|分派|'toggle-moment-skip'|
|[647 · 83](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L647)|act = toggle-moment-skip|判斷|m.skipReview|
|[647 · 143](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L647)|act = toggle-moment-skip|二選一|m.skipReview|
|[648 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|act = relation-next|分派|'relation-next'|
|[648 · 57](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|act = relation-next|短路 &#124;&#124;|st.relationPaths[k]|
|[648 · 102](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|act = relation-next|判斷|!st.insights.some(i=&gt;i.id===target)|
|[648 · 106](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|act = relation-next|集合 some|i=&gt;i.id===target|
|[648 · 201](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L648)|act = relation-next|二選一|index&gt;=0|
|[649 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L649)|act = relation-back|分派|'relation-back'|
|[649 · 57](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L649)|act = relation-back|短路 &#124;&#124;|st.relationPaths[k]|
|[649 · 102](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L649)|act = relation-back|二選一|path.length&gt;1|
|[650 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L650)|act = pause|分派|'pause'|
|[651 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L651)|act = new-moment|分派|'new-moment'|
|[651 · 25](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L651)|act = new-moment|判斷|!st.composer.text&amp;&amp;!st.composer.title|
|[651 · 28](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L651)|act = new-moment|短路 &amp;&amp;|!st.composer.text|
|[652 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L652)|act = resume-composer|分派|'resume-composer'|
|[653 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L653)|act = discard-composer|分派|'discard-composer'|
|[653 · 155](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L653)|act = discard-composer|判斷|st.page==='compose'|
|[654 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L654)|act = discard-thought|分派|'discard-thought'|
|[655 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L655)|act = discard-thought|集合 findIndex|x=&gt;x.id===b.dataset.id&amp;&amp;!x.savedInsight&amp;&amp;!x.closed|
|[655 · 50](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L655)|act = discard-thought|短路 &amp;&amp;|x.id===b.dataset.id&amp;&amp;!x.savedInsight|
|[655 · 50](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L655)|act = discard-thought|短路 &amp;&amp;|x.id===b.dataset.id|
|[655 · 99](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L655)|act = discard-thought|判斷|index&lt;0|
|[656 · 148](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L656)|act = discard-thought|判斷|st.explorationId===removed.id|
|[656 · 203](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L656)|act = discard-thought|判斷|st.entryOriginKey===removed.id|
|[657 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L657)|act = discard-thought|判斷|flowPages.includes(st.page)|
|[659 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L659)|act = undo-discard|分派|'undo-discard'|
|[660 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L660)|act = save-moment|分派|'save-moment'|
|[661 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L661)|act = save-moment|判斷|!st.composer.text.trim()|
|[662 · 22](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L662)|act = save-moment|集合 find|x=&gt;x.id===st.composer.linked|
|[663 · 68](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|短路 &#124;&#124;|st.composer.title.trim()|
|[663 · 175](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|短路 &#124;&#124;|linked?.id|
|[663 · 175](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|可選存取|linked|
|[663 · 211](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|短路 &#124;&#124;|linked?.title|
|[663 · 211](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|可選存取|linked|
|[663 · 303](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L663)|act = save-moment|短路 &#124;&#124;|st.composer.returnTo|
|[665 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L665)|act = save-moment|判斷|linked|
|[667 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L667)|act = open-moment|分派|'open-moment'|
|[668 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L668)|act = toggle-record|分派|'toggle-record'|
|[668 · 46](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L668)|act = toggle-record|二選一|st.entryOriginKey===b.dataset.id|
|[669 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L669)|act = edit-moment|分派|'edit-moment'|
|[670 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L670)|act = save-moment-edit|分派|'save-moment-edit'|
|[670 · 31](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L670)|act = save-moment-edit|判斷|!st.momentEdit.text.trim()|
|[670 · 88](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L670)|act = save-moment-edit|短路 &#124;&#124;|st.momentEdit.title.trim()|
|[671 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L671)|act = cancel-moment-edit|分派|'cancel-moment-edit'|
|[672 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L672)|act = resume|分派|'resume'|
|[672 · 28](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L672)|act = resume|集合 find|x=&gt;x.id===b.dataset.id|
|[673 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L673)|act = single-start|分派|'single-start'|
|[674 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L674)|act = entry-write|分派|'entry-write'|
|[675 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L675)|act = daily-question|分派|'daily-question'|
|[676 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L676)|act = start-review|分派|'start-review'|
|[677 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L677)|act = resume-selection|分派|'resume-selection'|
|[678 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L678)|act = observe-selected|分派|'observe-selected'|
|[679 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L679)|act = observe-selected|集合 filter|i=&gt;st.selectedInsights.includes(i.id)&amp;&amp;selectableIdea(i)|
|[679 · 43](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L679)|act = observe-selected|短路 &amp;&amp;|st.selectedInsights.includes(i.id)|
|[679 · 98](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L679)|act = observe-selected|判斷|!st.selected.length&amp;&amp;!ideas.length|
|[679 · 101](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L679)|act = observe-selected|短路 &amp;&amp;|!st.selected.length|
|[681 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L681)|act = observe-selected|短路 &amp;&amp;|!ideas.length&amp;&amp;x.sources.length===d.moments.length|
|[681 · 21](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L681)|act = observe-selected|短路 &amp;&amp;|!ideas.length|
|[681 · 73](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L681)|act = observe-selected|集合 every|m=&gt;m.id.startsWith(scenario+'m')|
|[682 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L682)|act = observe-selected|短路 &#124;&#124;|scenario==='c'&#124;&#124;(!exact&amp;&amp;!ideas.length)|
|[682 · 24](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L682)|act = observe-selected|短路 &#124;&#124;|scenario==='c'|
|[682 · 41](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L682)|act = observe-selected|短路 &amp;&amp;|!exact|
|[683 · 23](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L683)|act = observe-selected|二選一|ideas.length|
|[683 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L683)|act = observe-selected|二選一|x.sources.length|
|[683 · 180](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L683)|act = observe-selected|二選一|exact|
|[685 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L685)|act = explore|分派|'explore'|
|[685 · 33](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L685)|act = explore|二選一|e.bases.length|
|[685 · 76](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L685)|act = explore|二選一|e.insufficient|
|[686 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L686)|act = disagree|分派|'disagree'|
|[687 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L687)|act = save-answer|分派|'save-answer'|
|[687 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L687)|act = save-answer|判斷|!e.answerDraft.trim()|
|[688 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|act = followup|分派|'followup'|
|[688 · 34](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|act = followup|二選一|e.bases.length|
|[688 · 100](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|act = followup|二選一|e.corrected|
|[688 · 170](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|act = followup|二選一|e.insufficient&#124;&#124;scenario==='c'|
|[688 · 170](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L688)|act = followup|短路 &#124;&#124;|e.insufficient|
|[689 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L689)|act = write-understanding|分派|'write-understanding'|
|[690 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L690)|act = draft-example|分派|'draft-example'|
|[690 · 43](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L690)|act = draft-example|二選一|e.bases.length|
|[690 · 97](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L690)|act = draft-example|二選一|e.corrected|
|[690 · 139](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L690)|act = draft-example|可選存取|root.querySelector('.draft-preview')|
|[691 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L691)|act = dismiss-draft|分派|'dismiss-draft'|
|[691 · 55](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L691)|act = dismiss-draft|可選存取|root.querySelector('[data-act="draft-example"]')|
|[692 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L692)|act = apply-draft|分派|'apply-draft'|
|[692 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L692)|act = apply-draft|判斷|!e.previewDraft|
|[693 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L693)|act = undo-draft|分派|'undo-draft'|
|[693 · 25](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L693)|act = undo-draft|判斷|!e.beforeAiDraft|
|[694 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L694)|act = save-understanding|分派|'save-understanding'|
|[695 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L695)|act = open-insight|分派|'open-insight'|
|[696 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L696)|act = open-reference|分派|'open-reference'|
|[697 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L697)|act = open-reference|判斷|!st.insights.some(i=&gt;i.id===b.dataset.id)|
|[697 · 13](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L697)|act = open-reference|集合 some|i=&gt;i.id===b.dataset.id|
|[699 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L699)|act = locate-insight|分派|'locate-insight'|
|[700 · 76](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L700)|act = locate-insight|判斷|target|
|[700 · 235](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L700)|act = locate-insight|可選存取|target.querySelector('button')|
|[702 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L702)|act = open-reading-insight|分派|'open-reading-insight'|
|[703 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L703)|act = edit-understanding|分派|'edit-understanding'|
|[706 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L706)|act = cancel-edit|分派|'cancel-edit'|
|[707 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L707)|act = later-moment|分派|'later-moment'|
|[708 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L708)|act = later-moment|判斷|st.composer.text&#124;&#124;st.composer.title|
|[708 · 12](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L708)|act = later-moment|短路 &#124;&#124;|st.composer.text|
|[710 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L710)|act = link-insight|分派|'link-insight'|
|[711 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L711)|act = continue-linked-review|分派|'continue-linked-review'|
|[711 · 37](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L711)|act = continue-linked-review|判斷|st.reviewPending&amp;&amp;st.reviewSourceMomentId===st.entryId|
|[711 · 40](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L711)|act = continue-linked-review|短路 &amp;&amp;|st.reviewPending|
|[712 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L712)|act = review-insight|分派|'review-insight'|
|[713 · 28](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|集合 sort|(a,b)=&gt;(b.order&#124;&#124;0)-(a.order&#124;&#124;0)|
|[713 · 59](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|短路 &#124;&#124;|b.order|
|[713 · 72](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|短路 &#124;&#124;|a.order|
|[713 · 92](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|集合 filter|id=&gt;M(id)&amp;&amp;!M(id).skipReview|
|[713 · 105](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|短路 &#124;&#124;|latest?.sources|
|[713 · 105](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|可選存取|latest|
|[713 · 152](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L713)|act = review-insight|短路 &amp;&amp;|M(id)|
|[716 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L716)|act = action-edit|分派|'action-edit'|
|[716 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L716)|act = action-edit|判斷|st.actionTargetId&amp;&amp;st.actionTargetId!==I().id|
|[716 · 29](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L716)|act = action-edit|短路 &amp;&amp;|st.actionTargetId|
|[716 · 146](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L716)|act = action-edit|判斷|!st.actionTargetId|
|[717 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L717)|act = resume-action|分派|'resume-action'|
|[718 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L718)|act = save-action|分派|'save-action'|
|[718 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L718)|act = save-action|判斷|!st.actionDraft.trim()|
|[719 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L719)|act = remove-action|分派|'remove-action'|
|[720 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L720)|act = undo-action|分派|'undo-action'|
|[720 · 26](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L720)|act = undo-action|判斷|st.undoAction?.insightId===I().id&amp;&amp;!I().action|
|[720 · 29](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L720)|act = undo-action|短路 &amp;&amp;|st.undoAction?.insightId===I().id|
|[720 · 29](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L720)|act = undo-action|可選存取|st.undoAction|
|[721 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L721)|act = toggle-insight|分派|'toggle-insight'|
|[721 · 61](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L721)|act = toggle-insight|判斷|i.paused|
|[721 · 118](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L721)|act = toggle-insight|二選一|i.paused|
|[722 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L722)|act = delete-insight|分派|'delete-insight'|
|[723 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L723)|act = delete-moment|分派|'delete-moment'|
|[724 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L724)|act = cancel-delete-item|分派|'cancel-delete-item'|
|[724 · 61](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L724)|act = cancel-delete-item|短路 &#124;&#124;|st.deleteReturn|
|[725 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L725)|act = confirm-delete|分派|'confirm-delete'|
|[726 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L726)|act = confirm-delete-moment|分派|'confirm-delete-moment'|
|[727 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L727)|act = fill-example|分派|'fill-example'|
|[728 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L728)|act = fill-example|判斷|st.page==='compose'|
|[728 · 51](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L728)|act = fill-example|二選一|st.composer.linked|
|[728 · 112](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L728)|act = fill-example|二選一|st.composer.linked|
|[729 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L729)|act = fill-example|判斷|st.page==='question'|
|[729 · 47](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L729)|act = fill-example|二選一|e.corrected|
|[730 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L730)|act = fill-example|判斷|st.page==='meaning'|
|[730 · 48](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L730)|act = fill-example|二選一|e.bases.length|
|[730 · 102](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L730)|act = fill-example|二選一|e.corrected|
|[731 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L731)|act = fill-example|判斷|st.page==='action-edit'|
|[732 · 7](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L732)|act = default|分派|default|
|[733 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L733)|act = default|判斷|act.startsWith('angle-')|
|[734 · 9](../../../docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html#L734)|act = default|判斷|act.startsWith('try-')|
