# Life OS v15｜Codex → Google Antigravity 開發交接

交接基準為 2027-01-01 UTC 的 U5 工作流程登記。這是工程導航文件，沿用 [AGENTS.md](../../../AGENTS.md) 與 [文件權責索引](../../00_Index.md)。產品定義、ADR 狀態、試驗授權及工作流程均未變更。

**接手目標**　先核對來源、保住手機資料與簽章延續能力，接著依 Founder 下一步指示接續 Full Experience。最近已交付 0.4.8／vc27，尚待本人實機查核。沒有核准 vc28、延長試驗或正式啟用 14B。

| 想處理的事 | 先讀 |
|---|---|
| 第一次開啟 Antigravity | [可直接貼上的指令](FIRST_PROMPT.md)，先做唯讀盤點 |
| 舊 Cloud 將停用，或需要確認原地更新能否延續 | [Android 簽章與原裝置延續](ANDROID_SIGNING.md)，優先確認原簽署端的保管與可用性 |
| 理解產品、原型差距、Founder 決策與歷次修正 | [產品與決策](PRODUCT.md) |
| 追問題、建置、重現測試、核對 APK 與提交證據 | [工程操作](ENGINEERING.md) |
| 在新機器交叉驗證六版原始碼 | [只讀 Git 核對程式](verify_handoff.py)，Python 3 標準庫，詳見下方 |

## 唯一接續分支

GitHub [mattlin715/life-os](https://github.com/mattlin715/life-os/tree/codex/v15-android-full-experience) · `codex/v15-android-full-experience`。不要從 default branch、舊 Core 分支或 APK 檔案還原程式。若已有任何本地改動，先保留，不覆蓋現有目錄。

新目錄初次取回用完整歷史。Git 認證由持有人在本機完成。不要把 token 寫進 URL。

```bash
git clone --branch codex/v15-android-full-experience https://github.com/mattlin715/life-os.git life-os-full
cd life-os-full
```

已開啟正確 checkout 時直接從這裡開始。在 Windows 可用 `py -3` 替代 `python3`，建議初次 checkout 保持 LF，避免跨平台換行干擾檔案雜湊。

```bash
git status --short --branch
git branch --show-current
git rev-parse HEAD
git ls-remote origin refs/heads/codex/v15-android-full-experience
git merge-base --is-ancestor eb860e408e4fcb0a15fb7493ed136933c915a623 HEAD
git diff --stat eb860e408e4fcb0a15fb7493ed136933c915a623 HEAD
python3 docs/handoffs/v15-antigravity/verify_handoff.py
node scripts/ai-workflow.mjs validate
```

檢查每個 exit。`merge-base --is-ancestor` 成功時沒有文字，exit 0。遠端分支與本機 HEAD 應相同，交接文件的提交會比下表的登記更新。正確接手這份快照時差異僅含本交接目錄。日後有新提交先閱讀差異與最新事件，勿 reset 到舊 SHA。若遠端無法存取，只能回報本機可驗範圍。核對工具從 Git 物件讀取原始位元組，避免拿最新工作樹冒充每版來源。它不查遠端、私鑰或裝置，也不取代官方 validate。

| 角色 | U5 固定來源 |
|---|---|
| APK 產品來源 | [b2415c8427f5e35e0312c18cb806d2b654d87aa3](https://github.com/mattlin715/life-os/commit/b2415c8427f5e35e0312c18cb806d2b654d87aa3) |
| 工程證據與畫面測試等候修正 | [2ec98bc1eaa7faaf3fb9b7b5ca4cf58e740caa19](https://github.com/mattlin715/life-os/commit/2ec98bc1eaa7faaf3fb9b7b5ca4cf58e740caa19) |
| 工程報告及正式登記 | [eb860e408e4fcb0a15fb7493ed136933c915a623](https://github.com/mattlin715/life-os/commit/eb860e408e4fcb0a15fb7493ed136933c915a623) |
| 事件 | `v15-android-core-experience:0105` · `e53a17ad27f41500bb8a911efe9b129cf7fe95efcaa089dac9ee0157efed8a92` |

## 正式工作流程

[Current Mission](../../../.ai/workflow/CURRENT_MISSION.md) 記錄當初擴大範圍的背景。沿用 `v15-android-core-experience` sprint ID 和 Core 名稱是既有決定。以 [WORKFLOW_STATE](../../../.ai/workflow/WORKFLOW_STATE.json)、[EVENTS](../../../.ai/workflow/EVENTS.jsonl) 和 [Engineering Report](../../../.ai/workflow/ENGINEERING_REPORT.md) 核實目前階段。交接點為 `implementation`、sequence 105、review cycle 2、`senior_product_engineer`，報告 `in_progress`。目前無待解的流程決策，不代表額外產品權限。

- 先指定單一可寫 checkout。切換主機時停止前一端寫入，確認無尚未 push 的工作和並行 agent，完成上述核對後才接手。其他副本只作閱讀或隔離測試，不從測試副本推進流程。
- 按 [.ai 導航](../../../.ai/README.md)、[WORKFLOW](../../../.ai/workflow/WORKFLOW.md)、[產品審查](../../../.ai/workflow/PRODUCT_REVIEW.md)、[工程計畫](../../../.ai/workflow/ENGINEERING_PLAN.md) 和最新報告執行。只由官方 CLI 依當下 sequence、gate 和授權登記。禁止手改 state、events、治理工具或降低門檻。不因換工具消耗 revision cycle。遇到 `human_decision_required` 只提出需要本人裁決的選項。
- 舊 Core 的 `6fc57e41` 和 verification 分支 `09811c82` 是歷史來源。不要將舊 formal 快照、歷史 PASS 或舊分支根目錄還原到現行 checkout。歷史交接包內的任務和 prompt 只用來追溯。
- 禁止更動 main／develop、force-push、清除他人改動、擅自合併或發布。不代 Founder 接受、不宣布 Theory Alignment Review approved、completed 或 archive。

## 接手後的優先順序

1. 確認 Git 與正式流程一致，單獨標記「舊 APK 簽章已驗」和「未來簽署能力待保管人確認」。未核實前保留舊環境，不制定需額外付費的保管承諾。
2. 先看 [U5 裝置步驟與限制](../../validation/v15-14b-u5/README.md)。若本人願意且原授權仍有效，僅由本人操作原合成裝置，確認實裝版本、用量延續及第二、三輪體驗。額度及截止依裝置與規則，不能從 Git 推知餘額。
3. 用 [14B 空表](../../validation/v15-11b-trial/14B.csv) 和 [S1–S3 及變體](../../validation/v15-11b-trial/stories.csv) 整理尚缺證據。六項三語共 18 格，另有故事及反例。不要把舊提案、空表或工程示例當本人 PASS。只在既有許可內檢查可做項目，缺真機、授權或費用條件就如實列缺口。
4. 依回報做合成重現及最小修正。正式 14B、15B、16B 仍保留。真機 Keystore、檔案匯出、生命週期、實際模型、三語及新版 Windows canonical 的缺口須分列。終版依正式 gate 綁定精確來源，再進入獨立審查與 Founder 查核。

Git 留有版本化程式、決策、測試及交付證據。舊聊天、原 Cloud 快取、簽署能力、手機內容、Gemini 金鑰及 Drive 權限不會隨 clone 轉移。交付 APK 仍在原受限 Life OS APK 資料夾，按 [檔名與雜湊](../../validation/v15-14b-u5/delivery.txt) 核對，不開放公開分享。
