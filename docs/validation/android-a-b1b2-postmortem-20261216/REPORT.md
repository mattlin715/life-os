# Android A postmortem 與限定續接候選

輸入：life-os-b1b2-postmortem-20261216T160501-6addcdae.zip，37,206 bytes，SHA-256 d6c649fe8926f0166243c27b657d457e1e8a65a442263e060cbe3a89a5c8666b。ZIP 原件私下保留，90 個 manifest entries 的 bytes／hash 全部核對。公開必要原件與去識別命令副本，逐檔對照見 ORIGINAL_TO_PUBLISHED.json；沒有補造遺失的 ledger、stack、after DB 或操作輸出。

## 判讀

1. 主 App 歷史 PID 31329 的 crash buffer 有一行 FORTIFY: pthread_mutex_lock called on a destroyed mutex。ApplicationExitInfo 同時記 EXIT_SELF/status0，完整 native stack 未取得；不能僅憑這一行指定是哪個 mutex 或宣稱完整 crash 根因已證。
2. 收證時主 App 是另一個 PID 32090，collector 正確停止穩定 DB 匯出，沒有停止或啟動 App。重開原因未推定。讀取時 DB 的 c89f88a5…、fresh receipt 的 1b9aaba2…及原 lock／DB／receipt inode 與受保護基線相符；這不是已取得 quiescent DB snapshot 或完整業務效果分析。
3. 前端已有 history.pushState/popstate；生成的 A MainActivity 沒有啟用 Wry history-aware Back，鎖定的 TauriActivity 預設 handleBackNavigation=false。測試卻預期硬體返回鍵回到 React 上一頁。這是直接可核對的接線缺口，與原短 log 的關聯仍待逐步 checkpoint／新裝置執行核對。

