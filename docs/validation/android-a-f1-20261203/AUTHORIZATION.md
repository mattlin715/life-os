# Founder authorization — exact request in this session

以 3ae23087ee3fd9f6d06117a52e34abcbe29a31bd 為起點，依既有授權限定修正 A-ANDROID-F1：保存期間草稿仍可編輯，成功後新增文字被清除。
優先採最小方案：保存進行中鎖定所有會改變本次草稿的控制，不新增持久草稿、replay 或新資料語意。保留成功、明確失敗與未知結果的既有分流。
新增真正操作畫面的延遲回覆回歸，涵蓋片刻與理解編輯；確認保存期間無法改動文字／標題／來源，送出內容一致，且不發生未保存文字被清除。不能只測 AFlow 輸入 snapshot。
執行受影響前端測試與必要 browser 回歸。若 Rust／資料層未改，不重跑整輪 native、v5 或治理基線。
更新前端後須重新產生嵌入新 assets 的 native／APK 候選及來源綁定，不能沿用舊 APK hash 宣稱已修正；APK 仍依既有目的地授權條件交付。
保存失敗重現、修正 diff、raw logs、actual exits 與 hashes；追加至原 Android 候選 branch，交回完整新 SHA。維持 implementation／23，不重做登記或推進 workflow。停在「Android A 修正候選待獨立複審」。
