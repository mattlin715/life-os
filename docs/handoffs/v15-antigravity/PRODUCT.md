# 產品脈絡、決策與回歸重點

[交接首頁](README.md) · [工程操作](ENGINEERING.md) · [Android 簽章](ANDROID_SIGNING.md)

Life OS 讓人從自己的片刻中辨認經驗、提問、留下理解，再帶回生活。**We Build Mirrors, Not Oracles.** AI 可以提出暫時觀察和反例。本人有權不同意、改寫、只寫自己的理解或離開。AI 不得替使用者診斷、判定人格或宣稱人生規律。

先讀 [貢獻指南](../../../AI_CONTRIBUTOR_GUIDE.md) 的首次閱讀路線、[憲章](../../00_Constitution.md) 與 [概念權責索引](../../00_Index.md)。調整 AI 前回到 [記憶](../../06_Memory.md)、[反思](../../Reflection.md)、[AI](../../09_AI.md)、[隱私](../../10_Privacy.md)、[Harness](../../appendix/Harness.md) 和 [ADR](../../adr/) 0005、0007、0009–0012。ADR-0013 仍為 Proposed。個別實驗核定不改變 ADR 的狀態。

## 畫面應該跟誰對照

[Design Review 02 原始 v15 HTML](../v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html) 存在 Git。固定 SHA-256 為 `91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96`。另見 [原件走讀](../v15-cloud-20261126/03_PROTOTYPE_WALKTHROUGH.md)、[早期決策](../v15-cloud-20261126/02_DECISION_LEDGER.md) 及 [Exact02 交易與復原](../v15-cloud-20261126/originals/exact-design-02/02_TRANSACTIONS_AND_RECOVERY.md)。

早期 Full 共用 Core 的入口與桌面樣式，導致畫面階層、文字、間距和按鈕偏離原件。現在從 `src/main.tsx` 的 Full 分支進入 `src/android-v15-full/v15/activity.mjs`。改 UI 要先確認實際啟動這個入口。手機上的「Life OS Core」是本查核包名稱。

- 先定位 [21 頁與使用情境](../../validation/v15-parity/CASES.md)、[71 個具名操作](../../validation/v15-parity/ACTIONS.md)、[條件分歧](../../validation/v15-parity/BRANCHES.md)、[逐步操作](../../validation/v15-parity/STEPS.md) 和 [頁面圖](../../validation/v15-parity/PAGES.md)。以相同合成資料、視窗、字型和狀態重走 V01–V15、W1–W11 相關路徑。舊圖反映各自提交，不能證明目前完全一致。
- 核對字句、顏色、字重、行距、按鈕位置、折疊、鍵盤、返回、空狀態、錯誤、恢復及長文。保留原件行為，差異須能指出後續本人決策、真實資料或安全要求。不要自行補頁面或重複入口。原件的固定故事、日期、快速填入及預寫 AI 答案只供對照。
- 已確認的偏好包括把冗長分享說明收納、保留每次送出的明示選擇、選取列能辨識首句、日期條件有即時回饋、理解能看當時的片刻和理解、更新理解直接進入可編輯狀態。管理片刻專注編輯與刪除。遇到落差先重現，不能把偏好本身當成驗證通過。

## 決策時間線

| 階段與原始記錄 | 對今天的意義 |
|---|---|
| Core `c13bcecc` → `6fc57e41` | F1 未知結果凍結送出內容，保留查回，不能推斷未保存或自動重送。F2 提出與確認放棄分開，確認綁草稿和內容。F3 引用從現行轉歷史或被移除要重新檢視，無自動重綁。保留 receipt、版本、CAS、Tx P／Tx E 與限定 R1。 |
| [Full 01 A](../../validation/v15-full-a/V15-FULL-01.md) | 由離線 Core 擴至隔離 15002。3B 只讓當前純本人自寫理解作觀點，6A 是列明並可逐項排除的批選方向。兩者不構成廣泛歷史外送許可。 |
| [Full 02 A](../../validation/v15-full-02/V15-FULL-02.md) | 全新合成 15003 加入本人選填條件、顯示偏好及審閱事件。不要拿前一 Mission 的限制覆蓋已核定的 Full 行為。 |
| [13A 畫面](../../validation/v15-parity/README.md) → [選取與更新](../../validation/v15-repair/README.md) → [問答及思考紀錄](../../validation/v15-thought/README.md) | 修正日期、選取、回看、分享與更新路徑。已留回答和 AI 觀察分開顯示，避免製造空的思考紀錄。 |
| [查找](../../validation/v15-tag-choice/README.md) → [分類調整](../../validation/v15-classify/README.md) → [13A R6 A](../../validation/v15-11b/V15-FULL-13A-R6.md) | 主題、情緒、關係、價值衝突由本人本機選填，不推論或送模型。查找列已有標籤，AA、AAA 各自精確匹配，複選取聯集。①與②本人通過，⑤只確認完整匯出操作。③出處與依賴、④更正與清除僅本次工程代驗。匯出沒有提供換機匯入。 |
| [11B A](../../validation/v15-15004/V15-FULL-11B.md) · [契約](../../validation/v15-11b/CONTRACT.md) · [驗證](../../validation/v15-11b/VERIFY.md) | 僅新建隔離合成 15004，已核准試驗安裝在各版本間續用。沒有開啟正式 14B。保留 15B、16B 生命週期與失效清除條件。不得遷移既有庫、開 R3、重啟 M2-D／036 或改舊信任根。 |

