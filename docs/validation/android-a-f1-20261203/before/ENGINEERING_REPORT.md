# Engineering Report

Status: in_progress

- Sprint ID: a-f1-host-feasibility-20261128
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 0e8e464c2a6057ec557f315571f3e9e0c80f550f
- Working-tree digest implemented: 5e70a3aaf421f345d7191f120413cd5bd66e3fddd15919be9276498ae35e8b07 (official read-only repositorySnapshot, frozen source; workflow excluded)
- Created at: 2026-12-02T15:31:47.208930+00:00
- Updated at: 2026-12-02T17:34:54.190945+00:00

Allowed final status: `completed`, `completed_with_follow_up`, `human_decision_required`, or `failed`. Current report remains in_progress.

## Implementation Summary

Android A r1 +兩段 reviewer原文已正式納入並依Founder本次授權登記；同一mission保留Linux接受原件。P0 Linux新程序准入先暴露2項失敗再修正；P1非test ARM64 A編譯；P2固定13 IPC與typed API；P3最小合成UI；P4業務／結案分流；P5本地debug APK已建置與靜態檢查。P6裝置未具體提供，not_run；不是Android成果接受或完整交付。

## Existing System Areas Inspected

a_f1_host/transactions、schema_v5_migration/experience_write私有橋、Android native入口、Tauri2.11.5 Android PathPlugin與生成模板、React/Vite、既有Android建包基礎；保留A1–A4、Exact02、限定R1。

## Files Added

a_f1_api.rs、a_f1_api_tests.rs、android_v15_a.rs；A capability/config；src/android-v15-a/ UI/client/flow/draft/view及測試；tests/android-a/browser_native.py；scripts/prepare-android-a-gradle.py；docs/dev/30_Android_A_Synthetic_Candidate.md。候選內完整逐檔清單與diff另附。

## Files Modified

相對82e8：package.json、Cargo.toml、a_f1_host.rs、a_f1_host_tests.rs、a_f1_transactions.rs、lib.rs、schema_v5_experience_write.rs、schema_v5_migration.rs、main.tsx、vite-env.d.ts、vite.config.ts。正式workflow僅本輪7份授權mutable artifacts改變，候選根控制面不回填。

## Files Deleted

none；隔離下載cache及不用的staticlib/rlib編譯cache有逐檔hash清單後清理；原始操作／測試證據沒有刪除。

## Behavior Changed

獨立A identity/config與native-controlled私有根，正常冷重啟入口；S0–S3/OS鎖沿用。A API窄化，Androidowned worker保有in-flight owner；UI完整最小旅程、精確來源／removed、native刪除預覽、RAM草稿、receipt查回／容量64與明確結案。沒有replay或op_id mutation。

## Data Model Impact

DDL及object hashes完全沿用15001；不增加marker、第二DB、persistent replay/input digest。新增API/UI不改既有A/v5資料契約、author/user、唯一Tx E、CAS與拒絕行為。

## Migration Impact

none；只fresh synthetic；沒有真實資料遷移或import/restore。原已核定v5 migration合成等價回歸不受此禁止語句排除。

## Provenance Impact

native AppHandle config與OS dataDir leaf同時綁定APP；copyable receipt不自授權。per-process identities在controlled root內重建，仍受原同UID合作writer信任模型限制；Android實機未驗。

## Historical Context Impact

13份Linux milestone top-level原件及hash保存；舊事件1–9原始bytes前綴不變，新增14筆官方事件至23。原R3 archive/receipts/未決schema/ADR Proposed不改，原unknown-journal not_run不改列。

## Consent Impact

僅合成離線。native確認欄位與UI明確按鈕後才結案，產品保存結果與receipt結案結果分開。無新provider/資料同意政策。

## Provider Transmission Impact

A不註冊provider/金鑰/Pilot命令。APK實際manifest無INTERNET/ACCESS_NETWORK_STATE/FileProvider；僅AndroidX signature receiver permission，startup provider非exported；profile receiver受DUMP權限限制。debug候選不代表production。

## Tests Added

P0六項parent測試含新程序clean/pending、zero-open未知與8子負例、真journal、native package guard；P2四項native API；P4 owned-worker與真SQLite busy未提交結案兩項；23 frontend tests；13 Linux browser/native-fixture旅程；三個ignored test-only helper不算成果案例。

## Tests Executed

