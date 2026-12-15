# Founder execution authorization — conversation transcription

Received 2026-12-16 (Asia/Tokyo). This is a transcription of the authorization message, not a provider message export. Markdown escaping/wire bytes are not represented as an original uploaded file. No additional authority is inferred.

---

我核定「Android A B1＋B2 最小補證執行方案 r1」，以 `2e9a9768a6a650b6e718c1df5102a52fed454cea` 及其綁定的 0.3.9 為基準，授權工程依本方案完成 Zenfone 10／API35／ARM64 的限定補證。

**工具與接線：**允許在隔離 Cloud 工作位置建立必要的 Windows 控制器、instrumentation、ARM64 原生測試入口、非 exported worker、測試專用 checkpoint及觀測。沿用指定工具鏈與現有產品 lockfiles；允許取得隔離測試專案必要、明確固定版本的工具／依賴。不得修改 CI、verifier或既有 gate 求 PASS。測試不另寫較寬鬆的 verifier／writer，不改正式身分、schema、交易／恢復契約；測試 hook 不進正式產品 handler。

**建包與來源：**優先保留現有 0.3.9 不變，建立旁掛 instrumentation及隔離 Platform Proof APK。若實證旁掛方式不足以取得必要觀察，允許本方案所述最小純抽取或有界診斷候選；同 package 更新必須同簽章、較高 versionCode及保留資料。允許為必要修正或移除診斷接線建立較高版本正常候選。每個新包獨立保存來源差異、測試、manifest／權限、簽章及 hashes；不把診斷包或新包當成原 0.3.9。原 APK、失敗包與原始證據不改寫。

**裝置與資料：**允許經既有 Windows ADB，重新核對目標 serial、API、ABI、user/profile、package、簽章／APK、UID與既有資料後，安裝本次具名測試包並執行本方案。允許僅對 Life OS及本次測試 package 做背景／返回、Activity 重建、指定程序啟停與受控中止、必要的 instrumentation／原生／畫面／log 診斷。Cloud 不假定具備直接 USB 連線，由 Founder執行一次已核 hash 的控制器配合。

現有資料全部受保護；僅本輪明確登記的新合成 IDs及隔離測試 fixture 可供保存、修訂、刪除、結案及故障注入。允許中止本次擁有、PID／birth／UID已核對的 worker；必要時按案例停止／重開具名 Life OS package。不得清除或卸載主 App、降版、改簽章、碰其他 App、真實資料或任意程序。不得刪除未知材料或唯一復原副本。

**證據與發布：**允許保存實際命令、版本、命中、exits、完整失敗、checkpoint、native／DB／journal／receipt／檔案身分／hashes、DOM及必要畫面。允許沿用 `codex/a-android-synthetic-candidate` 追加本輪必要來源／測試／文件／證據，stage／commit／push；不得改寫舊歷史或修改 develop／main、merge／release。必要 APK及校驗檔可直接上傳已核對的受限制 Drive 資料夾 `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`，不包成 APK ZIP、不改分享權限。公開 repository 的序號／個人資訊依既有方式去識別，保留原件與逐檔對照。

**續作與停止：**核定後可依案例順序完成整組補證，不需逐項再請 reviewer或 Founder批准。允許在既定語意內修復例行工具、建包、UI／IPC及平台接線缺陷，保留原失敗並做受影響回歸。只有涉及信任模型、schema、交易／恢復契約、真實資料、安全設定、額外費用或超出上述操作權限時，停止受影響路徑，保全並集中提出所需決定。not_hit只可按方案用新 fixture 有界重試，不重放未知 mutation。

Windows canonical、Pixel 7、A 專屬離線問答 adapter及 B 真實 AI仍分列。正式 `/workspace/r3-governance-source`、R3 archive／receipts及既有變更保持原狀；不回填候選來源、不登記 approved、不推進 workflow／completed／archive、不接受 ADR。交付補證候選供獨立審閱，發布不等於成果接受。