## 受限 Gemini 試驗的修正歷程

下列三個 SHA 依序指向產品、證據、正式登記。以附檔 [核對程式](verify_handoff.py) 確認它們在同一歷史，合計 129 筆檔案摘要。各版只延續當時獲准的用途。

| 版本 | 三份提交 | 使用者問題及改動 |
|---|---|---|
| [vc22](../../validation/v15-14b-trial/README.md) | `b52ff738` · `63f4f331` · `531ba706` | [初次核定](../../validation/v15-14b-trial/V15-FULL-14B-TRIAL.md) 原裝置、合成資料、有限次數的單片刻試驗。 |
| [U1 vc23](../../validation/v15-14b-u1/README.md) | `5a86f28c` · `c2cf6255` · `0b3420f3` | [核定](../../validation/v15-14b-u1/V15-FULL-14B-TRIAL-U1.md) 修正帶著回答再看的回覆契約與拒收提示，沿用已綁定的安裝。 |
| [U2 vc24](../../validation/v15-14b-u2/README.md) | `388e8f20` · `2d433942` · `4b13d72a` | [核定](../../validation/v15-14b-u2/V15-FULL-14B-TRIAL-U2.md) 讓等待狀態可見，選項隨 AI 問題產生，可自由作答。寫理解時可同頁參考。 |
| [U3 vc25](../../validation/v15-14b-u3-capacity/README.md) | `8b64f65d` · `18d4a495` · `550d147d` | [原核定](../../validation/v15-14b-u3/V15-FULL-14B-TRIAL-U3.md) 及其後 [容量修訂](../../validation/v15-14b-u3-capacity/FOUNDER_DECISION.md) 開放範圍內的明選多來源三輪對話。移除 8,192 bytes／tokens、本機分詞器證明與固定輸出長度。早期受阻報告不再是交付前置條件。 |
| [U4 vc26](../../validation/v15-14b-u4/README.md) | `be4d5a21` · `40335db7` · `83a66342` | [核定](../../validation/v15-14b-u4/FOUNDER_DECISION.md) 分開服務長度、回覆格式、出處及其他錯誤。依實際選取約束回覆，避免引導使用者無故重設金鑰或減少片刻。 |
| [U5 vc27](../../validation/v15-14b-u5/README.md) | `b2415c84` · `2ec98bc1` · `eb860e40` | [核定](../../validation/v15-14b-u5/FOUNDER_DECISION.md) 移除模型逐字重抄本人補充的要求，容許出處回傳順序、問號形式和暫時語氣的合理差異。 |

## 維護時最容易混淆的行為

1. **付款、傳送與保存分開。** BYOK 讓本人決定分享量，試驗仍限原額度與零額外費用。實際分享數量及用量提醒放在同一確認頁。每次使用前須能返回調整。不得截斷、代為摘要、拆批、換模型、背景送出或自動重試。
2. **單片刻與多來源不同。** [單片刻 AI 參考預設勾選](../../validation/v15-15004/README.md) 限符合條件的這版回應，按「留下這份理解」才保存，可取消勾選。只有提問與已存回答時不補空白觀察。多來源三輪對話只在前景參考，不新增可持久化的補充或分析封存。留下的個人理解仍由本人決定。
3. **以本人已確認的原文為準。** 第一輪明選來源。第二輪送已確認的原文與本次補充。第三輪帶入上次補充須另勾選。不同輪不自動夾帶 AI 原文。理解是當時的看法，不能把它算成另一件事件或自動外送其母片刻。預覽、閱讀及撰寫參考取用同一份已核對的本人補充，保留空白和換行。
4. **驗證目的是保護來源。** 每項選取仍須有正確角色、唯一識別碼和可唯一定位的逐字引文。可恢復選取順序，拒絕漏項、重複、捏造或失效來源。多輪參考從該輪開啟起最長 15 分鐘，切背景、離開或失效提早清除。不可為方便重試而把補充寫入日誌或跨程序草稿。
5. **外送容量與本機資料契約不同。** 15004 理解最多 32 個直接片刻來源，理解正文和問答紀錄各有 32,768 UTF-8 bytes 的保存界線。舊封存另有歷史格式。不得把這些限制套回 Gemini 輸入。完整保存有困難時應保留本人選擇並說明，先評估後繼契約。未核准在裝置做不可逆轉換或匯入。