舊批次 11 項 PASS／REFUSAL_PASS、R07_RACE 失敗及後 3 項未執行均維持 [61ced961 的原始判讀](https://github.com/mattlin715/life-os/blob/61ced961e8a377cd5d8735ba75e1a4c320221af9/docs/validation/android-a-b1b2-device-20261216/INDEX.md)。不把 adb exit0、目前 hash 相符或新包編譯成功抵算 Android PASS。

## 本輪修正及邊界

- 新增 A 專用 MainActivity，僅啟用 Wry 既有 handleBackNavigation；A scaffold preparation 精確複製此來源，其他 M2/Pilot entry 不變。WebView 有 history 時走既有回退，root 仍是既有 Wry/Android fallback。沒有新 JS interface、資料操作 handler、網路或持久草稿。
- 正常候選 0.3.10/vc11 使用同 signer、同 package。前端所有 assets 與 0.3.9 相同 bytes，四個既有 compiled assets 的 bytes 均在新 ELF 找到，APK library 與 staged ELF hash 相符。原 0.3.9 APK 保留，不冒稱新包仍為 0.3.9。
- Instrumentation 在自有新 run 目錄 fsync 每筆 lifecycle／UI action checkpoint，保留程序中斷前已落盤的部分；沒有將缺少的尾段從摘要重製。測試 hook 仍只在旁掛 runner，未進產品 handler。
- R07 修正沿用前候選。Rust／Java 均限定 remaining 為 R07_RACE、B1_OWNER、B1_RECEIPT、B1_PENDING。Java 要求完整名稱、順序及數量，控制器要求 cases=4、passed=4、not_passed=0 及正式 instrumentation 成功碼；零命中不算 PASS。其餘已通過 11 項不重跑。
- 所有信任根、身分、schema、交易、S0/S3、恢復與拒絕契約、features 宣告、lockfiles、verifier、CI 均未變。build_native 僅改已成功輸出的保全方式：先核 hash、link 到獨立 artifact，再移除已知 Cargo cache aliases，保留唯一 artifact inode。

正常 native source snapshot 早於 proof 選例 helper 的最後編輯。NORMAL_SOURCE_EQUIVALENCE 列出的差異只有 cfg(test)/android-a-platform-proof 專用的三個檔，正常 A feature 不編入；產品來源、Activity、config、schema、locks、assets 相同。兩種 native build 的來源 manifests 分開交付，不宣稱完整來源目錄逐 bytes 相同。

## 實際驗證與保留失敗

| 路徑 | 實際結果 |
|---|---|
| A packaging 新回歸 | 第一個測試原型因缺 expected file 出錯，保留；改為先檢查實際 Activity 後，red-02 exit1／缺 history bridge；green 3/3、exit0 |
| 固定 remaining 選例 host regression | 1 hit、exit0；371 filtered out；未重跑整輪 host/v5/治理基線 |
| 正常 A ARM64 Cargo | Cargo 成功後進入 returncode==0 分支並保存 ELF；外層 driver 因漏建 evidence 目錄 exit1。保留原 stdout/stderr，另外核對 sole-inode ELF 後續接，不重製編譯輸出 |
| 正常 Gradle packaging | 初次缺外部 init script，exit1；補回既有相同 script，第二次 exit0 |
| APK inspection | 四條正式工具命令 exit0；實際 package、version、ARM64、同 signer、16K alignment、無網路及 backup、native bytes 核對 |
| A Activity compiled class | javap exit0；constructor 寫入 true，getter 讀同一 field。初始分析誤期待 getter 內有 constant，已更正，沒有修改 bytecode |
| Proof ARM64 | 初次 linker Bus error／exit101，完整 logs 保留。低空間同時觀察到，但未證明確切根因；保全成功正常 APK 並退役其可重建中間檔後，同來源／features／locks 的一次有界重試 exit0 |
| Proof r8／runner r8 | packaging 全部命令 exit0，manifest／signer／alignment／hashes 分列 |
| 續接控制器 | 最終 13/13 inert mock cases、suite exit0；先前 mock 換行、產生器 escaping、六參數更新檔名索引等原失敗均保留；不是 Android 或 Windows canonical PASS |

新增 linker exit101 與既有 GLib native 基線的舊 exit101、R07 舊 red test exit101 是不同執行，不能互相覆蓋。此次原生 host 只執行新增固定選例測試，舊 R07 producer red/green 引用前候選，不重跑或重算。

## 續接操作

Resume-B1B2.ps1 另有固定 SHA-256，見 CONTROLLER.json。必須三個新 APK 都在同一資料夾且不改檔名；使用既有 Windows ADB，操作人先確認沒有需要保護的 RAM 草稿，保持手機解鎖且不並行操作。

控制器只接受既有主 App 0.3.9、Proof r5、runner r7 的精確 installed hashes、已核對 serial/API35/ARM64/user0、UID、固定原生目錄及五個受保護 inode、既有三檔 bytes。先核對來源與資料；若主 App 正在跑，另核 PID／birth／UID，再只停止該 package 一次，取得 quiescent 基線。只做同簽章較高版本的 -r 更新；不 clear/uninstall/downgrade/改手機設定或 adb server。

更新後核 installed APK hash、UID、原資料 bytes，再在全新隔離 fixture 跑 remaining 4 項；不重放舊 fixture。無遺留 worker 且主資料仍符基線，才跑新 0.3.10 的 UI 旅程。原生未通過與 UI 結果分開；收證 exit0 仍不等於成果接受。UI 部分失敗一律保全 checkpoint、新 ID ledger、能取得的 native 材料及 UID-scoped logs，不自動重跑未知 mutation。回傳 ZIP 後才做 Cloud 離線原資料列／精確版本與 receipt 核對。

## 發布、保全與未驗

三個 APK 及各自校驗檔已直接上傳既有受限制資料夾，見 APK_BINDING；Drive 回讀 ID、parent、大小及服務端 SHA-256 均與本地相符，沒有 share API 呼叫。正常 APK 的下載回核嘗試遇 URLError；未改安全設定或改用服務，沒有宣稱下載回核完成。另兩包未重試同一不可用傳輸通道。可取得的 Google SHA-256 與下載回核限制分列。

PRESERVATION 核對正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f、index、1185 檔全部不變；正式 workflow 仍 implementation/23。候選 branch 的歷史控制面不是正式活動狀態。R3 archive／receipts、既有差異及 Linux milestone 不動；無 workflow mutation、ADR 接受、merge/release。

0.3.10、r8／r8 尚未取得裝置結果；0.3.9 已接受的 fresh／正向／新程序讀回與缺停止前快照原樣保留。Windows canonical、Pixel7、舊 unknown-journal recovery not_run、跨平台斷電耐久性、A 離線問答 adapter 欠項與 B 真實 AI 均獨立保留。Git/Drive 發布不構成成果接受。
