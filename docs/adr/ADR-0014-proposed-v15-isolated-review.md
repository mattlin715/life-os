---
status: Proposed
version: "0.1"
owner: product-and-engineering
last_updated: 2026/12/21
depends:
  - docs/adr/ADR-0007-persist-reviewed-ai-artifacts-with-provenance.md
  - docs/adr/ADR-0009-govern-historical-context-use-with-explicit-consent-and-provenance.md
  - docs/adr/ADR-0010-govern-cross-experience-reflection-as-user-owned-hypothesis.md
  - docs/adr/ADR-0011-establish-append-only-artifact-lifecycle-and-portable-provenance.md
  - docs/adr/ADR-0012-android-app-private-schema-v5-storage-and-stable-identity.md
referenced_by:
  - docs/validation/v15-full/README.md
---

# ADR-0014 · Life OS Core 的本機資料與單片刻 AI

**Proposed，未接受。** 本文供 V15-FULL-01 審閱。只適用新的合成測試身分。ADR-0013 保持 Proposed。舊 R3、M2-D／036、其他 profile 與已接受的 15001 均不變。

## 需要決策的原因

Full 授權指定完整產品及獨立身分，同時保留精確資料核定與適用政策。原 A 合約將 app、schema、匯出關閉、純本人作者及七種 receipt 固定於 SQL，見 schema_a_f1.sql 第 106–118、831、862–877 行。直接把 AI 草稿存為 user 會抹去來源。把理解交由舊歷史提問或重用 Pilot 模型憑證也會改變既有目的。沒有可借用的正式核定。

## 推薦 A

核准以下限定工程契約及合成實作。所有外送仍須本人於正式入口完成安全接入及逐次同意。此處不授權跨經驗實作。

1. **全新身分及准入。** com.lifeos.review.v15.core，Life OS Core，原生 Context 檢查 package、UID、固定 filesDir 的目錄與 inode。獨立 v15-core-synthetic.db、v15-core-fresh.receipt.json、.v15-core.lock。只接受全空根目錄原子初始化或已綁定的同一 profile。鎖、目錄保全、完整物件清單、獨立初始化隨機識別、無 sidecar 的只讀 S3 與 schema 檢查皆須通過。不從路徑猜身分。不升級或探查其他 sandbox。不註冊 A IPC。備份、明文網路、外部 URL、外部儲存、共用 UID 和通用檔案能力關閉。
2. **精確 SQL。** 僅新安裝，user_version 15002、life-os/android-v15-core/schema-1、runtime ABI 1。以 [proposal.py](../../tests/android-full/proposal.py) 中釘住的唯讀 15001 字節、八組唯一替換和 [local.sql](../validation/v15-full/design/local.sql) 的 11 表及逐表寫入 guard 組合。唯一合成 SQL 的 SHA-256 為 739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845。這是本機／單片刻範圍，沒有 Phase 4 表。只在記憶體驗證結構。准入還須以 native 對 schema manifest、receipt、資料圖、內容摘要與 compatibility projection 做全驗，不可單靠 SQL 或版本數字。
3. **寫入與查回。** 沿用正式 A 的單 owner、native OS lock、S0–S3、Tx P、唯一 Tx E、相同待定互斥和 64 筆上限。原七種 receipt 約束保留。新增命令只回傳無正文 core_ack。確認前顯示提交的完整差異。先凍結精確目標、順序、角色與依賴狀態，再於持鎖交易比較 head、generation 及預覽摘要。任一來源再次漂移需重看，禁止重綁。未知時唯讀查回、原意不變、不重送、不可推測未保存。清理到期遇到未知時關閉新外送，維持原操作可核對。舊收據不得變成新目的同意。
4. **R1 風險。** 建議只對本新合成身分另外准用 Exact 02 §S2 的限定 R1。所有可先拒絕的情況仍須先拒絕，僅唯一可信的 DB 與配對 rollback journal 可由 SQLite pager 原地復原。風險是讀到完整內部契約前已可能回寫或處置 journal，S3 仍可能拒絕。拒絕後原地保全，禁止修復、移檔、重建及刪除。若不接受，選 B 的 R0，可能熱日誌封鎖開庫。
5. **本人內容。** 片刻獨立名稱為可空的精確 revision 附屬資料，無名稱時僅在畫面截取預覽。改名也建新來源版本，名稱加入 live graph 核對與匯出。每一理解版本分別綁定原片刻 ordinal、起點及明選的一層理解或已保存問答。每類上限 32、同目標去重、禁止自指與環，native 檢查種類及順序。後來片刻只建當時的導覽連結。維持不產生版本。刪除時清理所有系統持有的原文與依賴副本，舊引用轉 removed。本人理解仍可讀和再修訂，含全 removed。刪理解不刪片刻，解除關聯及其提醒。
6. **本機偏好。** 單一受鎖資料庫，設定採世代 CAS。六色、三字型、介面主語言繁中，本機日期及文字顯示支援中英日，每週、雙週、每月或關閉，1–365 天。月底向短月最後一天收斂。手動開啟回看可更新邀請基準，無背景提醒。暫放和略過按實體 ID，不進預設候選。個別提醒至多 280 字，只對該理解可見，不進搜尋、傳輸或一般記錄匯出。移除後只有程序內復原，需再次 CAS。新修改、刪除或程序結束使舊復原失效。純文字草稿維持 A4。
7. **單片刻用途。** 正式服務在原生層鎖定 HTTPS Gemini generateContent，無重新導向、無代理替代、無回退。先以合成資料核對可用正式 model、費用資格及處理條款。舊 Pilot 的 gemini-3.1-flash-lite 僅為離線檢查基準。獨立 app 的 Android Keystore alias 及 noBackupFiles 鎖定包名。金鑰只供 native header，UI 僅有狀態、本人輸入、更新與清除。不得從舊 app 複製。日誌、錯誤、匯出、快照及測試不含金鑰或原始 provider 錯誤。
8. **揭露。** 每次預覽列目的、實際 provider/model、資料處理、版本、原文、作者及完整將送出的 body，無本機 ID、附件、提醒、草稿、隱藏歷史或診斷。單筆提問只帶所選片刻。再想想只帶同一片刻、原題與已存回答。B2 僅限原片刻、已存原題、本人已存回答、所選原觀察、同一暫時解釋、本人補充。缺解釋則拒絕此用途，不補造。單片刻另個角度與起草需新用途和明確選取，起草不夾帶編輯器原稿。每次一鍵同意送出。預覽 120 秒失效，8 KiB 請求、32 KiB 候選上限，超限拒絕。離頁、背景、取消、來源或金鑰變動使預覽及結果無效。送出前先以唯一 attempt 提交 consumed，未知即不送或不再送。網路不置於 SQLite 寫入交易。回覆後重驗綁定和引文。已送不承諾撤回。
9. **選擇性保存。** 文字分開列出「我的理解」「已留的問答」「這次的 AI 參考」。保留偏好只決定是否展開選擇，獨立顯示可逐項審閱的 AI 原文與來源。明確勾選且按寫明類別的保存按鈕才把已審參考與理解原子保存。取消保留不妨礙本人存理解。原題和回答經另外明確保存後可重讀，不自動呼叫。跳過、拒絕、無回應不可記為接受。被拒 AI 正文立即清除，無接受的輸出僅限活動會話，至多 24 小時。已耗用而未保存的請求僅保留最少非正文稽核 30 天，清理失敗保留錯誤類別並重試。
10. **作者與失效。** AI 觀察、回應與解釋只是 AI 參考，不自動成為 Evidence 或已接受假設。AI 問題和參考強制 ai，本人回答與補充強制 user，core_inputs 僅精確同來源，當次未保留部分標 session_only。起草以本文預覽、採用、復原分開。完整採用存 adopted_ai，採用再改存 assisted，另綁 attempt 和時間，未採用不持久寫入 AI 全文。本人可從空白重新自寫。任何保存皆不授權再次傳送。新參考的來源更正使其 invalidated，撤銷使用資格、移除生成參考正文及所有封包副本，已保存本人回答按原版本保留且標明舊依據。父片刻刪除須清除該範圍的問答及生成內容、引用、提醒依賴與派生副本。既有 Phase 3B 仍遵守 ADR-0009，不借用 16B。
11. **匯出。** 另准新身分提供明確觸發的可攜 JSON，涵蓋完整使用者記錄、作者、出處、歷史、決定、依賴、已清除標記與適用的實際傳輸鏈。原 A 身分仍禁匯出。匯出排除憑證、未送稿及已清除正文。先本機核對，明示外部副本無法撤回。不可用於還原。

