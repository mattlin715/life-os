# Engineering Report

Status: completed_with_follow_up

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest implemented: a0d535f01c3cd201e604ad86c420ff29237cb0c49ae1201b89a8c1d9a0d27679
- Created at: 2026-12-02T15:31:47.208930+00:00
- Updated at: 2026-12-19T13:53:26.642899+00:00
- Accepted Android candidate: 11cf43bbf6b0b44b0fba7f779ff979f84b681fbb
- Normal APK source: 9404e2e10849efa43314109b9b4255dad3beab5a

## Implementation Summary

同一 mission 保留已接受 Linux x86_64 合成 host 與 Android A／Zenfone 10 限定成果。已同步工程來源，修正工程檢查對舊 Windows 套件與 Android 分流的相容性。本報告中的接受只涵蓋所列里程碑。Pilot 差異及正式 Theory Alignment Review 仍待獨立處理。

## Acceptance Record

Linux 候選 82e8b46765042856818f84db20437b0c6af8460d，接受登記證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。[原報告與完整授權](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-stage-20261202/linux-milestone-originals/ENGINEERING_REPORT.md) 連同舊事件及原始 logs 維持歷史版本。

> 我接受候選 `82e8b46765042856818f84db20437b0c6af8460d` 的 A-F1 限定 Linux x86_64 合成 host 成果，包括已關閉的 F1–F3 及來源數量邊界補證，接受既有證據所列限制與舊 unknown-journal recovery not_run。此接受不包含 Windows canonical、Android／裝置、完整 A 產品能力、production、ADR 接受、workflow completed、merge 或 release，也不單獨授權任何操作。 &#x20;

以下逐字保留本輪 Founder 所附接受、人工確認及轉交的獨立結論。另存完整訊息 FOUNDER.txt。

Founder 接受紀錄
本訊息再次明確確認：
Android A／Zenfone 10 限定工程成果已由 Founder 接受。

接受對象為：
11cf43bbf6b0b44b0fba7f779ff979f84b681fbb
接受範圍包含：
- Android A 離線合成候選核心工程。
- Zenfone 10 最小操作旅程。
- Fresh initialization。
- 保存、修訂、刪除與新程序讀回。
- B1 生命週期、保存及 receipt 補證。
- B2 限定 R1 Android 平台補證。
- 正常版0.3.15同簽更新、冷啟動及資料保全。
- 正常版首頁人工確認。
保留原有全部失敗、證據限制及未驗項目。

本次接受不等於完整 v15、Windows canonical、Pixel 7、production、真實資料、B 真實 AI 或其他未核定能力的接受。
Founder 正常版人工觀察原文
手機上的 Life OS 正常顯示「今天」頁面，且原有片刻仍然可見，沒有儲存錯誤

Reviewer 最終獨立審閱原文
是。Android A／Zenfone 10 的 B1＋B2 補證，已足以支持 Founder 接受本階段限定工程成果。

本次獨立審閱通過。沒有發現仍阻擋限定成果接受的必要缺項，也不建議再要求你操作手機或重跑九組案例。

可以開始下一階段 v15 產品開發規劃。

## Existing System Areas Inspected

正式 mission、Product Review、Engineering Plan、工程角色、workflow contract 與驗證入口，Windows Founder 打包契約，A／v5 純抽取界線，Android native、前端及封裝，R3 封存與治理 receipts。依 Constitution、Book Zero、既有 Product Harness 與 ADR 邊界，保持 We Build Mirrors, Not Oracles。

## Files Added

相對正式 23 起點，新增 19 份一般來源／測試及 41 份隔離平台測試，另新增 scripts/founder-repository-inputs.json。同步明細及雜湊見本輪 sync74.json、changes.json。候選已包含先前 A-F1 的 schema、writer、API 與測試。

## Files Modified

14 份原有工程檔案先按受審版本替換。另調整 Windows 套件契約與測試、M1／M2-A／M2-C 契約測試、Windows 與 Android 文件及測試 README。兩份文件與 74 份清單重疊。共 81 個工程路徑有差異，另有本報告及正式操作產生的控制面紀錄。與受審候選的九份工程差異均屬驗證或文件。產品來源及 lockfiles 與受審候選相符。

## Files Deleted

無。未移除歷史證據、產品來源或控制面材料。

## Behavior Changed

A-F1 完成先行 v5 抽取等價性及 A 獨立交易。Android P0 至 P6 提供私有根准入、ARM64 非 test 編譯、13 個固定 IPC、片刻、自寫理解、修訂、後來片刻、精確來源導覽、刪除預覽、查回與結案。保存時鎖定本次編輯。原生 owned job 在 UI waiter 消失時仍持有資源。本輪 Pilot 保持產品語意，僅調整歷史驗證相容性。

## Data Model Impact

