# Android A B1+B2：補證工具與裝置批次候選

日期：2026-12-16（Asia/Tokyo）。**裝置案例尚未執行，B1/B2 尚未關閉；本次發布不是成果接受。**

基準 `2e9a9768a6a650b6e718c1df5102a52fed454cea`；沿用 `codex/a-android-synthetic-candidate`。原 0.3.9 vc10／APK `14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca` 保持不變。沒有重建、更新、清除、卸載或操作手機。

## 實際變更

- 隔離 Platform Proof APK + 旁掛 instrumentation + Windows 一次性控制器。不同 package/UID；無網路權限、備份或 exported worker。13 個正式 A commands 沒有新 path/SQL/fault 輸入。
- 最小純抽取原 `spawn_blocking` owned job，讓原 Android dispatch 與 native waiter-abort 回歸共用相同邊界；原 dispatch closure 未變。Core writer/verifier/schema/lockfiles、正式 alias resolver、UI/IPC DTO/handler 契約不變。新增 close/crash 觀測只在 Android proof feature 啟用。見 [等價性核對](SOURCE_EQUIVALENCE.json)、[原 tracked diff](TRACKED_SOURCE.diff)；所有新增檔案均以本 commit 的實際檔案交付，沒有 source ZIP。
- 原 APK WebView 經 instrumentation 操作真正 DOM／React 控制及 Tauri IPC；只注入有標記的傳遞拒絕／暫扣／遺失，不偽造成功資料。新 IDs/handles/op_id 原生回覆後才登記；舊 IDs/receipts 禁止 mutation。中途保存 DB copies、DOM、畫面、Activity lifecycle、原生程序身分，結束再核對保全。
- Native proof 使用同一 verifier/writer、實際 Android SQLite/VFS/FLOCK、不同程序與原 fault boundary；僅在新的合成 fixture 內造成自然 journal、rollback、內容錯誤與 contention。它不替代原 AppHandle provenance 證據。已知 OS alias 在測試 package 內以同目錄身分核對，不 generic canonicalize 或修改產品信任規則。

## 實際結果

| 工作 | 實際結果／證據 |
|---|---|
| ARM64 proof native 最終來源 | `native-1797352786698429186`，exit0；debug assertions 開啟、opt0、只去 debug symbols；122 個既有 unused warnings 原文保留。這是 cross compile，非裝置測試命中。 |
| 必要 caller 回歸 | `caller-1797351283457887697`，**6 passed / 0 failed / 364 filtered**，actual exit0。包含真正共用 owned job、結案 SQLx BUSY、回覆遺失、新 handle、精確版本／刪除。未重跑整輪 v5／治理基線。 |
| 原失敗 | `caller-1797351266666441019` exit127，OCI cwd 錯誤，未進入測試；保留原始 argv/stdout/stderr 與修正原因。 |
| 最終 APK | Proof r5 vc5、runner r7 vc7；javac/d8/JNI/zipalign/apksigner/manifest 檢查各 exit0；原 signer cert 相符。實際命令與完整輸出在 logs。 |
| Controller | 最終 `controller-1797352951981796771`：8 個 inert-ADB 拒絕案例全部命中，外層測試 exit0；8 個受測 PowerShell 程序均以 exit1 正確停止。**真實 ADB／手機命令 0**。Linux PowerShell7.4.13，不是 Windows canonical。 |
| Windows canonical | not_run，獨立 gate；不作 Android 技術前置。 |
| Android native／UI | **not_run，實際裝置命中0**。計畫15個 native parent cases＋具名 UI cases，待使用者 Windows ADB 執行後收回原件，不預填 PASS。 |
| 正式控制面 | HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`，implementation／state_revision23／末事件sequence23；1,185保全檔與 index 無差異；R3 archive/receipts未變。詳 [保全](FORMAL_PRESERVATION.json)。候選 branch 的歷史基準控制面不是活動狀態。 |

## 選定交付與接續

只用 [索引](INDEX.md) 的 **Proof r5 + runner r7**。先前原型包僅保留，不作本輪執行輸入；其原件不覆寫。Google Drive 仍受限制，原帳號與精確 folder ID 已核對。Google 回報兩包大小、MD5、完整 SHA-256 均與本地相符；沒有另宣稱下載回核。

使用者將兩包放在同一 Windows 目錄，先保存／明確放下未保存草稿，保持手機解鎖，執行一次已核 hash 的控制器。控制器核對 serial／API35／ARM64／user0／原APK／UID／既有三檔／檔案形狀、hashes及單 package衝突後，只安裝兩個具名測試包。收到 STOP／失敗不重跑；保存 ZIP及原材料回傳。UI與 native獨立列結果，不能以一方成功抵算另一方。

回收後依 [案例映射](CASE_MAP.md) 核對真實 checkpoint、程序死亡、原鎖與 close/join、S0/R1/S3、receipt／業務分流及新 IDs；讀取 exported copies 作保全／作者／版本／圖分析。未知 journal／未命中只能保留並按方案選新 fixture 作有界補證，不 replay未知 mutation。只有跨越核定停止條件才集中提出決定。

舊 unknown-journal recovery not_run、舊停止前保存快照缺件、平台斷電／跨平台未驗、Pixel7、A離線問答 adapter 欠項與 B真實AI 各自保留。完整限制與前期工具修正見 [FAILURES_AND_LIMITS](FAILURES_AND_LIMITS.md)。沒有 workflow mutation、artifact approved、ADR接受、merge、release或宣告 completed。