## 後續保留門檻

ADR-0010 第 84–92 行與架構 12 第 37 行要求先實作、測試並由 Founder 人工驗證全部五項 13A。**現階段不要求預先核定 Phase 4 精確 schema。** 13A 通過後才可提交獨立 11B 核定。建議屆時另建正規化 hypothesis、revision、exact input、review event、attempt、依賴與清理表，禁止混用 core_records、一般 artifact 或舊 consent。僅已接受假設保留該次成功封包。16B 失效即移除所有來源副本並排除未來脈絡，保留政策允許的已接受文字與非內容標記。刪除則清正文。若新 schema 需更換測試身分的全新 profile，舊合成 profile 封存保全，不遷移。

架構 11 第 456 行 3B 目前排除一般理解。建議限未來明選、目前有效、本人自寫且已保存的理解作本人觀點。獨立標明作者，排除 AI 原文、assisted、adopted_ai、過時及已刪版本，不計事件、反證或計數，不展開其歷史。此方向須由 Founder 明示核定才可更動白名單。6A 採先列全組、逐項可讀排除、明按加入、保留手選且絕不遞迴。比較必須另行同意。兩個獨立事件至多作有限差異。重複或變化要求至少三個獨立事件、兩個本人所選時間點，且至少兩個各有相關已確認 Evidence 或已存本人回答。即使及格也可無結論。須提供實際支持、反例、替代解釋與未知，保留 14B 真實品質核驗。

## 替代與撤回

B 接受相同本機契約但保留 R0，避免復原前回寫風險，代價為崩潰後可能完全無法進入。C 暫不核定，現有資料與工程證據不動。排除共用舊身分、一般 JSON 偏好旁庫、把理解偽裝成片刻、以預勾代表接受、把匿名化當成外傳許可。撤回時關閉外送，保留讀取、刪除、查回及必要清理能力。不得把新庫降版、回填舊庫或把新權限套到 Pilot。