保持 A schema 15001、A／v5 分離、author=user、首版有效 start、後續全 removed 可修訂、1–32 來源含 removed、精確 revision／ordinal、CAS 與 handle 限制。Tx P 只記非正文 pending，單一 Tx E 原子提交業務。最多 64 筆未結案與一筆 pending。unknown 不重送，op_id 不作 mutation。

## Migration Impact

僅合成資料。無真實遷移、同步、匯入或通用修復。既有 v5 Migration 合成等價測試保留。固定根空白初始化與專屬歷史 pending 補完分開，未知、部分或 sole-lock 狀態保全拒絕。

## Provenance Impact

保留 native 身分、Android 系統別名核對、原鎖、S0 零開庫與 S3 完整後驗。receipt 本身不授權開庫。保留同 UID 合作 writer 邊界。精確來源、removed 與理解刪除行為依既有契約。

## Historical Context Impact

保留 Linux 原件、先前事件前綴、R3 archive、治理 receipts、原處置證據及未決 schema。活動任務不繼承其他 sprint 的授權或 PASS。舊 unknown-journal recovery not_run 與新 Android 自然 journal 實測各自保留。

## Consent Impact

只用合成 fixture。保存與使用者確認結案分開，未增加推論、同意範圍或真實裝置操作。

## Provider Transmission Impact

Android A 使用離線嵌入資產及獨立 capability。正常版檢查未見 INTERNET 或診斷 chunk。未納入 provider、B 真實 AI 或金鑰操作。M2-D／036 STOP 維持。

## Tests Added

保留 Linux F1–F3、A-X10、fresh、IPC、UI、B1／B2 補證。本輪新增五組 Founder 套件邊界案例，覆蓋乾淨、修改、刪除、鄰接與 staged、精確 untracked、內容及清單漂移、硬連結、身分、NSIS、schema 及嚴格 CLI。另補 Android 兩支入口插入命令及投影可見性負例。原 v5 hash 及產品 assertions 保留。

## Tests Executed

- 既有 Linux 抽取前後 caller 各 146 次，含跨 feature 重複。A-X10 後 host 30 passed、1 ignored helper，targeted 2 已含於 30。原 GLib exit 101、計數器 exit 3 及更正保留。
- 既有 Android 初期受影響 host 42、M2 caller 12、前端 23、Linux browser fixture 13，依批次判讀。[原命令與限制](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-stage-20261202/INDEX.md)。
- [Zenfone 10 補證](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-zenfone10-20261218/INDEX.md)沿用 Proof r5 的 11 組及 r8 的 4 組。UI 0.3.11 一組、0.3.12 七組及 0.3.14 最後一組裝置內觀察，各自保留外部狀態。未宣稱單版九組全通過。
- 本次 Debian Linux x86_64、Node 24.18.0 與 PowerShell Core 7.4.13。node --test scripts/<name>.node-test.mjs 分別執行 founder-dogfood-package 31、founder-schema-v5-candidate-package 1、ordinary-schema-v5-review-package 3、android-m1-contract 9、android-m2a-contract 11、android-m2b-contract 11、android-m2c-contract 21。共 87 passed，均 exit 0，無 skipped。八項 node --check、原 verify.ps1 Markdown 區塊、git diff --check 與登記前 workflow validate 均 exit 0。詳 test-runs.json 及 logs。未重跑已結案裝置或整輪 Linux／v5 基線。

## Verification Results

原 package CLI 在同步前拒絕 39 路徑，同步後 99，新增清單後 100，exit 1 均保留。倉庫測試另核對 82 份 Android 工程及 17 份受保護 R3 材料，僅准確切路徑、單一連結與 SHA-256 相符的未追蹤檔案。清單本體另外固定雜湊。未放寬實際 Founder 打包。初次 Markdown 失敗改固定連結。M1／M2-A 定位錯誤與 M2-C 舊 hash 不符均保留，現以原 dispatch 及兩個 pub(super) 精確差異回核。
Windows 完整 canonical 未執行，repository_verify、manual_ui 正式欄位均 not_run。Linux pwsh 用於受影響檢查，沒有 Windows PASS。正式 Theory Alignment Review pending。

## Manual Verification Required

[0.3.9 空白資料根](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-fresh-device-20261215/INDEX.md)涵蓋原授權更新清資料後初始化、最小保存、新程序讀回。停止前配對保存快照缺件。0.3.15 同簽更新、一次冷啟動、兩次取樣原鎖及四時點三檔逐 byte 相同。6 筆片刻、2 份理解、6 個理解版本、27 筆操作 receipt。[首頁人工確認](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-normal-ui-confirmation/INDEX.md)為文字，無新截圖或 DOM。不要求重做已接受操作。Pixel 7 另列未驗。

## Documentation Updates

更新兩份 runbook、平台 README、來源及驗證索引。9,897 份候選額外證據按固定版本引用，不回填正式目錄。Mission Mode 依 Founder 本次協作授權試行，未變更治理契約。