p0-p4-final-affected-host：41 passed/3 ignored，exit0；其後僅新增cfg(test)的p4-ack-uncommitted-sqlite-busy：1 passed，exit0；合計42個不重複A host案例，無產品碼再改。android_m2 caller：12 passed (M2A8/M2B4)，exit0。frontend23 passed，exit0；A tsc/Vite exit0。browser04：13case passed/native fixture exit0，但不是Tauri/Android IPC。native ARM64 full build exit0；mixed A+desktop compile拒絕exit101屬預期負例。詳COMMANDS/RESULTS及原始logs，部分局部命令在最後suite重複，不累加。

## Verification Results

完整Windows canonical未執行，repository_verify/manual_ui官方均not_run；Theory review pending。ARM64編譯及APK靜態檢查不等於裝置執行。新Linux journal可rollback/S3/effect graph/no replay；舊unknown-journal原件與recovery not_run獨立保留。

## Manual Verification Required

P6需Founder指定實際可用ARM64裝置、安裝／操作／畫面與logs權限及合成隔離；目前未成立，未adb probe、install、force-stop或emulator。真Android private-root symlink/UID/SELinux/VFS、WebView IPC、背景/返回/Activity重建/程序終止/正常重開、字體／accessibility／觸控均not_run。P0嚴格祖先symlink/權限可能在特定Android路徑拒絕，須先實機核對，不放寬准入求通過。

## Documentation Updates

修正版正式Mission/Product Review/Engineering Plan已按官方次序登記；本report結果仍in_progress，不追加approved或phase。新增A runbook及隔離Gradle準備script、測例映射／完整操作及測試raw證據。原Linux接受及既有reports不覆寫。

## ADR Impact

沒有ADR接受／狀態改變。ADR-0007/0011 provenance/lifecycle及0012 Android private identity邊界沿用；ADR-0013 Proposed，R3 schema未決。若需改信任／能力則停受影響路徑。

## Deviations From Plan

保持基礎版本。首次AGP預設使用35.0.0並自動補platform-tools37.0.3，原始APK／logs留本地；發現後A app和Java/Kotlin library明訂build-tools36，禁止implicit SDK download，再組裝exit0。library的未使用AGP NDK預設值27有原log，實際.so由NDK30 API24編譯；不偽稱曾用27編譯native。兩次組裝不是兩組測試。官方登記命令使用PATH node，步驟當時未單獨存版本，當前PATH觀察24.22.3；產品Node檢查確用明選24.18.0，不補造當時版本證據。

## Known Limitations

P6全部not_run、Windows canonical/manual UI未驗、跨平台斷電耐久性未驗；A專屬問答adapter欠項；單RAM草稿／zh-TW最小UI；本地175767862-byte debug APK，非release／效能／production驗收；沒有上傳目的地，不上傳APK或私鑰。

## Remaining Risks

Android實機可能fail closed於私有根／祖先路徑、OS/VFS/journal；未宣稱支援所有Android。新候選需獨立審閱，尤其native admission/worker lifetime/terminal close。禁止以host或編譯抵算裝置。缺失：早期部分命令沒有完整before/after source manifest；P2最初直接async handler的中間source原件未保存，保留130個編譯error與hash但不重製；首次瀏覽器失敗的failure screenshot未及保存，其raw/RPC/已完成screens保留，後續DOM診斷與失敗畫面完整。

## Git State

正式checkout HEAD0e8e464c2a6057ec557f315571f3e9e0c80f550f／codex/r3-gov-01-governance-candidate，保留原index及既有變更。發布checkout /workspace/a-android-publish-20261202，branch codex/a-android-synthetic-candidate，自82e8b46765042856818f84db20437b0c6af8460d。候選根.ai仍R3 human_decision_required/56；活動正式狀態implementation/23，兩者不可混用。完整候選SHA在發布後回覆提供，文件不製造自引用SHA。

## Engineer Completion Status

in_progress；P0–P5已有各平台限定工程證據，P6缺具體裝置與APK上傳目的地。停止Android A工程候選待獨立審閱；不自動validation/theory/completed/archive/成果接受/merge/release。

## Verbatim reviewer terminal corrections

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Local APK identity

{
  "apk_path": "/workspace/a-android-stage-20261202/apk-source/src-tauri/gen/android/app/build/outputs/apk/debug/app-debug.apk",
  "apk_sha256": "caa69fa3b1a7029e2da0392ff9a68b4805c277fbde4f432a34c7cd5be43fc440",
  "library_sha256": "bfa32a99ca53b5cf207f0b6ddfd5488082c46405346fc7e62746f53f49beee58",
  "apk_size_bytes": 175767862
}
