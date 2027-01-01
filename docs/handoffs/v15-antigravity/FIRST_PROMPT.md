# 給 Google Antigravity 的首次接手指令

請將以下整段貼到新工作區。這次只授權讀取與核對。後續產品任務另行指定。

```text
請用繁體中文接手 Life OS v15 Android Full Experience。這一輪先做唯讀交接盤點，不要修改、提交或發佈產品。

GitHub 為 mattlin715/life-os，唯一接續分支為 codex/v15-android-full-experience。若尚無 checkout，使用已授權的 GitHub 身分將該分支完整 clone 到新目錄。若現有工作區有未提交內容、分支不符或歷史不完整，保留原狀，不要 reset、覆蓋、強推或自動合併。

先讀 AGENTS.md、AI_CONTRIBUTOR_GUIDE.md 及其首次閱讀路線，再讀 docs/handoffs/v15-antigravity/README.md、PRODUCT.md、ANDROID_SIGNING.md、ENGINEERING.md。依 .ai/README.md 核對 .ai/workflow 下的 CURRENT_MISSION、WORKFLOW、WORKFLOW_STATE、EVENTS、ENGINEERING_REPORT，以及 docs/validation/v15-14b-u5 的核定與證據。歷史 prompt 和提案只供追溯。

從 repo 根目錄逐項執行並報告結果。Windows 沒有 python3 時可使用 py -3。
git status --short --branch
git branch --show-current
git rev-parse HEAD
git ls-remote origin refs/heads/codex/v15-android-full-experience
git merge-base --is-ancestor eb860e408e4fcb0a15fb7493ed136933c915a623 HEAD
git diff --stat eb860e408e4fcb0a15fb7493ed136933c915a623 HEAD
python3 docs/handoffs/v15-antigravity/verify_handoff.py
node scripts/ai-workflow.mjs validate

eb860e40 是 U5 工程登記基準。交接文件另有更新提交，請核對遠端最新 HEAD，勿回退。原流程沿用 v15-android-core-experience，當時為 implementation、sequence 105、review_cycle 2。若有後續事件，先讀差異再依最新合法狀態報告。尚未確認舊端停止寫入之前，不接管正式 writer。不可手改 state、events 或治理工具。

最近交付 0.4.8／vc27，尚待本人實機查核。請分別說明原 APK 公開憑證、下一版原簽署端能否延續、原裝置試驗授權與 BYOK 的判斷依據。沒有實檔或保管方證據就標記未驗。不得搜尋、讀取、匯出或索取私鑰、金鑰、授權字串或私人資料。不要連接手機、安裝、清資料、簽署、下載 APK、呼叫 Gemini 或消耗額度。U5 只核准原裝置 vc26 到 vc27 一次更新，限合成 15004，台灣時間 2027-01-03 23:33 截止，跨版合計 48 次，零額外費用，每輪本人同意。保留正式 14B、15B、16B 和其他門檻。

請回報本機與遠端 SHA、六版 129 筆核對結果、正式流程、最近修正與尚待本人確認事項、環境缺口、簽署風險，以及下一個可安全執行的離線工作。交代如何保持原始 v15 HTML、U3 容量修訂和 U5 補充原文規則。缺工具請列出，不要自行變更環境。只集中提出真正必要的問題，完成盤點後等待我指定下一個任務。
```