## ADR Impact

沒有變更 Constitution、Product Harness 或 ADR。ADR-0013 Proposed，原 R3 schema 未決。

## Deviations From Plan

歷史建包前置、AGP 預設工具、初次編譯錯誤、保存中草稿、離線 protocol、系統路徑、鎖、初始化、原子發布等失敗保留原始證據。早期部分命令來源清單、中間 P2 來源與首次 browser 失敗截圖仍缺。保留 R07_RACE 初次失敗、r10 空 ledger 與離線對帳、r11 計數誤判、r12 最後 PNG 缺件及 finish 時 Binder DeadObjectException、ADB exit 255 和控制器 STOP。先前 ADB 衝突及修正亦分列。未以後續結果覆寫。Pilot 中間測試先拒絕變更清單而錯誤文字不同，改為先拒絕受追蹤修改與刪除。

## Known Limitations

Windows canonical、Pixel 7、跨平台斷電、完整 accessibility／字體／多裝置、完整 v15、production 與真實資料未驗。A 專屬離線問答 adapter 留作相容性欠項，B 真實 AI 在範圍外。

## Remaining Risks

診斷 runner 斷線起因與裝置差異仍有風險。未把該歷史失敗推論為正常 APK 缺陷。未證明所有 API／檔案系統都支援原子發布。Windows 移交必須核對相同 HEAD、原始 bytes 與 working-tree digest。

## Git State

活動 checkout /workspace/r3-governance-source，branch codex/r3-gov-01-governance-candidate，原 index 保持。受審候選 11cf43bbf6b0b44b0fba7f779ff979f84b681fbb。隔離發布 branch codex/android-a-closeout-harness-pilot 根控制面為歷史 R3／56。正式控制面僅由原 checkout 的官方入口推進，發布不會切換正式 branch。

## Engineer Completion Status

completed_with_follow_up。限定成果已接受。正式 validation 之後仍需真正的 Windows canonical 結果、正式理論審閱與獨立終態操作。未授權 completed、archive、merge、release 或啟動新任務。

## Verbatim reviewer terminal corrections

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Local APK identity

com.lifeos.review.v15.a，ARM64，0.3.15／vc16，34,732,766 bytes。SHA-256 659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83。Git config 0.3.11／vc12，隔離正常鏡像只覆寫兩個版本欄位。244 筆建置輸入已比對，其中 238 份與正式工程來源直接相符，五份為生成資產，一份為封裝 override。本輪沒有重建 APK。

## Windows canonical 雲端驗證修訂 1

以上 Pilot 結果與 not_run 為 sequence 25 歷史快照。2026-12-19 首次 Windows Server 2022 x64 [run 50491489088](https://github.com/mattlin715/life-os/actions/runs/50491489088) attempt 1，正式來源還原及前後 1,246 份核對成功。原完整命令 exit 1，workflow 契約測試 47/99 通過，52 項均在 POSIX signal 比對失敗。Windows 子程序為 status 1、signal null，後續步驟未執行。sequence 26 登記 failed，27 進入 bounded revision，28 回到 implementation。

限 scripts/ai-workflow.node-test.mjs 的合成子程序。Windows 須同步觀測該 PID、SIGKILL、精確斷點與原生自我終止呼叫，且不得返回，不接受一般 exit 1、錯誤、錯誤 PID、錯誤斷點或假成功。POSIX 的 SIGKILL 與原復原、保全及拒絕 assertions 保留。未修改工作流程引擎、verifier、產品或契約。Linux Node 24.18.0 命中 5 個直接測試及 1 個 Founder 倉庫契約，均 exit 0。最終 Windows 結果以新驗證事件及獨立 run 證據為準，未自動進入理論審閱。

## Windows canonical 雲端驗證修訂 2

[第二次 Windows run 50492738759](https://github.com/mattlin715/life-os/actions/runs/50492738759) attempt 1 使用 validation／30。原完整命令 exit 0，100 項 workflow 測試、87 項契約、613 項 Vitest 及 Rust 各組均執行。執行後逐檔檢查 exit 1，整體 job failure。首個不符為 src-tauri/gen/schemas/capabilities.json。未據此登記驗證。sequence 31 開始第二個 bounded revision，32 回到 implementation。

Tauri 的受追蹤生成清單少了已核定的 v15-understanding-a 宣告。僅同步由現有 capability 派生的 Android 條目。既有條目完整原樣保留，新條目僅 main、Android、permissions 為空，與 Windows 產生值及既有正常建包目錄逐 byte 相同。未改動授權、handler、產品來源宣告或資料 schema。Linux 受影響檢查 3+1，均 exit 0。後續仍要求在全新 Windows runner 重跑完整原指令，對所有 1,246 份來源做前後核對。以官方 verification 事件及獨立證據索引為準。
